//! A report about a suspected fake bank page: cleaned, then stored for the owner alone.

pub mod entities;
pub mod ports;
pub mod services;

pub use crate::domains::reports::entities::{
    Arrival, Draft, HiddenArea, Report, Screenshot, ScreenshotDraft,
};
pub use crate::domains::reports::ports::{ReportStore, ScreenshotCleaner};
pub use crate::domains::reports::services::{DAYS_KEPT, ReportService, Submitted};
