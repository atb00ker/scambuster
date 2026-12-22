use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::report::ReportRequest;

/// A bank with a verified website and phishing contact.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BankDto {
    pub id: String,
    pub name: String,
    pub website: String,
    pub phishing_email: String,
    pub fraud_phone: Option<String>,
    /// The official page that shows these contacts.
    pub source: String,
    /// The day the contacts were last compared with their source, as `YYYY-MM-DD`.
    pub checked_on: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum ChannelKindDto {
    Bank,
    Police,
    Government,
    Hosting,
}

/// Where a person can report or get help.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ChannelDto {
    pub kind: ChannelKindDto,
    pub name: String,
    /// When to use it.
    pub purpose: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    /// The official page that shows this contact.
    pub source: Option<String>,
}

/// What happened to the person.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum SituationDto {
    ReceivedOnly,
    OpenedLink,
    EnteredDetails,
    InstalledApp,
    LostMoney,
}

/// The next steps for one situation, in order.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct GuideDto {
    pub situation: SituationDto,
    pub title: String,
    pub urgent: bool,
    pub steps: Vec<String>,
}

/// A word the reports use with care.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MeaningDto {
    pub term: String,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct GuidanceDto {
    /// The most urgent situation first.
    pub guides: Vec<GuideDto>,
    pub channels: Vec<ChannelDto>,
    pub meanings: Vec<MeaningDto>,
    /// The day the channels were last compared with their sources, as `YYYY-MM-DD`.
    pub checked_on: String,
}

/// A fictional example to practice with. Its address is reserved for documentation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct DemonstrationDto {
    pub id: String,
    pub title: String,
    pub message: String,
    pub lessons: Vec<String>,
    /// The example as a filled-in report, ready for the preview.
    pub report: ReportRequest,
}
