//! Request extractors that fail with the shared error body instead of axum's plain text.

use std::error::Error;

use axum::extract::rejection::{JsonDataError, JsonRejection};
use axum::extract::{FromRequest, FromRequestParts, Path, Query, Request};
use axum::http::StatusCode;
use axum::http::request::Parts;
use serde::de::DeserializeOwned;
use serde_path_to_error::Segment;

use crate::error_handler::HttpError;

/// JSON request body. Use instead of `axum::Json` in handlers so malformed bodies get a `400`
/// with `code: VALIDATION_ERROR`, oversized bodies a `413`, and a missing content type a `415`.
#[derive(Clone, Copy, Debug, Default)]
pub struct JsonBody<T>(pub T);

/// Top-level names from the request schema that are safe to return and log.
pub trait JsonFields {
    const FIELDS: &'static [&'static str];
}

impl<S, T> FromRequest<S> for JsonBody<T>
where
    S: Send + Sync,
    T: DeserializeOwned + JsonFields,
{
    type Rejection = HttpError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<T>::from_request(request, state).await {
            Ok(axum::Json(value)) => Ok(Self(value)),
            Err(rejection) => Err(json_rejection::<T>(rejection)),
        }
    }
}

/// Path parameters. Use instead of `axum::extract::Path` so an id that does not parse gets a `400`
/// with `code: VALIDATION_ERROR`.
#[derive(Clone, Copy, Debug, Default)]
pub struct PathParams<T>(pub T);

impl<S, T> FromRequestParts<S> for PathParams<T>
where
    S: Send + Sync,
    T: DeserializeOwned + Send,
{
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        match Path::<T>::from_request_parts(parts, state).await {
            Ok(Path(value)) => Ok(Self(value)),
            Err(rejection) if rejection.status().is_server_error() => Err(HttpError::rejection(
                StatusCode::INTERNAL_SERVER_ERROR,
                "An unexpected error occurred",
                "INTERNAL_ERROR",
                "path-configuration",
                None,
            )),
            Err(_) => Err(HttpError::rejection(
                StatusCode::BAD_REQUEST,
                "A path parameter is invalid.",
                "VALIDATION_ERROR",
                "path-data",
                None,
            )),
        }
    }
}

/// Query string. Use instead of `axum::extract::Query` so a value that does not parse gets a `400`
/// with `code: VALIDATION_ERROR`.
#[derive(Clone, Copy, Debug, Default)]
pub struct QueryParams<T>(pub T);

impl<S, T> FromRequestParts<S> for QueryParams<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        match Query::<T>::from_request_parts(parts, state).await {
            Ok(Query(value)) => Ok(Self(value)),
            Err(_) => Err(HttpError::rejection(
                StatusCode::BAD_REQUEST,
                "A query parameter is invalid.",
                "VALIDATION_ERROR",
                "query-data",
                None,
            )),
        }
    }
}

fn json_rejection<T: JsonFields>(rejection: JsonRejection) -> HttpError {
    match rejection {
        JsonRejection::JsonDataError(error) => HttpError::rejection(
            StatusCode::BAD_REQUEST,
            "A required field is missing or a field has an invalid value.",
            "VALIDATION_ERROR",
            "json-data",
            json_field::<T>(&error),
        ),
        JsonRejection::JsonSyntaxError(_) => HttpError::rejection(
            StatusCode::BAD_REQUEST,
            "Request body contains invalid JSON.",
            "VALIDATION_ERROR",
            "json-syntax",
            None,
        ),
        JsonRejection::BytesRejection(error) if error.status() == StatusCode::PAYLOAD_TOO_LARGE => {
            HttpError::rejection(
                StatusCode::PAYLOAD_TOO_LARGE,
                "Request body is too large.",
                "PAYLOAD_TOO_LARGE",
                "json-size",
                None,
            )
        }
        JsonRejection::MissingJsonContentType(_) => HttpError::rejection(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Request body must be JSON (Content-Type: application/json).",
            "UNSUPPORTED_MEDIA_TYPE",
            "json-content-type",
            None,
        ),
        _ => HttpError::rejection(
            StatusCode::BAD_REQUEST,
            "Request body could not be read.",
            "VALIDATION_ERROR",
            "json-read",
            None,
        ),
    }
}

fn json_field<T: JsonFields>(error: &JsonDataError) -> Option<&'static str> {
    let path = std::iter::successors(error.source(), |source| (*source).source())
        .find_map(<dyn Error>::downcast_ref::<serde_path_to_error::Error<serde_json::Error>>)?
        .path();
    let Segment::Map { key } = path.iter().next()? else {
        return None;
    };
    T::FIELDS.iter().copied().find(|field| field == key)
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use axum::Router;
    use axum::body::Body;
    use axum::extract::DefaultBodyLimit;
    use axum::middleware::from_fn;
    use axum::routing::{get, post};
    use http_body_util::BodyExt;
    use serde::Deserialize;
    use tower::ServiceExt;
    use tracing_subscriber::fmt::MakeWriter as _;

    use super::*;
    use crate::{REQUEST_ID_HEADER, request_id};

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Input {
        limit: u32,
    }

    impl JsonFields for Input {
        const FIELDS: &'static [&'static str] = &["limit"];
    }

    async fn send(
        content_type: &str,
        body: &'static str,
        id: &str,
    ) -> (StatusCode, serde_json::Value) {
        let app = Router::new()
            .route(
                "/",
                post(|JsonBody(input): JsonBody<Input>| async move { input.limit.to_string() }),
            )
            .layer(from_fn(request_id));
        let request = Request::builder()
            .method("POST")
            .uri("/")
            .header("content-type", content_type)
            .header(REQUEST_ID_HEADER, id)
            .body(Body::from(body))
            .expect("request");
        let response = app.oneshot(request).await.expect("response");
        let status = response.status();
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    #[derive(Deserialize)]
    struct Page {
        limit: u32,
    }

    #[tokio::test]
    async fn rejects_path_and_query_values_as_validation_errors() {
        let app = Router::new()
            .route(
                "/items/{id}",
                get(|PathParams(id): PathParams<u32>| async move { id.to_string() }),
            )
            .route(
                "/items",
                get(|QueryParams(page): QueryParams<Page>| async move { page.limit.to_string() }),
            );
        for (uri, expected) in [
            ("/items/7", StatusCode::OK),
            ("/items/seven", StatusCode::BAD_REQUEST),
            ("/items?limit=7", StatusCode::OK),
            ("/items?limit=seven", StatusCode::BAD_REQUEST),
        ] {
            let request = Request::builder()
                .uri(uri)
                .body(Body::empty())
                .expect("request");
            let response = app.clone().oneshot(request).await.expect("response");
            assert_eq!(response.status(), expected, "{uri}");
            if expected == StatusCode::BAD_REQUEST {
                let bytes = response
                    .into_body()
                    .collect()
                    .await
                    .expect("body")
                    .to_bytes();
                let body: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
                assert_eq!(body["code"], "VALIDATION_ERROR", "{uri}");
            }
        }
    }

    #[tokio::test]
    async fn rejects_oversized_bodies() {
        let app = Router::new()
            .route(
                "/",
                post(|JsonBody(input): JsonBody<Input>| async move { input.limit.to_string() }),
            )
            .layer(DefaultBodyLimit::max(16));
        let request = Request::builder()
            .method("POST")
            .uri("/")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"limit":123456789}"#))
            .expect("request");
        let response = app.oneshot(request).await.expect("response");
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(json["code"], "PAYLOAD_TOO_LARGE");
    }

    #[tokio::test]
    async fn accepts_valid_json() {
        let (status, _) = send("application/json", r#"{"limit":7}"#, "valid-json").await;
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn rejects_missing_fields_as_validation_errors() {
        let (status, body) = send("application/json", "{}", "missing-field").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "VALIDATION_ERROR");
    }

    #[tokio::test]
    async fn rejects_other_content_types() {
        let (status, body) = send("text/plain", "{}", "wrong-content-type").await;
        assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
        assert_eq!(body["code"], "UNSUPPORTED_MEDIA_TYPE");
    }

    #[tokio::test]
    async fn logs_only_safe_json_rejection_details() {
        static LOG: Mutex<Vec<u8>> = Mutex::new(Vec::new());
        tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(|| LOG.make_writer())
            .try_init()
            .expect("install test log subscriber");
        for (index, (request, field, kind)) in [
            (r#"{"limit":"private-value"}"#, Some("limit"), "json-data"),
            (r#"{"limit":7,"private-value":1}"#, None, "json-data"),
            (r#"{"limit":7} private-value"#, None, "json-syntax"),
        ]
        .into_iter()
        .enumerate()
        {
            let id = format!("safe-json-{index}");
            let (status, body) = send("application/json", request, &id).await;
            let captured = LOG.lock().expect("test log");
            let logs = std::str::from_utf8(&captured).expect("UTF-8 log");
            let log = logs
                .lines()
                .find(|line| line.contains(&format!("request_id={id:?}")))
                .expect("request logged");

            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(body["code"], "VALIDATION_ERROR");
            assert_eq!(body["field"].as_str(), field);
            assert!(!body.to_string().contains("private-value"));
            assert!(!logs.contains("private-value"));
            assert!(log.contains(&format!("field={:?}", field.unwrap_or("body"))));
            assert!(log.contains(&format!("rejection_kind={kind:?}")));
        }
    }
}
