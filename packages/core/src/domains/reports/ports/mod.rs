use async_trait::async_trait;
use jiff::Timestamp;

use crate::domains::reports::entities::{Report, Screenshot, ScreenshotDraft};
use crate::shared::errors::DomainResult;

/// Turns an uploaded picture into one that is safe to keep.
#[async_trait]
pub trait ScreenshotCleaner: Send + Sync {
    /// Decodes the picture, paints every hidden area over and encodes the pixels again, so that no
    /// metadata (place, device, time) and nothing under a hidden area is left.
    async fn clean(&self, draft: ScreenshotDraft) -> DomainResult<Screenshot>;
}

/// Keeps reports where only the owner of the server can read them. No route reads them back.
#[async_trait]
pub trait ReportStore: Send + Sync {
    /// Returns once the report is safely stored.
    async fn save(&self, report: &Report) -> DomainResult<()>;

    /// Deletes every report submitted before `limit` and returns how many there were.
    async fn delete_before(&self, limit: Timestamp) -> DomainResult<usize>;
}
