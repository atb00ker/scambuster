//! Maps between the domain and the contracts.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use jiff::Timestamp;
use scambuster_contracts::{
    ArrivalDto, BankDto, ChannelDto, ContactDto, GuidanceDto, GuideDto, HiddenAreaDto,
    ReportRequest, ScreenshotRequest, SubmittedDto,
};
use scambuster_core::{
    Arrival, BANKS, Channel, DAYS_KEPT, DomainError, DomainResult, Draft, GUIDES, HiddenArea,
    ScreenshotDraft, Submitted, channels,
};

/// The largest screenshot, in bytes of the file.
const SCREENSHOT_MAX: usize = 5 * 1024 * 1024;

pub fn draft(request: ReportRequest) -> DomainResult<Draft> {
    let received_at: Timestamp = request.received_at.parse().map_err(|_| {
        DomainError::validation(
            "Send the time as RFC 3339 with an offset, for example 2026-12-22T15:00:00+05:30.",
        )
        .with_field("receivedAt")
    })?;
    Ok(Draft {
        link: request.link,
        bank: request.bank,
        received_at,
        arrival: arrival(request.arrival),
        note: request.note,
        screenshot: request.screenshot.map(screenshot_draft).transpose()?,
    })
}

fn screenshot_draft(request: ScreenshotRequest) -> DomainResult<ScreenshotDraft> {
    let invalid = |message| DomainError::validation(message).with_field("screenshot");
    let bytes = STANDARD
        .decode(request.data)
        .map_err(|_| invalid("Send the screenshot as base64."))?;
    if bytes.len() > SCREENSHOT_MAX {
        return Err(invalid("Use a screenshot of at most 5 MB."));
    }
    let hidden_areas = request
        .hidden_areas
        .into_iter()
        .map(|area: HiddenAreaDto| HiddenArea {
            left: area.left,
            top: area.top,
            width: area.width,
            height: area.height,
        })
        .collect();
    Ok(ScreenshotDraft {
        bytes,
        hidden_areas,
    })
}

pub fn submitted(submitted: Submitted) -> SubmittedDto {
    SubmittedDto {
        channels: submitted.channels.into_iter().map(channel).collect(),
    }
}

pub fn guidance() -> GuidanceDto {
    GuidanceDto {
        banks: BANKS
            .iter()
            .map(|bank| BankDto {
                id: bank.id.to_owned(),
                name: bank.name.to_owned(),
            })
            .collect(),
        channels: channels(None).into_iter().map(channel).collect(),
        guides: GUIDES
            .iter()
            .map(|guide| GuideDto {
                title: guide.title.to_owned(),
                steps: guide.steps.iter().map(|step| (*step).to_owned()).collect(),
            })
            .collect(),
        days_kept: DAYS_KEPT,
    }
}

fn channel(channel: Channel) -> ChannelDto {
    ChannelDto {
        name: channel.name,
        purpose: channel.purpose,
        contact: channel.contact.map(|contact| ContactDto {
            label: contact.label,
            href: contact.href,
        }),
    }
}

fn arrival(value: ArrivalDto) -> Arrival {
    match value {
        ArrivalDto::Sms => Arrival::Sms,
        ArrivalDto::WhatsApp => Arrival::WhatsApp,
        ArrivalDto::Email => Arrival::Email,
        ArrivalDto::PhoneCall => Arrival::PhoneCall,
        ArrivalDto::SocialMedia => Arrival::SocialMedia,
        ArrivalDto::SearchResult => Arrival::SearchResult,
        ArrivalDto::Other => Arrival::Other,
    }
}
