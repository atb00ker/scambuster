//! A suspicious address, read as text only. Nothing in this project opens it.

mod clues;

use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::{Captures, Regex};
use url::{Host, Url};

pub use crate::domains::links::clues::{Clue, ClueKind};
use crate::domains::privacy::{PrivateDetail, Removed, redact};
use crate::shared::errors::{DomainError, DomainResult};

/// The longest address accepted, in bytes.
pub const LINK_MAX: usize = 2048;
const REMOVED: &str = "[removed]";

/// An address a person was sent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Link {
    url: Url,
    host: String,
}

impl Link {
    /// Reads a web address. Also accepts one without `https://` and one that is already written in the
    /// safe form (`hxxps://bank[.]example`).
    pub fn parse(text: &str) -> DomainResult<Self> {
        let invalid = || {
            DomainError::validation(
                "Copy the web address from the message, for example https://bank.example/login.",
            )
            .with_field("link")
        };
        let text = text.trim();
        if text.is_empty() || text.len() > LINK_MAX || text.contains(char::is_whitespace) {
            return Err(invalid());
        }
        let text = text.replace("[.]", ".").replace("[:]", ":");
        let (scheme, rest) = text.split_once("://").unwrap_or(("https", &text));
        let scheme = match scheme.to_ascii_lowercase().as_str() {
            "http" | "hxxp" => "http",
            "https" | "hxxps" => "https",
            _ => return Err(invalid()),
        };
        let url = Url::parse(&format!("{scheme}://{rest}")).map_err(|_| invalid())?;
        let host = match url.host() {
            Some(Host::Domain(name)) if name.trim_end_matches('.').contains('.') => {
                name.trim_end_matches('.').to_owned()
            }
            Some(Host::Ipv4(address)) => address.to_string(),
            Some(Host::Ipv6(address)) => format!("[{address}]"),
            _ => return Err(invalid()),
        };
        Ok(Self { url, host })
    }

    /// The host in lowercase ASCII, as a browser would look it up.
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The host in a form that no program turns into a link.
    pub fn safe_host(&self) -> String {
        self.host.replace('.', "[.]")
    }

    /// The whole address in a form that no program turns into a link, without private details.
    ///
    /// Links in scam messages often carry the name, number or email address of the person who got
    /// them, so the values after `?` and `#` stay only when `keep_details` asks for them.
    pub fn safe_address(&self, keep_details: bool, removed: &mut Removed) -> String {
        let scheme = if self.url.scheme() == "https" {
            "hxxps"
        } else {
            "hxxp"
        };
        let mut address = format!("{scheme}://");
        if !self.url.username().is_empty() || self.url.password().is_some() {
            address.push_str(REMOVED);
            address.push('@');
            removed.insert(PrivateDetail::AddressDetail);
        }
        address.push_str(&self.safe_host());
        if let Some(port) = self.url.port() {
            address.push_str(&format!(":{port}"));
        }
        let path: Vec<String> = self
            .url
            .path()
            .split('/')
            .map(|segment| safe_part(segment, true, removed))
            .collect();
        address.push_str(&path.join("/"));
        if let Some(query) = self.url.query() {
            let pairs: Vec<String> = query
                .split('&')
                .map(|pair| match pair.split_once('=') {
                    Some((name, value)) => format!(
                        "{}={}",
                        safe_part(name, true, removed),
                        safe_part(value, keep_details, removed)
                    ),
                    None => safe_part(pair, keep_details, removed),
                })
                .collect();
            address.push('?');
            address.push_str(&pairs.join("&"));
        }
        if let Some(fragment) = self.url.fragment() {
            address.push('#');
            address.push_str(&safe_part(fragment, keep_details, removed));
        }
        address
    }
}

/// One part of an address, or a marker when it is not kept or holds a private detail.
fn safe_part(part: &str, keep: bool, removed: &mut Removed) -> String {
    if part.is_empty() {
        return String::new();
    }
    let decoded = percent_decode_str(part).decode_utf8_lossy();
    let mut found = Removed::new();
    redact(&decoded, &mut found);
    if keep && found.is_empty() {
        return part.to_owned();
    }
    removed.append(&mut found);
    removed.insert(PrivateDetail::AddressDetail);
    REMOVED.to_owned()
}

/// `text` with every web address in it written in the safe form, also one without `https://`, which
/// mail programs turn into a link as well. A name with mixed case is left alone, because it is more
/// often two sentences without a space between them.
pub fn disarm(text: &str) -> String {
    static ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i:\bh(?:tt|xx)p(s?)://([^\s/?#]+))|\b(?:[a-z0-9-]+\.)+[a-z]{2,}\b|\b(?:[A-Z0-9-]+\.)+[A-Z]{2,}\b",
        )
        .expect("the pattern is a tested constant")
    });
    ADDRESS
        .replace_all(text, |found: &Captures<'_>| {
            let safe = |name: &str| name.replace("[.]", ".").replace('.', "[.]");
            match (found.get(1), found.get(2)) {
                (Some(secure), Some(host)) => format!(
                    "hxxp{}://{}",
                    secure.as_str().to_lowercase(),
                    safe(host.as_str())
                ),
                _ => safe(&found[0]),
            }
        })
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn safe(text: &str, keep_details: bool) -> (String, Removed) {
        let mut removed = Removed::new();
        let link = Link::parse(text).expect("an address");
        (link.safe_address(keep_details, &mut removed), removed)
    }

    #[test]
    fn writes_an_address_nobody_opens_by_accident() {
        for (text, expected) in [
            (
                "https://sbi.login.example/kyc",
                "hxxps://sbi[.]login[.]example/kyc",
            ),
            ("  sbi.login.example  ", "hxxps://sbi[.]login[.]example/"),
            (
                "hxxps://sbi[.]login[.]example/kyc",
                "hxxps://sbi[.]login[.]example/kyc",
            ),
            ("HTTP://192.0.2.7:8080/a", "hxxp://192[.]0[.]2[.]7:8080/a"),
        ] {
            assert_eq!(
                safe(text, false),
                (expected.to_owned(), Removed::new()),
                "{text}"
            );
        }
    }

    #[test]
    fn leaves_out_what_can_identify_the_reporter() {
        let text = "https://user:pw@bank.example/u/asha%40mail.example?id=77&n=9876543210#asha";
        let (address, removed) = safe(text, false);
        assert_eq!(
            address,
            "hxxps://[removed]@bank[.]example/u/[removed]?id=[removed]&n=[removed]#[removed]"
        );
        assert!(removed.contains(&PrivateDetail::AddressDetail));
        assert!(removed.contains(&PrivateDetail::EmailAddress));
        assert_eq!(
            safe(text, true).0,
            "hxxps://[removed]@bank[.]example/u/[removed]?id=77&n=[removed]#asha"
        );
    }

    #[test]
    fn refuses_what_is_not_a_web_address() {
        for text in [
            "",
            "sbi",
            "http://localhost/",
            "javascript:alert(1)",
            "ftp://bank.example",
            "https://bank.example/a b",
            &format!("https://bank.example/{}", "a".repeat(LINK_MAX)),
        ] {
            let error = Link::parse(text).expect_err(text);
            assert_eq!(error.code(), "VALIDATION_ERROR");
            assert!(!error.to_string().contains("alert"));
        }
    }

    #[test]
    fn disarms_addresses_inside_text() {
        assert_eq!(
            disarm("Open https://a.example/x?y=1.2 or www.b.example now"),
            "Open hxxps://a[.]example/x?y=1.2 or www[.]b[.]example now"
        );
        assert_eq!(disarm("hxxp://a[.]example"), "hxxp://a[.]example");
        assert_eq!(
            disarm("I got sbi-kyc.example/a and SBI.EXAMPLE."),
            "I got sbi-kyc[.]example/a and SBI[.]EXAMPLE."
        );
        let sentences = "It asked for an OTP.Then it closed at 17.55, e.g. at once.";
        assert_eq!(disarm(sentences), sentences);
    }
}
