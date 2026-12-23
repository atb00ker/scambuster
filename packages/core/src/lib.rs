//! Domain layer: reports about suspected fake bank pages, guidance, ports and shared errors.
//!
//! Add business domains under `src/domains/<name>/` and re-export them here.
//! See `docs/adr/001-domain-driven-design.md` for the layout and workflow.
//!
//! This crate must not depend on HTTP, image, or logging implementations, and does no IO.

pub mod domains;
pub mod ports;
pub mod shared;

pub use crate::domains::banks::{BANKS, Bank};
pub use crate::domains::guidance::{Channel, Contact, GUIDES, Guide, channels};
pub use crate::domains::links::{Clue, ClueKind, LINK_MAX, Link};
pub use crate::domains::privacy::{PrivateDetail, Removed};
pub use crate::domains::reports::{
    Arrival, DAYS_KEPT, Draft, HiddenArea, Report, ReportService, ReportStore, Screenshot,
    ScreenshotCleaner, ScreenshotDraft, Submitted,
};
// Ports (interfaces implemented by adapters in other crates)
pub use crate::ports::logger::LogLevel;
// Shared errors and types
pub use crate::shared::errors::{BoxError, Context, DomainError, DomainResult};
pub use crate::shared::types::Environment;
