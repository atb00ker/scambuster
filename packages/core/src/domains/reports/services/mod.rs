use std::sync::Arc;

use jiff::Timestamp;

use crate::domains::reports::entities::{Draft, Report};
use crate::domains::reports::ports::ScreenshotCleaner;
use crate::shared::errors::DomainResult;

/// Prepares reports. It keeps nothing: a report lives in the answer to the request.
#[derive(Clone)]
pub struct ReportService {
    cleaner: Arc<dyn ScreenshotCleaner>,
}

impl ReportService {
    pub fn new(cleaner: Arc<dyn ScreenshotCleaner>) -> Self {
        Self { cleaner }
    }

    pub async fn prepare(&self, mut draft: Draft, now: Timestamp) -> DomainResult<Report> {
        let picture = draft.screenshot.take();
        // The text is checked first, so a mistake there costs no image work.
        let mut report = Report::prepare(draft, now)?;
        if let Some(picture) = picture {
            report.screenshot = Some(self.cleaner.clean(picture).await?);
        }
        Ok(report)
    }
}
