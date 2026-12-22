//! Transport contracts: request and response DTOs shared by the API and the web app.
//!
//! - The API serializes these types and documents them in OpenAPI (`utoipa::ToSchema`).
//! - `cargo test -p scambuster-contracts` exports TypeScript bindings to `ts/generated/`, which the
//!   Zod schemas in `ts/index.ts` must satisfy. Run `make contracts` after changing a type.
//!
//! JSON fields are camelCase on the wire. This crate must not depend on core or
//! HTTP framework crates.

pub mod envelopes;
pub mod error;
pub mod guidance;
pub mod health;
pub mod report;

pub use crate::envelopes::{DetailsResponse, ListResponse};
pub use crate::error::ErrorResponse;
pub use crate::guidance::{
    BankDto, ChannelDto, ChannelKindDto, DemonstrationDto, GuidanceDto, GuideDto, MeaningDto,
    SituationDto,
};
pub use crate::health::{HealthResponse, RootResponse};
pub use crate::report::{
    ArrivalDto, ClueDto, ClueKindDto, ExportFormat, ExportRequest, HiddenAreaDto, ObservationDto,
    ReportDto, ReportRequest, ScreenshotDto, ScreenshotRequest,
};
