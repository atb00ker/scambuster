//! Deletes reports once they have been kept long enough.

use std::time::Duration;

use jiff::Timestamp;
use scambuster_core::ReportService;

const EVERY: Duration = Duration::from_secs(60 * 60);

/// Deletes expired reports now and then every hour, for as long as the server runs.
pub async fn delete_expired_reports(reports: ReportService) {
    let mut hours = tokio::time::interval(EVERY);
    loop {
        hours.tick().await;
        match reports.delete_expired(Timestamp::now()).await {
            Ok(0) => {}
            Ok(count) => tracing::info!(count, "api.reports.expired.deleted"),
            Err(error) => tracing::error!(error = %error, "api.reports.expired.failed"),
        }
    }
}
