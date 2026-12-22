//! Prepares a report from what a person noticed. Both routes work on the request alone: they store
//! nothing, send nothing and never open the reported address.

use axum::Json;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use scambuster_contracts::{
    DetailsResponse, ErrorResponse, ExportFormat, ExportRequest, ReportDto, ReportRequest,
};
use scambuster_core::DomainError;
use scambuster_middleware::{HttpError, JsonBody};
use tower::limit::GlobalConcurrencyLimitLayer;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::routes::convert;

/// Room for a 5 MB screenshot in base64 and the text around it.
const BODY_MAX: usize = 7 * 1024 * 1024 + 64 * 1024;
/// Reports read or prepared at once. Each can hold about 15 MB, so this bounds the memory; others wait
/// and end with `408` at the request deadline.
const CONCURRENT_MAX: usize = 20;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(preview))
        .routes(routes!(export))
        .layer(DefaultBodyLimit::max(BODY_MAX))
        .layer(GlobalConcurrencyLimitLayer::new(CONCURRENT_MAX))
}

#[utoipa::path(
    post,
    path = "/api/v1/reports/preview",
    tag = "reports",
    request_body = ReportRequest,
    responses(
        (status = OK, description = "The report to review", body = DetailsResponse<ReportDto>),
        (status = BAD_REQUEST, description = "A field is wrong", body = ErrorResponse),
        (status = PAYLOAD_TOO_LARGE, description = "The screenshot is too large", body = ErrorResponse)
    )
)]
pub async fn preview(
    State(state): State<AppState>,
    JsonBody(request): JsonBody<ReportRequest>,
) -> Result<Json<DetailsResponse<ReportDto>>, HttpError> {
    let draft = convert::draft(request)?;
    let report = state.reports.prepare(draft, Timestamp::now()).await?;
    Ok(Json(DetailsResponse {
        data: convert::report(report),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/reports/export",
    tag = "reports",
    request_body = ExportRequest,
    responses(
        (status = OK, description = "The report as a file", content(
            (String = "text/plain"),
            (String = "text/html")
        )),
        (status = BAD_REQUEST, description = "A field is wrong", body = ErrorResponse),
        (status = PAYLOAD_TOO_LARGE, description = "The screenshot is too large", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "The reporter has not reviewed the report", body = ErrorResponse)
    )
)]
pub async fn export(
    State(state): State<AppState>,
    JsonBody(request): JsonBody<ExportRequest>,
) -> Result<Response, HttpError> {
    if !request.reviewed {
        return Err(DomainError::business_rule(
            "Read the report before you export it.",
            "REVIEW_REQUIRED",
        )
        .into());
    }
    let draft = convert::draft(request.report)?;
    let report = state.reports.prepare(draft, Timestamp::now()).await?;
    let (media_type, disposition, file) = match request.format {
        ExportFormat::Text => (
            "text/plain; charset=utf-8",
            "attachment; filename=\"phishing-report.txt\"",
            report.text(),
        ),
        ExportFormat::Html => (
            "text/html; charset=utf-8",
            "attachment; filename=\"phishing-report.html\"",
            report.html(),
        ),
    };
    Ok((
        [
            (CONTENT_TYPE, media_type),
            (CONTENT_DISPOSITION, disposition),
        ],
        file,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use std::convert::Infallible;
    use std::io::Cursor;
    use std::pin::Pin;
    use std::task::{Context, Poll};
    use std::time::Duration;

    use axum::body::{Body, Bytes, HttpBody};
    use axum::http::{Request, StatusCode};
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD;
    use hyper::body::Frame;
    use image::{ImageFormat, RgbImage};
    use serde_json::{Value, json};

    use crate::helpers::testing::{app, get, post, send};
    use crate::routes::reports::CONCURRENT_MAX;

    /// A body that never arrives.
    struct Unfinished;

    impl HttpBody for Unfinished {
        type Data = Bytes;
        type Error = Infallible;

        fn poll_frame(
            self: Pin<&mut Self>,
            _: &mut Context<'_>,
        ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
            Poll::Pending
        }
    }

    fn request() -> Value {
        json!({
            "link": "https://examplebank-kyc.example/login?id=77",
            "bank": "Example Bank",
            "receivedAt": "2026-12-22T15:00:00+05:30",
            "arrival": "sms",
            "observations": ["asksCode"],
            "description": "It asked for my OTP. I had typed 4111 1111 1111 1111."
        })
    }

    fn picture() -> String {
        let mut bytes = Cursor::new(Vec::new());
        RgbImage::new(16, 16)
            .write_to(&mut bytes, ImageFormat::Png)
            .expect("encodes");
        STANDARD.encode(bytes.into_inner())
    }

    fn with(name: &str, value: Value) -> Value {
        let mut request = request();
        request[name] = value;
        request
    }

    #[tokio::test]
    async fn previews_a_report_without_private_details() {
        let request = with(
            "screenshot",
            json!({ "data": picture(), "hiddenAreas": [{ "left": 0, "top": 0, "width": 8, "height": 8 }] }),
        );
        let response = post(app(), "/api/v1/reports/preview", &request).await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.body);
        assert_eq!(response.headers["cache-control"], "no-store");
        let data = &response.body["data"];
        assert_eq!(
            data["address"],
            "hxxps://examplebank-kyc[.]example/login?id=[removed]"
        );
        assert_eq!(
            data["removed"],
            json!(["card number", "part of the address"])
        );
        assert_eq!(data["screenshot"]["mediaType"], "image/jpeg");
        assert_eq!(data["screenshot"]["width"], 16);
        assert_eq!(data["channels"][0]["email"], Value::Null);
        assert!(!response.body.to_string().contains("4111"));
    }

    #[tokio::test]
    async fn exports_only_after_a_review() {
        let export = |format: &str, reviewed: bool| json!({ "report": request(), "format": format, "reviewed": reviewed });
        let refused = post(app(), "/api/v1/reports/export", &export("text", false)).await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(refused.body["code"], "REVIEW_REQUIRED");

        for (format, media_type, start) in [
            (
                "text",
                "text/plain; charset=utf-8",
                "Suspected fake Example Bank page",
            ),
            ("html", "text/html; charset=utf-8", "<!doctype html>"),
        ] {
            let file = post(app(), "/api/v1/reports/export", &export(format, true)).await;
            assert_eq!(file.status, StatusCode::OK);
            assert_eq!(file.headers["content-type"], media_type);
            let disposition = file.headers["content-disposition"].to_str().expect("ascii");
            assert!(disposition.starts_with("attachment"));
            let text = String::from_utf8(file.bytes.to_vec()).expect("text");
            assert!(text.starts_with(start), "{text}");
            assert!(!text.contains("4111"));
        }
    }

    #[tokio::test]
    async fn names_the_field_that_is_wrong() {
        for (name, value, field) in [
            ("link", json!("nothing"), json!("link")),
            ("receivedAt", json!("yesterday"), json!("receivedAt")),
            ("screenshot", json!({ "data": "###" }), json!("screenshot")),
            (
                "screenshot",
                json!({ "data": "PHN2Zy8+" }),
                json!("screenshot"),
            ),
            ("password", json!("hunter2"), Value::Null),
        ] {
            let response = post(app(), "/api/v1/reports/preview", &with(name, value)).await;
            assert_eq!(response.status, StatusCode::BAD_REQUEST, "{name}");
            assert_eq!(response.body["field"], field, "{name}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn makes_a_report_wait_while_too_many_are_open() {
        let app = app();
        for index in 0..CONCURRENT_MAX {
            let uri = ["/api/v1/reports/preview", "/api/v1/reports/export"][index % 2];
            let request = Request::post(uri)
                .header("content-type", "application/json")
                .body(Body::new(Unfinished))
                .expect("request");
            tokio::spawn(send(app.clone(), request));
        }
        tokio::task::yield_now().await;

        let report = request();
        let waiting = post(app.clone(), "/api/v1/reports/preview", &report);
        let waited = tokio::time::timeout(Duration::from_secs(1), waiting).await;
        assert!(waited.is_err());
        assert_eq!(get(app, "/health").await.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn refuses_a_screenshot_that_is_too_large() {
        let large = |bytes: usize| json!({ "data": STANDARD.encode(vec![0; bytes]) });
        let over_limit = with("screenshot", large(5 * 1024 * 1024 + 1));
        let response = post(app(), "/api/v1/reports/preview", &over_limit).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.body["field"], "screenshot");

        let response = post(
            app(),
            "/api/v1/reports/preview",
            &with("screenshot", large(6 * 1024 * 1024)),
        )
        .await;
        assert_eq!(response.status, StatusCode::PAYLOAD_TOO_LARGE);
    }
}
