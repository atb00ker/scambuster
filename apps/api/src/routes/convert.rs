//! Maps between the domain and the contracts.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use jiff::Timestamp;
use scambuster_contracts::{
    ArrivalDto, BankDto, ChannelDto, ChannelKindDto, ClueDto, ClueKindDto, DemonstrationDto,
    GuidanceDto, GuideDto, HiddenAreaDto, MeaningDto, ObservationDto, ReportDto, ReportRequest,
    ScreenshotDto, ScreenshotRequest, SituationDto,
};
use scambuster_core::{
    Arrival, Bank, CHECKED_ON, Channel, ChannelKind, Clue, ClueKind, Demonstration, DomainError,
    DomainResult, Draft, GUIDES, Guide, HiddenArea, MEANINGS, Meaning, Observation, Report,
    Screenshot, ScreenshotDraft, Situation, national_channels,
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
        sender: request.sender,
        observations: request.observations.into_iter().map(observation).collect(),
        description: request.description,
        suspicion: request.suspicion,
        keep_link_details: request.keep_link_details,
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

pub fn report(report: Report) -> ReportDto {
    ReportDto {
        text: report.text(),
        subject: report.subject,
        address: report.address,
        clues: report
            .clues
            .into_iter()
            .map(|clue: Clue| ClueDto {
                kind: clue_kind(clue.kind),
                text: clue.text,
            })
            .collect(),
        removed: report
            .removed
            .into_iter()
            .map(|detail| detail.label().to_owned())
            .collect(),
        screenshot: report.screenshot.map(|picture: Screenshot| ScreenshotDto {
            media_type: "image/jpeg".to_owned(),
            data: STANDARD.encode(picture.jpeg),
            width: picture.width,
            height: picture.height,
        }),
        channels: report.channels.into_iter().map(channel).collect(),
    }
}

pub fn bank(bank: &Bank) -> BankDto {
    BankDto {
        id: bank.id.to_owned(),
        name: bank.name.to_owned(),
        website: format!("https://www.{}", bank.domain),
        phishing_email: bank.phishing_email.to_owned(),
        fraud_phone: bank.fraud_phone.map(str::to_owned),
        source: bank.source.to_owned(),
        checked_on: CHECKED_ON.to_owned(),
    }
}

pub fn guidance() -> GuidanceDto {
    GuidanceDto {
        guides: GUIDES
            .iter()
            .map(|guide: &Guide| GuideDto {
                situation: situation(guide.situation),
                title: guide.title.to_owned(),
                urgent: guide.urgent,
                steps: owned(guide.steps),
            })
            .collect(),
        channels: national_channels().into_iter().map(channel).collect(),
        meanings: MEANINGS
            .iter()
            .map(|meaning: &Meaning| MeaningDto {
                term: meaning.term.to_owned(),
                text: meaning.text.to_owned(),
            })
            .collect(),
        checked_on: CHECKED_ON.to_owned(),
    }
}

pub fn demonstration(example: Demonstration) -> DemonstrationDto {
    let draft = example.draft;
    DemonstrationDto {
        id: example.id.to_owned(),
        title: example.title.to_owned(),
        message: example.message.to_owned(),
        lessons: owned(example.lessons),
        report: ReportRequest {
            link: draft.link,
            bank: draft.bank,
            received_at: draft.received_at.to_string(),
            arrival: arrival_dto(draft.arrival),
            sender: draft.sender,
            observations: draft
                .observations
                .into_iter()
                .map(observation_dto)
                .collect(),
            description: draft.description,
            suspicion: draft.suspicion,
            keep_link_details: draft.keep_link_details,
            screenshot: None,
        },
    }
}

fn channel(channel: Channel) -> ChannelDto {
    ChannelDto {
        kind: channel_kind(channel.kind),
        name: channel.name,
        purpose: channel.purpose,
        phone: channel.phone,
        email: channel.email,
        website: channel.website,
        source: channel.source,
    }
}

fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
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

fn arrival_dto(value: Arrival) -> ArrivalDto {
    match value {
        Arrival::Sms => ArrivalDto::Sms,
        Arrival::WhatsApp => ArrivalDto::WhatsApp,
        Arrival::Email => ArrivalDto::Email,
        Arrival::PhoneCall => ArrivalDto::PhoneCall,
        Arrival::SocialMedia => ArrivalDto::SocialMedia,
        Arrival::SearchResult => ArrivalDto::SearchResult,
        Arrival::Other => ArrivalDto::Other,
    }
}

fn observation(value: ObservationDto) -> Observation {
    match value {
        ObservationDto::LooksLikeBank => Observation::LooksLikeBank,
        ObservationDto::AsksPassword => Observation::AsksPassword,
        ObservationDto::AsksCode => Observation::AsksCode,
        ObservationDto::AsksCard => Observation::AsksCard,
        ObservationDto::AsksIdentity => Observation::AsksIdentity,
        ObservationDto::AsksApp => Observation::AsksApp,
        ObservationDto::ThreatensBlock => Observation::ThreatensBlock,
        ObservationDto::PromisesReward => Observation::PromisesReward,
    }
}

fn observation_dto(value: Observation) -> ObservationDto {
    match value {
        Observation::LooksLikeBank => ObservationDto::LooksLikeBank,
        Observation::AsksPassword => ObservationDto::AsksPassword,
        Observation::AsksCode => ObservationDto::AsksCode,
        Observation::AsksCard => ObservationDto::AsksCard,
        Observation::AsksIdentity => ObservationDto::AsksIdentity,
        Observation::AsksApp => ObservationDto::AsksApp,
        Observation::ThreatensBlock => ObservationDto::ThreatensBlock,
        Observation::PromisesReward => ObservationDto::PromisesReward,
    }
}

fn clue_kind(value: ClueKind) -> ClueKindDto {
    match value {
        ClueKind::OfficialAddress => ClueKindDto::OfficialAddress,
        ClueKind::OtherBankAddress => ClueKindDto::OtherBankAddress,
        ClueKind::OutsideBankZone => ClueKindDto::OutsideBankZone,
        ClueKind::BorrowedName => ClueKindDto::BorrowedName,
        ClueKind::HiddenHost => ClueKindDto::HiddenHost,
        ClueKind::NumericHost => ClueKindDto::NumericHost,
        ClueKind::LookalikeLetters => ClueKindDto::LookalikeLetters,
        ClueKind::ShortAddress => ClueKindDto::ShortAddress,
        ClueKind::AppDownload => ClueKindDto::AppDownload,
        ClueKind::NotEncrypted => ClueKindDto::NotEncrypted,
    }
}

fn channel_kind(value: ChannelKind) -> ChannelKindDto {
    match value {
        ChannelKind::Bank => ChannelKindDto::Bank,
        ChannelKind::Police => ChannelKindDto::Police,
        ChannelKind::Government => ChannelKindDto::Government,
        ChannelKind::Hosting => ChannelKindDto::Hosting,
    }
}

fn situation(value: Situation) -> SituationDto {
    match value {
        Situation::ReceivedOnly => SituationDto::ReceivedOnly,
        Situation::OpenedLink => SituationDto::OpenedLink,
        Situation::EnteredDetails => SituationDto::EnteredDetails,
        Situation::InstalledApp => SituationDto::InstalledApp,
        Situation::LostMoney => SituationDto::LostMoney,
    }
}
