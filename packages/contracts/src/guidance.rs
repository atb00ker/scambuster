use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// A bank with a verified contact.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct BankDto {
    pub id: String,
    pub name: String,
}

/// A link to an official contact.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ContactDto {
    pub label: String,
    /// An `https:` or `mailto:` address.
    pub href: String,
}

/// Where a person can report.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ChannelDto {
    pub name: String,
    /// When to use it.
    pub purpose: String,
    /// `null` for a bank without a verified contact.
    pub contact: Option<ContactDto>,
}

/// The next steps after one thing that happened, in order.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct GuideDto {
    pub title: String,
    pub steps: Vec<String>,
}

/// What the two pages show. The same for everyone.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct GuidanceDto {
    pub banks: Vec<BankDto>,
    pub channels: Vec<ChannelDto>,
    /// The most urgent first.
    pub guides: Vec<GuideDto>,
    /// How long a submitted report is kept.
    pub days_kept: u32,
}
