//! Route modules. Each exposes `router()` with its OpenAPI-documented handlers; mount it here.

mod convert;
#[cfg(feature = "docs")]
pub mod docs;
pub mod guidance;
pub mod health;
pub mod reports;

use scambuster_contracts::ErrorResponse;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::config::AppState;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Scambuster API",
        version = "0.0.0",
        description = "Takes in reports about suspected fake bank pages. Only the owner can read them, and nothing opens a reported address."
    ),
    tags(
        (name = "health", description = "API info and liveness"),
        (name = "guidance", description = "Banks, official channels and next steps"),
        (name = "reports", description = "Submit a report")
    ),
    components(schemas(ErrorResponse))
)]
pub struct ApiDoc;

/// Every documented route, collected into one router plus the OpenAPI document.
pub fn router() -> OpenApiRouter<AppState> {
    // utoipa fills `info.license` from the workspace `license` in Cargo.toml.
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(health::router())
        .merge(guidance::router())
        .merge(reports::router())
}
