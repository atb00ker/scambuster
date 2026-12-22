use async_trait::async_trait;

use crate::domains::reports::entities::{Screenshot, ScreenshotDraft};
use crate::shared::errors::DomainResult;

/// Turns an uploaded picture into one that is safe to share.
#[async_trait]
pub trait ScreenshotCleaner: Send + Sync {
    /// Decodes the picture, paints every hidden area over and encodes the pixels again, so that no
    /// metadata (place, device, time) and nothing under a hidden area is left.
    async fn clean(&self, draft: ScreenshotDraft) -> DomainResult<Screenshot>;
}
