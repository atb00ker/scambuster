//! HTTP adapter: builds the axum app from its configuration.
//!
//! The server gets its app from [`helpers::bootstrap::ApiContext::create`].
//! Route handlers never wire services themselves.
//!
//! Every route is public, because there are no accounts and nothing is stored
//! (`docs/adr/002-no-accounts-and-nothing-stored.md`).

pub mod config;
pub mod helpers;
pub mod routes;

use std::sync::Arc;

use axum::Router;
use axum::middleware::from_fn;
use scambuster_core::ReportService;
use scambuster_images::ImageCleaner;
use scambuster_middleware::{
    CorsOptions, catch_panics, cors, deadline, method_not_allowed, not_found, request_id,
    request_logger, security_headers,
};

pub use crate::config::{AppConfig, AppState};

pub fn create_app(config: &AppConfig) -> Router {
    let cors_options = CorsOptions {
        allow_localhost: config.environment.is_local(),
        allowed_origins: config.cors_allowed_origins.clone(),
    };
    let state = AppState {
        reports: ReportService::new(Arc::new(ImageCleaner::default())),
    };

    let (router, openapi) = routes::router().split_for_parts();
    let router = router
        .method_not_allowed_fallback(method_not_allowed)
        .fallback(not_found);
    #[cfg(feature = "docs")]
    let router = if config.environment.is_local() {
        router.merge(routes::docs::router(openapi))
    } else {
        router
    };
    #[cfg(not(feature = "docs"))]
    drop(openapi);

    // `layer` wraps everything added before it, so the last layer is the outermost.
    router
        .layer(from_fn(deadline))
        .layer(catch_panics())
        .layer(from_fn(request_logger))
        .layer(from_fn(request_id))
        .layer(from_fn(security_headers))
        .layer(cors(cors_options))
        .with_state(state)
}
