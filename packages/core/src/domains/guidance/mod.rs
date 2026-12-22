//! What to do next, and the official channels to do it through.
//!
//! The channels were read on their own pages in `source` on `banks::CHECKED_ON`.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChannelKind {
    Bank,
    Police,
    Government,
    Hosting,
}

/// Where a person can report or get help. Scambuster never contacts one itself.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Channel {
    pub kind: ChannelKind,
    pub name: String,
    pub purpose: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    /// The official page that shows this contact.
    pub source: Option<String>,
}

/// The national channels, in the order a person who lost money needs them.
pub fn national_channels() -> Vec<Channel> {
    vec![
        Channel {
            kind: ChannelKind::Police,
            name: "National Cyber Crime Reporting Portal".to_owned(),
            purpose: "Money left your account, or you want to file a complaint. Call at once when \
                      money is gone."
                .to_owned(),
            phone: Some("1930".to_owned()),
            email: None,
            website: Some("https://cybercrime.gov.in".to_owned()),
            source: Some("https://sancharsaathi.gov.in/sfc/".to_owned()),
        },
        Channel {
            kind: ChannelKind::Government,
            name: "Sanchar Saathi (Chakshu)".to_owned(),
            purpose: "The fake message came by call, SMS or WhatsApp in the last 30 days and you \
                      lost no money."
                .to_owned(),
            phone: None,
            email: None,
            website: Some("https://sancharsaathi.gov.in/sfc/".to_owned()),
            source: Some("https://sancharsaathi.gov.in/sfc/".to_owned()),
        },
        Channel {
            kind: ChannelKind::Government,
            name: "CERT-In, the national computer emergency team".to_owned(),
            purpose: "A fake page is online and you want the national team to know.".to_owned(),
            phone: Some("1800 11 4949".to_owned()),
            email: Some("incident@cert-in.org.in".to_owned()),
            website: Some("https://www.cert-in.org.in".to_owned()),
            source: Some(
                "https://www.csk.gov.in/documents/CERT-In-NCSAM-Book_2025-10-01.pdf".to_owned(),
            ),
        },
    ]
}

/// What happened to the person.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Situation {
    ReceivedOnly,
    OpenedLink,
    EnteredDetails,
    InstalledApp,
    LostMoney,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Guide {
    pub situation: Situation,
    pub title: &'static str,
    pub urgent: bool,
    pub steps: &'static [&'static str],
}

/// A word this project uses with care.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Meaning {
    pub term: &'static str,
    pub text: &'static str,
}

pub const MEANINGS: &[Meaning] = &[
    Meaning {
        term: "Observed",
        text: "Something you saw yourself, such as a page that asked for an OTP.",
    },
    Meaning {
        term: "Suspected",
        text: "What you think is going on. A clue in an address is a reason to look closer, not proof.",
    },
    Meaning {
        term: "Confirmed",
        text: "Your bank, the police or another authority checked it and told you. Scambuster cannot confirm anything.",
    },
];

pub const GUIDES: &[Guide] = &[
    Guide {
        situation: Situation::LostMoney,
        title: "Money left my account",
        urgent: true,
        steps: &[
            "Call 1930 now. The sooner they know, the better the chance to stop the money.",
            "Call your bank on the number printed on your card or passbook. Ask them to block the account, card and UPI, and write down the complaint number.",
            "File the complaint at cybercrime.gov.in. Type the address yourself.",
            "Keep the message, the bank's SMS and any receipt. Do not delete them.",
            "Ignore anyone who offers to get the money back for a fee. That is a second scam.",
        ],
    },
    Guide {
        situation: Situation::EnteredDetails,
        title: "I typed a password, card number, PIN or OTP",
        urgent: true,
        steps: &[
            "Call your bank on the number printed on your card or passbook, not a number from the message. Ask them to block what you gave away.",
            "Change your net banking password and PIN in the bank's own app, or by typing the bank's address yourself. Change it anywhere else you use the same password.",
            "Look through your recent transactions with the bank. If money is gone, call 1930 at once.",
            "Do not share an OTP with anyone who calls about this, even if they say they are from the bank.",
            "Prepare a report here and send it to your bank.",
        ],
    },
    Guide {
        situation: Situation::InstalledApp,
        title: "I installed an app from the message",
        urgent: true,
        steps: &[
            "Turn on flight mode, so that the app cannot send messages or read new OTPs.",
            "From another phone, call your bank on the number printed on your card or passbook and ask them to block net banking and UPI.",
            "Uninstall the app. If it will not go away, back up your photos and reset the phone, or ask someone you trust to do it.",
            "Change your passwords from another device.",
            "If money is gone, call 1930 at once.",
        ],
    },
    Guide {
        situation: Situation::OpenedLink,
        title: "I opened the link but typed nothing",
        urgent: false,
        steps: &[
            "Close the page and do not open it again, not even to take a screenshot.",
            "If a file was downloaded, delete it without opening it.",
            "Watch your account for a few days. Call your bank if something looks wrong.",
            "Prepare a report here and send it to your bank.",
        ],
    },
    Guide {
        situation: Situation::ReceivedOnly,
        title: "I only got the message",
        urgent: false,
        steps: &[
            "Do not open the link, reply or call the number in the message.",
            "If you are not sure, call your bank on the number printed on your card or passbook.",
            "Prepare a report here. Copy the address without opening it, and take a screenshot of the message only.",
            "Block the sender and warn family members who might get the same message.",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urgent_guides_come_first_and_start_with_a_call_or_containment() {
        let urgent: Vec<bool> = GUIDES.iter().map(|guide| guide.urgent).collect();
        assert_eq!(urgent, [true, true, true, false, false]);
        assert!(GUIDES[0].steps[0].contains("1930"));
    }

    #[test]
    fn every_channel_can_be_reached_and_shows_its_source() {
        for channel in national_channels() {
            assert!(channel.website.is_some(), "{}", channel.name);
            assert!(channel.source.is_some(), "{}", channel.name);
        }
    }

    #[test]
    fn no_guide_asks_to_visit_the_page() {
        for guide in GUIDES {
            for step in guide.steps {
                assert!(!step.to_lowercase().contains("visit the"), "{step}");
            }
        }
    }
}
