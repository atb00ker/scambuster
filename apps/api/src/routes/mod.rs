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
        description = "Prepares reports about suspected fake bank pages. It stores nothing, sends nothing and never opens a reported address."
    ),
    tags(
        (name = "health", description = "API info and liveness"),
        (name = "guidance", description = "Banks, next steps and fictional examples"),
        (name = "reports", description = "Prepare a report to review and export")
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
