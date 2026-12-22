//! Clues in the text of an address. A clue helps a person look closer. It is never a verdict.

use url::Host;

use crate::domains::banks::{BANK_ZONE, BANKS, Bank, within};
use crate::domains::links::Link;

/// Services whose short addresses hide where they lead.
const SHORTENERS: &[&str] = &[
    "bit.ly",
    "cutt.ly",
    "goo.gl",
    "is.gd",
    "ow.ly",
    "rb.gy",
    "s.id",
    "shorturl.at",
    "t.co",
    "t.ly",
    "tinyurl.com",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClueKind {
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

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Clue {
    pub kind: ClueKind,
    pub text: String,
}

impl Link {
    /// What the address alone shows, for a message that claims to come from `claimed`.
    pub fn clues(&self, claimed: Option<&Bank>) -> Vec<Clue> {
        let mut clues = Vec::new();
        let mut add = |kind, text: String| clues.push(Clue { kind, text });

        let shortened = SHORTENERS.iter().any(|service| within(&self.host, service));
        let numeric = !matches!(self.url.host(), Some(Host::Domain(_)));
        if shortened {
            add(
                ClueKind::ShortAddress,
                "The address is a short link, which hides where it leads. Do not open it to find out."
                    .to_owned(),
            );
        } else if numeric {
            add(
                ClueKind::NumericHost,
                "The address is a number instead of a name. A bank does not send such links."
                    .to_owned(),
            );
        } else {
            self.name_clues(claimed, &mut add);
        }

        if !self.url.username().is_empty() {
            add(
                ClueKind::HiddenHost,
                format!(
                    "The part before the @ sign is not the website. The link leads to {}.",
                    self.safe_host()
                ),
            );
        }
        if self.host.split('.').any(|label| label.starts_with("xn--")) {
            add(
                ClueKind::LookalikeLetters,
                "The name uses letters outside plain English, which can imitate another name."
                    .to_owned(),
            );
        }
        if self.url.path().to_ascii_lowercase().ends_with(".apk") {
            add(
                ClueKind::AppDownload,
                "The link downloads an Android app. Do not install an app from a message."
                    .to_owned(),
            );
        }
        if self.url.scheme() == "http" {
            add(
                ClueKind::NotEncrypted,
                "The address does not start with https. A bank's sign-in page always does."
                    .to_owned(),
            );
        }
        clues
    }

    /// Clues in the registered name, by the official websites this project knows.
    fn name_clues(&self, claimed: Option<&Bank>, add: &mut impl FnMut(ClueKind, String)) {
        let owner = BANKS.iter().find(|bank| bank.owns(&self.host));
        match (owner, claimed) {
            (Some(owner), Some(claimed)) if owner != claimed => add(
                ClueKind::OtherBankAddress,
                format!(
                    "The address belongs to {}, not to {}.",
                    owner.name, claimed.name
                ),
            ),
            (Some(owner), _) => add(
                ClueKind::OfficialAddress,
                format!(
                    "The address belongs to {}. The message can still be fake, so check with the bank.",
                    owner.name
                ),
            ),
            (None, _) if !within(&self.host, BANK_ZONE) => add(
                ClueKind::OutsideBankZone,
                "The name does not end in .bank.in. The Reserve Bank of India told every bank to \
                 move its website there by 31 October 2025. An older official address can still \
                 exist, so check with the bank."
                    .to_owned(),
            ),
            (None, _) => {}
        }
        if owner.is_none() && self.borrows_name() {
            add(
                ClueKind::BorrowedName,
                "The address contains a bank's name but is not that bank's known website."
                    .to_owned(),
            );
        }
    }

    fn borrows_name(&self) -> bool {
        let inside = self.host.contains("bank.in.") || self.host.contains("bank-in.");
        inside
            || BANKS
                .iter()
                .flat_map(|bank| bank.nicknames)
                .any(|nickname| self.host.contains(nickname))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(address: &str, bank: Option<&str>) -> Vec<ClueKind> {
        Link::parse(address)
            .expect("an address")
            .clues(bank.and_then(Bank::named))
            .into_iter()
            .map(|clue| clue.kind)
            .collect()
    }

    #[test]
    fn finds_the_usual_tricks() {
        use ClueKind::*;
        for (address, expected) in [
            (
                "https://sbi-kyc.example/",
                vec![OutsideBankZone, BorrowedName],
            ),
            (
                "https://sbi.bank.in.login.example/",
                vec![OutsideBankZone, BorrowedName],
            ),
            (
                "https://sbi.bank.in@login.example/",
                vec![OutsideBankZone, HiddenHost],
            ),
            ("https://192.0.2.7/", vec![NumericHost]),
            ("https://bit.ly/abc", vec![ShortAddress]),
            (
                "https://bänk.example/",
                vec![OutsideBankZone, LookalikeLetters],
            ),
            (
                "http://bank.example/Update.APK",
                vec![OutsideBankZone, AppDownload, NotEncrypted],
            ),
        ] {
            assert_eq!(kinds(address, Some("sbi")), expected, "{address}");
        }
    }

    #[test]
    fn an_official_address_is_not_called_safe() {
        assert_eq!(
            kinds("https://retail.sbi.bank.in/", Some("sbi")),
            [ClueKind::OfficialAddress]
        );
        assert_eq!(
            kinds("https://retail.sbi.bank.in/", Some("hdfc")),
            [ClueKind::OtherBankAddress]
        );
        let clue = &Link::parse("https://sbi.bank.in")
            .expect("an address")
            .clues(None)[0];
        assert!(clue.text.contains("can still be fake"));
    }

    #[test]
    fn a_bank_outside_the_directory_gets_no_clue_from_its_zone() {
        assert_eq!(kinds("https://smallbank.bank.in/", None), []);
    }
}
