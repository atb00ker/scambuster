use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::guidance::ChannelDto;

/// How the link reached the person.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ArrivalDto {
    Sms,
    WhatsApp,
    Email,
    PhoneCall,
    SocialMedia,
    SearchResult,
    Other,
}

/// A rectangle to paint over, in pixels of the picture as a browser displays it.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HiddenAreaDto {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScreenshotRequest {
    /// A PNG, JPEG or WebP picture in base64, at most 5 MB before encoding.
    pub data: String,
    #[serde(default)]
    #[cfg_attr(test, ts(optional, as = "Option<_>"))]
    pub hidden_areas: Vec<HiddenAreaDto>,
}

/// What a reporter fills in. Never ask for a password, a card number or an OTP here.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportRequest {
    /// The address, copied from the message without opening it. At most 2048 bytes.
    pub link: String,
    /// The id of a bank from `GET /api/v1/banks`, or any name. At most 120 characters.
    pub bank: String,
    /// When the message arrived, in RFC 3339, for example `2026-12-22T15:00:00+05:30`.
    pub received_at: String,
    pub arrival: ArrivalDto,
    /// Anything else the reporter wants to say. At most 4000 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screenshot: Option<ScreenshotRequest>,
}

/// The answer once a report is stored. No bank or authority has it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SubmittedDto {
    /// Who else to tell, starting with the bank in the report.
    pub channels: Vec<ChannelDto>,
}
