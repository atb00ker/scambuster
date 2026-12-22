//! Fictional examples to practice with. Every address uses a name reserved for documentation, so no
//! example can lead to a real page.

use jiff::Timestamp;

use crate::domains::reports::{Arrival, Draft, Observation};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Demonstration {
    pub id: &'static str,
    pub title: &'static str,
    /// The message as the person in the example got it.
    pub message: &'static str,
    /// What to notice, and what to do instead.
    pub lessons: &'static [&'static str],
    /// The example as a filled-in report.
    pub draft: Draft,
}

pub fn demonstrations() -> Vec<Demonstration> {
    let draft =
        |link: &str, arrival, sender: &str, observations, description: &str, suspicion: &str| {
            Draft {
                link: link.to_owned(),
                bank: "Example Bank".to_owned(),
                received_at: Timestamp::constant(1_795_152_600, 0),
                arrival,
                sender: Some(sender.to_owned()),
                observations,
                description: Some(description.to_owned()),
                suspicion: Some(suspicion.to_owned()),
                keep_link_details: false,
                screenshot: None,
            }
        };
    vec![
        Demonstration {
            id: "blocked-account",
            title: "The account that will be blocked today",
            message: "Dear customer, your Example Bank account will be blocked today. Update KYC: \
                      http://examplebank-kyc.example/login?m=48151",
            lessons: &[
                "It creates a hurry. A bank does not block an account over an SMS link.",
                "The name in the address is not the bank's website.",
                "The number at the end of the link tells the sender who opened it.",
                "Call the bank on the number printed on your card instead.",
            ],
            draft: draft(
                "http://examplebank-kyc.example/login?m=48151",
                Arrival::Sms,
                "EX-KYCUPD",
                vec![Observation::LooksLikeBank, Observation::ThreatensBlock],
                "The SMS said that my account would be blocked today unless I update my KYC.",
                "I think the page copies the bank to collect passwords.",
            ),
        },
        Demonstration {
            id: "name-before-the-at-sign",
            title: "The real name in the wrong place",
            message: "Your reward points expire tonight. Claim now: \
                      https://examplebank.example@points.invalid.example/claim",
            lessons: &[
                "The website is what comes after the @ sign, not before it.",
                "A reward that expires tonight is another way to create a hurry.",
                "Open the bank's own app to see your points.",
            ],
            draft: draft(
                "https://examplebank.example@points.invalid.example/claim",
                Arrival::WhatsApp,
                "Example Bank Rewards",
                vec![Observation::PromisesReward, Observation::AsksCard],
                "The message promised reward points and the form asked for a card number.",
                "I think the bank did not send this.",
            ),
        },
        Demonstration {
            id: "app-from-a-message",
            title: "The app that did not come from a store",
            message: "Example Bank: install the new security app to keep using net banking. \
                      https://203.0.113.10/ExampleBank.apk",
            lessons: &[
                "An app from a message can read your OTPs.",
                "The address is a number, which a bank does not use.",
                "Install a bank's app only from the phone's own app store.",
            ],
            draft: draft(
                "https://203.0.113.10/ExampleBank.apk",
                Arrival::PhoneCall,
                "A caller who said they were from the bank",
                vec![Observation::AsksApp],
                "The caller stayed on the line and told me to install the app.",
                "I think the app would read my messages.",
            ),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::links::{ClueKind, Link};
    use crate::domains::reports::Report;

    #[test]
    fn every_example_uses_a_reserved_address_and_makes_a_report() {
        for example in demonstrations() {
            let link = Link::parse(&example.draft.link).expect("an address");
            assert!(
                link.host().ends_with(".example") || link.host().starts_with("203.0.113."),
                "{}",
                example.id
            );
            assert!(
                example.message.contains(&example.draft.link),
                "{}",
                example.id
            );
            let now = example.draft.received_at;
            let report = Report::prepare(example.draft, now).expect(example.id);
            assert!(!report.clues.is_empty(), "{}", example.id);
        }
    }

    #[test]
    fn the_examples_show_different_tricks() {
        let kinds: Vec<Vec<ClueKind>> = demonstrations()
            .into_iter()
            .map(|example| {
                let link = Link::parse(&example.draft.link).expect("an address");
                link.clues(None).into_iter().map(|clue| clue.kind).collect()
            })
            .collect();
        assert!(kinds[0].contains(&ClueKind::NotEncrypted));
        assert!(kinds[1].contains(&ClueKind::HiddenHost));
        assert!(kinds[2].contains(&ClueKind::AppDownload));
    }
}
