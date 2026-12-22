//! A report about a suspected fake bank page, prepared from what the reporter noticed.

pub mod entities;
pub mod ports;
pub mod services;

pub use crate::domains::reports::entities::{
    Arrival, Draft, HiddenArea, Observation, Report, Screenshot, ScreenshotDraft,
};
pub use crate::domains::reports::ports::ScreenshotCleaner;
pub use crate::domains::reports::services::ReportService;
