mod draft;
mod export;
mod report;

pub use crate::domains::reports::entities::draft::{
    Arrival, Draft, HiddenArea, Observation, ScreenshotDraft,
};
pub use crate::domains::reports::entities::report::{Report, Screenshot};
