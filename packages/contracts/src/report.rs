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

/// Something the reporter saw.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ObservationDto {
    LooksLikeBank,
    AsksPassword,
    AsksCode,
    AsksCard,
    AsksIdentity,
    AsksApp,
    ThreatensBlock,
    PromisesReward,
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
    /// The number, address or name the message showed as its sender. At most 120 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender: Option<String>,
    #[serde(default)]
    #[cfg_attr(test, ts(optional, as = "Option<_>"))]
    pub observations: Vec<ObservationDto>,
    /// What happened, as the reporter saw it. At most 4000 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// What the reporter thinks is going on. At most 4000 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspicion: Option<String>,
    /// Keep the values after `?` and `#` in the address. They often identify the reporter.
    #[serde(default)]
    #[cfg_attr(test, ts(optional, as = "Option<_>"))]
    pub keep_link_details: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screenshot: Option<ScreenshotRequest>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ExportFormat {
    /// Plain text for an email or a web form. The screenshot is not inside.
    Text,
    /// One page with the screenshot inside.
    Html,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExportRequest {
    pub report: ReportRequest,
    pub format: ExportFormat,
    /// `true` once the reporter has read the preview.
    pub reviewed: bool,
}

/// What an address alone shows.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ClueKindDto {
    OfficialAddress,
    OtherBankAddress,
    OutsideBankZone,
    BorrowedName,
    HiddenHost,
    NumericHost,
    LookalikeLetters,
    ShortAddress,
    AppDownload,
    NotEncrypted,
}

/// A reason to look closer, never a verdict.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ClueDto {
    pub kind: ClueKindDto,
    pub text: String,
}

/// The picture as it goes into the report, without metadata and with the hidden areas painted over.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ScreenshotDto {
    pub media_type: String,
    /// Base64.
    pub data: String,
    pub width: u32,
    pub height: u32,
}

/// A report to review. Nothing is stored and nothing was sent.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ReportDto {
    pub subject: String,
    /// The report exactly as the text export writes it.
    pub text: String,
    /// The address in a form that no program turns into a link.
    pub address: String,
    pub clues: Vec<ClueDto>,
    /// The kinds of private detail that were removed, for example `card number`.
    pub removed: Vec<String>,
    pub screenshot: Option<ScreenshotDto>,
    /// Who the reporter can send it to. The reporter sends it.
    pub channels: Vec<ChannelDto>,
}
