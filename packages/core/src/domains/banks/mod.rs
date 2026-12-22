//! Banks with a verified official website.
//!
//! Every contact was read on the bank's own page in `source` on [`CHECKED_ON`]. A bank that is
//! missing here can still be reported by name; the report then has no contact for it.

/// The day the contacts in this file and in `guidance` were last compared with their sources.
pub const CHECKED_ON: &str = "2026-12-22";

/// The zone the Reserve Bank of India told every bank to move its website to by 31 October 2025
/// (circular RBI/2025-26/28). Only banks can register a name in it.
pub const BANK_ZONE: &str = "bank.in";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bank {
    pub id: &'static str,
    pub name: &'static str,
    /// The registered domain of the official website. Its subdomains are official too.
    pub domain: &'static str,
    /// Names that a lookalike address borrows, in lowercase.
    pub nicknames: &'static [&'static str],
    pub phishing_email: &'static str,
    /// A number for fraud on an account, when the source names one.
    pub fraud_phone: Option<&'static str>,
    pub source: &'static str,
}

pub const BANKS: &[Bank] = &[
    Bank {
        id: "sbi",
        name: "State Bank of India",
        domain: "sbi.bank.in",
        nicknames: &["sbi", "yono"],
        phishing_email: "report.phishing@sbi.co.in",
        fraud_phone: None,
        source: "https://sbi.bank.in/web/personal-banking/cyber-security",
    },
    Bank {
        id: "hdfc",
        name: "HDFC Bank",
        domain: "hdfc.bank.in",
        nicknames: &["hdfc"],
        phishing_email: "report.phishingsite@hdfc.bank.in",
        fraud_phone: None,
        source: "https://www.hdfc.bank.in/security",
    },
    Bank {
        id: "icici",
        name: "ICICI Bank",
        domain: "icici.bank.in",
        nicknames: &["icici"],
        phishing_email: "antiphishing@icicibank.com",
        fraud_phone: Some("1800 2662"),
        source: "https://www.icici.bank.in/personal-banking/help/online-safe-banking/report-unauthorized-transaction",
    },
];

impl Bank {
    /// The bank a person means by `text`: its id, its full name or a nickname, in any case.
    pub fn named(text: &str) -> Option<&'static Self> {
        let text = text.trim().to_lowercase();
        BANKS.iter().find(|bank| {
            bank.id == text
                || bank.name.to_lowercase() == text
                || bank.nicknames.contains(&text.as_str())
        })
    }

    pub fn owns(&self, host: &str) -> bool {
        within(host, self.domain)
    }
}

/// `true` when `host` is `domain` or one of its subdomains.
pub fn within(host: &str, domain: &str) -> bool {
    host.strip_suffix(domain)
        .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_bank_by_id_name_or_nickname() {
        for text in ["sbi", " SBI ", "State Bank of India", "yono"] {
            assert_eq!(Bank::named(text).map(|bank| bank.id), Some("sbi"), "{text}");
        }
        assert_eq!(Bank::named("Example Bank"), None);
    }

    #[test]
    fn every_bank_is_in_the_bank_zone_and_shows_its_source() {
        for bank in BANKS {
            assert!(within(bank.domain, BANK_ZONE), "{}", bank.id);
            let host = bank
                .source
                .strip_prefix("https://")
                .and_then(|rest| rest.split('/').next());
            assert!(host.is_some_and(|host| bank.owns(host)), "{}", bank.id);
        }
    }

    #[test]
    fn a_lookalike_is_not_within_the_domain() {
        assert!(within("retail.sbi.bank.in", "sbi.bank.in"));
        assert!(!within("fakesbi.bank.in", "sbi.bank.in"));
        assert!(!within("sbi.bank.in.example", "sbi.bank.in"));
    }
}
