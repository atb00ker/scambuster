use jiff::{SignedDuration, Timestamp};

use crate::domains::banks::Bank;
use crate::domains::links::{Clue, Link, disarm};
use crate::domains::privacy::{Removed, redact};
use crate::domains::reports::entities::{Arrival, Draft};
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

/// A report that is ready to store. Every text in it is free of the private details
/// this project recognizes, and no address in it opens by accident.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    pub subject: String,
    pub bank: String,
    pub address: String,
    pub received_at: Timestamp,
    pub arrival: Arrival,
    pub note: Option<String>,
    pub clues: Vec<Clue>,
    pub removed: Removed,
    pub screenshot: Option<Screenshot>,
    pub submitted_at: Timestamp,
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
        let typed_bank = cleaned("bank", Some(draft.bank), NAME_MAX, false)?.ok_or_else(|| {
            DomainError::validation("Name the bank that the message claims to come from.")
                .with_field("bank")
        })?;
        let known_bank = Bank::named(&typed_bank);
        let bank = known_bank.map_or_else(
            || disarm(&redact(&typed_bank, &mut removed)),
            |bank| bank.name.to_owned(),
        );
        let note = cleaned("note", draft.note, TEXT_MAX, true)?
            .map(|note| disarm(&redact(&note, &mut removed)));
        let address = link.safe_address(&mut removed);

        Ok(Self {
            subject: format!("Suspected fake {bank} page at {}", link.safe_host()),
            bank,
            address,
            received_at: draft.received_at,
            arrival: draft.arrival,
            note,
            clues: link.clues(known_bank),
            removed,
            screenshot: None,
            submitted_at: now,
        })
    }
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
            note: Some(
                "http://sbi-kyc.example asked for my OTP. My card is 4111 1111 1111 1111."
                    .to_owned(),
            ),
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
            report.note.as_deref(),
            Some("hxxp://sbi-kyc[.]example asked for my OTP. My card is [card number removed].")
        );
        assert!(!format!("{report:?}").contains("4111"));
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
                    bank: "a".repeat(NAME_MAX + 1),
                    ..draft()
                },
                "bank",
            ),
            (
                Draft {
                    note: Some("a".repeat(TEXT_MAX + 1)),
                    ..draft()
                },
                "note",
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
                bank: "My\u{202E}\nBank".to_owned(),
                note: Some("one\r\ntwo\u{0007}".to_owned()),
                ..draft()
            },
            now(),
        )
        .expect("a report");
        assert_eq!(report.bank, "My Bank");
        assert_eq!(report.note.as_deref(), Some("one\ntwo"));
    }
}
