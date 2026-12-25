//! Takes in a report and stores it for the owner. No route returns a stored report, and nothing here
//! opens the reported address.

use axum::Json;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use jiff::Timestamp;
use scambuster_contracts::{DetailsResponse, ErrorResponse, ReportRequest, SubmittedDto};
use scambuster_middleware::{HttpError, JsonBody, JsonFields};
use serde::Deserialize;
use tower::limit::GlobalConcurrencyLimitLayer;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::routes::convert;

/// Room for a 5 MB screenshot in base64 and the text around it.
const BODY_MAX: usize = 7 * 1024 * 1024 + 64 * 1024;
/// Reports read or stored at once. Each can hold about 15 MB, so this bounds the memory; others wait
/// and end with `408` at the request deadline.
const CONCURRENT_MAX: usize = 20;

#[derive(Deserialize)]
#[serde(transparent)]
pub(super) struct ReportBody(ReportRequest);

impl JsonFields for ReportBody {
    const FIELDS: &'static [&'static str] = &[
        "link",
        "bank",
        "receivedAt",
        "arrival",
        "note",
        "screenshot",
    ];
}

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(submit))
        .layer(DefaultBodyLimit::max(BODY_MAX))
        .layer(GlobalConcurrencyLimitLayer::new(CONCURRENT_MAX))
}

#[utoipa::path(
    post,
    path = "/api/v1/reports",
    tag = "reports",
    request_body = ReportRequest,
    responses(
        (status = CREATED, description = "The report is stored", body = DetailsResponse<SubmittedDto>),
        (status = BAD_REQUEST, description = "A field is wrong", body = ErrorResponse),
        (status = PAYLOAD_TOO_LARGE, description = "The screenshot is too large", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "The store is full", body = ErrorResponse)
    )
)]
pub(super) async fn submit(
    State(state): State<AppState>,
    JsonBody(ReportBody(request)): JsonBody<ReportBody>,
) -> Result<(StatusCode, Json<DetailsResponse<SubmittedDto>>), HttpError> {
    let draft = convert::draft(request)?;
    let submitted = state.reports.submit(draft, Timestamp::now()).await?;
    let data = convert::submitted(submitted);
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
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

    use crate::helpers::testing::{app, app_and_store, get, post, send};
    use crate::routes::reports::CONCURRENT_MAX;

    const REPORTS: &str = "/api/v1/reports";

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
            "note": "It asked for my OTP. I had typed 4111 1111 1111 1111."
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
    async fn stores_a_report_without_private_details() {
        let request = with(
            "screenshot",
            json!({ "data": picture(), "hiddenAreas": [{ "left": 0, "top": 0, "width": 8, "height": 8 }] }),
        );
        let (app, store) = app_and_store();
        let response = post(app, REPORTS, &request).await;
        assert_eq!(response.status, StatusCode::CREATED, "{}", response.body);
        assert_eq!(response.headers["cache-control"], "no-store");
        let channels = &response.body["data"]["channels"];
        assert_eq!(channels[0]["name"], "Example Bank");
        assert_eq!(channels[0]["contact"], Value::Null);

        let reports = store.reports();
        assert_eq!(reports.len(), 1);
        assert_eq!(
            reports[0].address,
            "hxxps://examplebank-kyc[.]example/login?id=[removed]"
        );
        assert_eq!(reports[0].screenshot.as_ref().map(|it| it.width), Some(16));
        assert!(!reports[0].html().contains("4111"));
    }

    #[tokio::test]
    async fn never_thanks_for_a_report_that_was_not_stored() {
        let (app, store) = app_and_store();
        store.fail();
        let response = post(app, REPORTS, &request()).await;
        assert_eq!(response.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(response.body["data"], Value::Null);
    }

    #[tokio::test]
    async fn rejects_invalid_screenshot_values_without_echoing_them() {
        let request = with(
            "screenshot",
            json!({ "data": "", "hiddenAreas": [{ "left": "private-value", "top": 0, "width": 8, "height": 8 }] }),
        );
        let (app, store) = app_and_store();
        let response = post(app, REPORTS, &request).await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.body["code"], "VALIDATION_ERROR");
        assert_eq!(response.body["field"], "screenshot");
        assert!(!response.body.to_string().contains("private-value"));
        assert!(store.reports().is_empty());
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
            let response = post(app(), REPORTS, &with(name, value)).await;
            assert_eq!(response.status, StatusCode::BAD_REQUEST, "{name}");
            assert_eq!(response.body["field"], field, "{name}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn makes_a_report_wait_while_too_many_are_open() {
        let app = app();
        for _ in 0..CONCURRENT_MAX {
            let request = Request::post(REPORTS)
                .header("content-type", "application/json")
                .body(Body::new(Unfinished))
                .expect("request");
            tokio::spawn(send(app.clone(), request));
        }
        tokio::task::yield_now().await;

        let report = request();
        let waiting = post(app.clone(), REPORTS, &report);
        let waited = tokio::time::timeout(Duration::from_secs(1), waiting).await;
        assert!(waited.is_err());
        assert_eq!(get(app, "/health").await.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn refuses_a_screenshot_that_is_too_large() {
        let large = |bytes: usize| json!({ "data": STANDARD.encode(vec![0; bytes]) });
        let over_limit = with("screenshot", large(5 * 1024 * 1024 + 1));
        let response = post(app(), REPORTS, &over_limit).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.body["field"], "screenshot");

        let response = post(app(), REPORTS, &with("screenshot", large(6 * 1024 * 1024))).await;
        assert_eq!(response.status, StatusCode::PAYLOAD_TOO_LARGE);
    }
}
