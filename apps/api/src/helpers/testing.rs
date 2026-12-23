//! Helpers for colocated route tests.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use jiff::Timestamp;
use scambuster_core::{
    DomainError, DomainResult, Environment, LogLevel, Report, ReportService, ReportStore,
};
use scambuster_images::ImageCleaner;
use serde_json::Value;
use tower::ServiceExt;

use crate::config::AppConfig;
use crate::create_app;

pub fn config() -> AppConfig {
    AppConfig {
        environment: Environment::Local,
        host: "127.0.0.1".to_owned(),
        port: 3000,
        log_level: LogLevel::Error,
        cors_allowed_origins: Vec::new(),
        reports_dir: "reports".into(),
    }
}

/// Keeps reports in memory.
#[derive(Default)]
pub struct MemoryStore {
    reports: Mutex<Vec<Report>>,
    failing: AtomicBool,
}

impl MemoryStore {
    pub fn reports(&self) -> Vec<Report> {
        self.reports.lock().expect("lock").clone()
    }

    /// Makes every later report fail.
    pub fn fail(&self) {
        self.failing.store(true, Ordering::Relaxed);
    }
}

#[async_trait]
impl ReportStore for MemoryStore {
    async fn save(&self, report: &Report) -> DomainResult<()> {
        if self.failing.load(Ordering::Relaxed) {
            return Err(DomainError::internal("testing.save.failed", "disk"));
        }
        self.reports.lock().expect("lock").push(report.clone());
        Ok(())
    }

    async fn delete_before(&self, _: Timestamp) -> DomainResult<usize> {
        Ok(0)
    }
}

fn service(store: Arc<MemoryStore>) -> ReportService {
    ReportService::new(Arc::new(ImageCleaner::default()), store)
}

pub fn reports() -> ReportService {
    service(Arc::default())
}

pub fn app() -> Router {
    create_app(&config(), reports())
}

pub fn app_and_store() -> (Router, Arc<MemoryStore>) {
    let store = Arc::<MemoryStore>::default();
    (create_app(&config(), service(Arc::clone(&store))), store)
}

pub struct TestResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    /// The body when it is JSON, else `null`.
    pub body: Value,
}

pub async fn send(app: Router, request: Request<Body>) -> TestResponse {
    let response = app.oneshot(request).await.expect("infallible router");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    TestResponse {
        status,
        headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    }
}

pub async fn get(app: Router, uri: &str) -> TestResponse {
    let request = Request::builder()
        .uri(uri)
        .body(Body::empty())
        .expect("request");
    send(app, request).await
}

pub async fn post(app: Router, uri: &str, body: &Value) -> TestResponse {
    let request = Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request");
    send(app, request).await
}
