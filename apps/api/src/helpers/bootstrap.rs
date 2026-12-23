//! The composition root: configuration, logger, services and app.

use std::sync::Arc;

use axum::Router;
use scambuster_core::{BoxError, ReportService};
use scambuster_images::ImageCleaner;
use scambuster_logger::LoggerOptions;
use scambuster_storage::FileStore;

use crate::config::{AppConfig, Env};
use crate::create_app;

pub struct ApiContext {
    pub config: AppConfig,
    pub reports: ReportService,
    pub app: Router,
}

impl ApiContext {
    /// Builds the context from the process environment.
    pub fn create() -> Result<Self, BoxError> {
        let config = AppConfig::parse(&Env::load())?;
        let store = FileStore::open(&config.reports_dir)
            .map_err(|error| format!("api.reports.folder.unusable REPORTS_DIR {error}"))?;
        scambuster_logger::init(LoggerOptions {
            environment: config.environment,
            level: config.log_level,
        })?;
        let reports = ReportService::new(Arc::new(ImageCleaner::default()), Arc::new(store));
        let app = create_app(&config, reports.clone());
        Ok(Self {
            config,
            reports,
            app,
        })
    }
}
