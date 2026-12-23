use std::sync::Arc;

use jiff::{SignedDuration, Timestamp};

use crate::domains::guidance::{Channel, channels};
use crate::domains::reports::entities::{Draft, Report};
use crate::domains::reports::ports::{ReportStore, ScreenshotCleaner};
use crate::shared::errors::DomainResult;

/// How long a report is kept. The form says so before a person submits.
pub const DAYS_KEPT: u32 = 90;

/// What a person sees after their report was stored.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Submitted {
    /// Who else to tell, starting with the bank in the report. Nobody has told them yet.
    pub channels: Vec<Channel>,
}

/// Takes in reports: removes the private details and stores the rest for the owner.
#[derive(Clone)]
pub struct ReportService {
    cleaner: Arc<dyn ScreenshotCleaner>,
    store: Arc<dyn ReportStore>,
}

impl ReportService {
    pub fn new(cleaner: Arc<dyn ScreenshotCleaner>, store: Arc<dyn ReportStore>) -> Self {
        Self { cleaner, store }
    }

    pub async fn submit(&self, mut draft: Draft, now: Timestamp) -> DomainResult<Submitted> {
        let picture = draft.screenshot.take();
        // The text is checked first, so a mistake there costs no image work.
        let mut report = Report::prepare(draft, now)?;
        if let Some(picture) = picture {
            report.screenshot = Some(self.cleaner.clean(picture).await?);
        }
        self.store.save(&report).await?;
        Ok(Submitted {
            channels: channels(Some(&report.bank)),
        })
    }

    /// Deletes the reports that were kept for [`DAYS_KEPT`] and returns how many there were.
    pub async fn delete_expired(&self, now: Timestamp) -> DomainResult<usize> {
        let kept = SignedDuration::from_hours(24 * i64::from(DAYS_KEPT));
        self.store.delete_before(now - kept).await
    }
}
