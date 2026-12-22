use jiff::{SignedDuration, Timestamp};

use crate::domains::banks::Bank;
use crate::domains::guidance::{Channel, ChannelKind, national_channels};
use crate::domains::links::{Clue, Link, disarm};
use crate::domains::privacy::{Removed, redact, redact_sender};
use crate::domains::reports::entities::{Arrival, Draft, Observation};
use crate::shared::errors::{DomainError, DomainResult};

const NAME_MAX: usize = 120;
const TEXT_MAX: usize = 4000;
/// How far ahead of the server a reporter's clock may be.
const CLOCK_SLACK: SignedDuration = SignedDuration::from_mins(10);

/// A cleaned picture: new pixels only, with the hidden areas painted over.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Screenshot {
    pub jpeg: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// A report that is ready for the reporter to review. Every text in it is free of the private details
/// this project recognizes, and no address in it opens by accident.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    pub subject: String,
    pub bank: String,
    pub address: String,
    pub host: String,
    pub received_at: Timestamp,
    pub arrival: Arrival,
    pub sender: Option<String>,
    pub observations: Vec<Observation>,
    pub description: Option<String>,
    pub suspicion: Option<String>,
    pub clues: Vec<Clue>,
    pub removed: Removed,
    pub screenshot: Option<Screenshot>,
    /// Who the reporter can send this to. Not part of the exported report.
    pub channels: Vec<Channel>,
    pub prepared_at: Timestamp,
}

impl Report {
    /// Checks `draft` and writes the report, without its screenshot.
    pub fn prepare(draft: Draft, now: Timestamp) -> DomainResult<Self> {
        let link = Link::parse(&draft.link)?;
        if draft.received_at > now + CLOCK_SLACK {
            return Err(
                DomainError::validation("The time you got the message is in the future.")
                    .with_field("receivedAt"),
            );
        }
        let mut removed = Removed::new();
        let typed_bank = line("bank", Some(draft.bank))?.ok_or_else(|| {
            DomainError::validation("Name the bank that the message claims to come from.")
                .with_field("bank")
        })?;
        let known_bank = Bank::named(&typed_bank);
        let bank = known_bank.map_or_else(
            || disarm(&redact(&typed_bank, &mut removed)),
            |bank| bank.name.to_owned(),
        );
        let sender = line("sender", draft.sender)?
            .map(|sender| disarm(&redact_sender(&sender, &mut removed)));
        let mut paragraph = |field, text| -> DomainResult<Option<String>> {
            Ok(cleaned(field, text, TEXT_MAX, true)?
                .map(|text| disarm(&redact(&text, &mut removed))))
        };
        let description = paragraph("description", draft.description)?;
        let suspicion = paragraph("suspicion", draft.suspicion)?;
        let address = link.safe_address(draft.keep_link_details, &mut removed);
        let mut observations = draft.observations;
        observations.sort_unstable();
        observations.dedup();

        Ok(Self {
            subject: format!("Suspected fake {bank} page at {}", link.safe_host()),
            bank,
            address,
            host: link.safe_host(),
            received_at: draft.received_at,
            arrival: draft.arrival,
            sender,
            observations,
            description,
            suspicion,
            clues: link.clues(known_bank),
            removed,
            screenshot: None,
            channels: channels(known_bank),
            prepared_at: now,
        })
    }
}

/// The bank first, then the national channels, then whoever hosts the page.
fn channels(bank: Option<&Bank>) -> Vec<Channel> {
    let bank = bank.map_or_else(
        || Channel {
            kind: ChannelKind::Bank,
            name: "Your bank".to_owned(),
            purpose: "The bank can warn others and ask for the page to be removed. Use the number \
                      printed on your card or passbook."
                .to_owned(),
            phone: None,
            email: None,
            website: None,
            source: None,
        },
        |bank| Channel {
            kind: ChannelKind::Bank,
            name: bank.name.to_owned(),
            purpose: "The bank can warn others and ask for the page to be removed.".to_owned(),
            phone: bank.fraud_phone.map(str::to_owned),
            email: Some(bank.phishing_email.to_owned()),
            website: Some(format!("https://www.{}", bank.domain)),
            source: Some(bank.source.to_owned()),
        },
    );
    let hosting = Channel {
        kind: ChannelKind::Hosting,
        name: "The company that hosts the page".to_owned(),
        purpose: "Look the name up at ICANN, which does not open the page, and send the report to \
                  the abuse contact it shows."
            .to_owned(),
        phone: None,
        email: None,
        website: Some("https://lookup.icann.org".to_owned()),
        source: None,
    };
    std::iter::once(bank)
        .chain(national_channels())
        .chain(std::iter::once(hosting))
        .collect()
}

fn line(field: &'static str, text: Option<String>) -> DomainResult<Option<String>> {
    cleaned(field, text, NAME_MAX, false)
}

/// Trims the text and drops invisible characters, which can reorder or hide what a reader sees.
/// Empty text counts as missing.
fn cleaned(
    field: &'static str,
    text: Option<String>,
    max: usize,
    multiline: bool,
) -> DomainResult<Option<String>> {
    let text: String = text
        .unwrap_or_default()
        .replace("\r\n", "\n")
        .chars()
        .filter_map(|symbol| match symbol {
            '\n' if multiline => Some('\n'),
            '\n' | '\r' | '\t' => Some(' '),
            _ if symbol.is_control() || reorders_text(symbol) => None,
            _ => Some(symbol),
        })
        .collect();
    let text = text.trim();
    if text.chars().count() > max {
        return Err(
            DomainError::validation(format!("Use at most {max} characters."))
                .with_field(field)
                .with_context("max", max),
        );
    }
    Ok((!text.is_empty()).then(|| text.to_owned()))
}

/// Direction overrides and invisible spaces. Joiners stay, because Indic scripts need them.
fn reorders_text(symbol: char) -> bool {
    matches!(
        symbol,
        '\u{200B}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}'
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn now() -> Timestamp {
        "2026-12-22T12:00:00Z".parse().expect("a time")
    }

    pub(crate) fn draft() -> Draft {
        Draft {
            link: "https://sbi-kyc.example/login?id=77".to_owned(),
            bank: "sbi".to_owned(),
            received_at: "2026-12-22T09:30:00Z".parse().expect("a time"),
            arrival: Arrival::Sms,
            sender: Some("VM-SBIKYC".to_owned()),
            observations: vec![
                Observation::AsksCode,
                Observation::LooksLikeBank,
                Observation::AsksCode,
            ],
            description: Some("It asked for my OTP. My card is 4111 1111 1111 1111.".to_owned()),
            suspicion: Some("I think http://sbi-kyc.example copies the bank.".to_owned()),
            keep_link_details: false,
            screenshot: None,
        }
    }

    #[test]
    fn prepares_a_report_without_private_details() {
        let report = Report::prepare(draft(), now()).expect("a report");
        assert_eq!(
            report.subject,
            "Suspected fake State Bank of India page at sbi-kyc[.]example"
        );
        assert_eq!(
            report.address,
            "hxxps://sbi-kyc[.]example/login?id=[removed]"
        );
        assert_eq!(
            report.description.as_deref(),
            Some("It asked for my OTP. My card is [card number removed].")
        );
        assert_eq!(
            report.suspicion.as_deref(),
            Some("I think hxxp://sbi-kyc[.]example copies the bank.")
        );
        assert_eq!(
            report.observations,
            [Observation::LooksLikeBank, Observation::AsksCode]
        );
        assert_eq!(
            report.channels[0].email.as_deref(),
            Some("report.phishing@sbi.co.in")
        );
        assert!(!format!("{report:?}").contains("4111"));
    }

    #[test]
    fn an_unknown_bank_gets_no_invented_contact() {
        let report = Report::prepare(
            Draft {
                bank: "Example Bank".to_owned(),
                ..draft()
            },
            now(),
        )
        .expect("a report");
        assert_eq!(report.bank, "Example Bank");
        assert_eq!(report.channels[0].email, None);
        assert_eq!(report.channels[0].phone, None);
    }

    #[test]
    fn names_the_field_that_is_wrong() {
        let cases = [
            (
                Draft {
                    link: "nothing".to_owned(),
                    ..draft()
                },
                "link",
            ),
            (
                Draft {
                    bank: " \u{200B} ".to_owned(),
                    ..draft()
                },
                "bank",
            ),
            (
                Draft {
                    received_at: now() + SignedDuration::from_hours(1),
                    ..draft()
                },
                "receivedAt",
            ),
            (
                Draft {
                    sender: Some("a".repeat(NAME_MAX + 1)),
                    ..draft()
                },
                "sender",
            ),
            (
                Draft {
                    description: Some("a".repeat(TEXT_MAX + 1)),
                    ..draft()
                },
                "description",
            ),
        ];
        for (draft, expected) in cases {
            match Report::prepare(draft, now()).expect_err(expected) {
                DomainError::Validation { field, .. } => {
                    assert_eq!(field.as_deref(), Some(expected))
                }
                error => panic!("{error}"),
            }
        }
    }

    #[test]
    fn drops_characters_that_reorder_text() {
        let report = Report::prepare(
            Draft {
                sender: Some("SBI\u{202E}\nBank".to_owned()),
                description: Some("one\r\ntwo\u{0007}".to_owned()),
                ..draft()
            },
            now(),
        )
        .expect("a report");
        assert_eq!(report.sender.as_deref(), Some("SBI Bank"));
        assert_eq!(report.description.as_deref(), Some("one\ntwo"));
    }
}
