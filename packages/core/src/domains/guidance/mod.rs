//! What to do next, and the official channels to do it through.
//!
//! The channels were read on their own pages in `source` on `banks::CHECKED_ON`.

use crate::domains::banks::Bank;

/// A link to an official contact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Contact {
    pub label: String,
    /// An `https:` or `mailto:` address.
    pub href: String,
}

impl Contact {
    fn email(address: &str) -> Self {
        Self {
            label: address.to_owned(),
            href: format!("mailto:{address}"),
        }
    }

    fn website(label: &str, href: &str) -> Self {
        Self {
            label: label.to_owned(),
            href: href.to_owned(),
        }
    }
}

/// Where a person can report. Scambuster never contacts one itself.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Channel {
    pub name: String,
    pub purpose: String,
    pub contact: Option<Contact>,
    /// The official page that shows this contact.
    pub source: Option<&'static str>,
}

/// Everyone to tell about a fake page, starting with `bank`, the name in the report.
pub fn channels(bank: Option<&str>) -> Vec<Channel> {
    let bank = bank.and_then(Bank::named).map_or_else(
        || Channel {
            name: bank.unwrap_or("Your Bank").to_owned(),
            purpose: "Call the number on your card or passbook. The bank can warn other customers \
                      and ask for the page to be removed."
                .to_owned(),
            contact: None,
            source: None,
        },
        |bank| Channel {
            name: bank.name.to_owned(),
            purpose: "The bank can warn other customers and ask for the page to be removed."
                .to_owned(),
            contact: Some(Contact::email(bank.phishing_email)),
            source: Some(bank.source),
        },
    );
    vec![
        bank,
        Channel {
            name: "Cyber Crime Portal".to_owned(),
            purpose: "File a police complaint, or report a suspicious website, even if you lost \
                      nothing."
                .to_owned(),
            contact: Some(Contact::website(
                "cybercrime.gov.in",
                "https://cybercrime.gov.in",
            )),
            source: Some("https://www.pib.gov.in/PressReleasePage.aspx?PRID=2036395"),
        },
        Channel {
            name: "Chakshu".to_owned(),
            purpose: "For a fake call, SMS or WhatsApp message in the last 30 days, when you lost \
                      no money."
                .to_owned(),
            contact: Some(Contact::website(
                "sancharsaathi.gov.in",
                "https://sancharsaathi.gov.in/sfc/",
            )),
            source: Some("https://sancharsaathi.gov.in/sfc/"),
        },
        Channel {
            name: "CERT-In".to_owned(),
            purpose: "Tell the national computer emergency team that a fake page is online."
                .to_owned(),
            contact: Some(Contact::email("incident@cert-in.org.in")),
            source: Some("https://www.csk.gov.in/documents/CERT-In-NCSAM-Book_2025-10-01.pdf"),
        },
        Channel {
            name: "Google Safe Browsing".to_owned(),
            purpose: "Ask Google to warn other people who open the page.".to_owned(),
            contact: Some(Contact::website(
                "Report The Page To Google",
                "https://www.google.com/safebrowsing/report_phish/",
            )),
            source: Some("https://developers.google.com/safe-browsing/v4/reporting"),
        },
    ]
}

/// The next steps after one thing that happened, in order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Guide {
    pub title: &'static str,
    pub steps: &'static [&'static str],
}

/// The most urgent first.
pub const GUIDES: &[Guide] = &[
    Guide {
        title: "You Shared A Password, Card Number, PIN Or OTP",
        steps: &[
            "Call your bank on the number on your card or passbook. Ask them to block what you shared.",
            "Change your password and PIN in the bank's own app.",
            "Check your recent transactions.",
        ],
    },
    Guide {
        title: "You Installed An App",
        steps: &[
            "Turn on flight mode.",
            "From another phone, call your bank and ask them to block net banking and UPI.",
            "Remove the app, then change your passwords from another device.",
        ],
    },
    Guide {
        title: "You Only Opened The Link",
        steps: &[
            "Close the page and don't open it again.",
            "Delete anything it downloaded.",
            "Watch your account for a few days.",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_listed_bank_comes_first_with_its_contact() {
        let channels = channels(Some("State Bank of India"));
        assert_eq!(channels[0].name, "State Bank of India");
        assert_eq!(
            channels[0].contact,
            Some(Contact::email("report.phishing@sbi.co.in"))
        );
        assert_eq!(channels.len(), 5);
    }

    #[test]
    fn another_bank_gets_no_invented_contact() {
        let named = channels(Some("Example Bank"));
        assert_eq!(named[0].name, "Example Bank");
        assert_eq!(named[0].contact, None);
        assert_eq!(channels(None)[0].name, "Your Bank");
    }

    #[test]
    fn every_contact_shows_its_source() {
        for channel in channels(Some("sbi")) {
            assert!(channel.contact.is_some(), "{}", channel.name);
            assert!(channel.source.is_some(), "{}", channel.name);
        }
    }
}
