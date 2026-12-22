//! The composition root: configuration, logger and app.

use axum::Router;
use scambuster_core::BoxError;
use scambuster_logger::LoggerOptions;

use crate::config::{AppConfig, Env};
use crate::create_app;

pub struct ApiContext {
    pub config: AppConfig,
    pub app: Router,
}

impl ApiContext {
    /// Builds the context from the process environment.
    pub fn create() -> Result<Self, BoxError> {
        let config = AppConfig::parse(&Env::load())?;
        scambuster_logger::init(LoggerOptions {
            environment: config.environment,
            level: config.log_level,
        })?;
        let app = create_app(&config);
        Ok(Self { config, app })
    }
}
