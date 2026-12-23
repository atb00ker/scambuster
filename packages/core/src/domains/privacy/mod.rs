//! Removes private details from text a person typed, so that they never reach a report.
//!
//! The rules prefer to remove too much: a word that is missing from a report does little harm, while a
//! card number that slips through is stored.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::{Captures, Regex};

/// What was removed. The order is the order in reports.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PrivateDetail {
    Password,
    Code,
    CardNumber,
    AadhaarNumber,
    Pan,
    AccountNumber,
    PhoneNumber,
    EmailAddress,
    UpiId,
    AddressDetail,
}

impl PrivateDetail {
    pub fn label(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::Code => "code or PIN",
            Self::CardNumber => "card number",
            Self::AadhaarNumber => "Aadhaar number",
            Self::Pan => "PAN",
            Self::AccountNumber => "account number",
            Self::PhoneNumber => "phone number",
            Self::EmailAddress => "email address",
            Self::UpiId => "UPI ID",
            Self::AddressDetail => "part of the address",
        }
    }

    fn marker(self) -> String {
        format!("[{} removed]", self.label())
    }
}

pub type Removed = BTreeSet<PrivateDetail>;

fn pattern(source: &str) -> Regex {
    Regex::new(source).expect("the pattern is a tested constant")
}

static PASSWORD: LazyLock<Regex> = LazyLock::new(|| {
    pattern(r"(?i)\b(password|passcode|passwd|pwd)((?:\s*(?:\b(?:is|was)\b|[:=-]))+\s*)([^\s,;]+)")
});
/// A sentence that talks about a one-time code, a PIN or a CVV. The dot of "OTP no. 123456" does not end it.
static CODE_SENTENCE: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"(?i)[^.!?\n]*\b(?:otp|m?pin|cvv|cvc|code)\b(?:\bno\.|[^.!?\n])*"));
/// A short number. An amount or a date, which is left alone, is in the first group.
static SHORT_NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"(?i)((?:₹|\brs\.?|\binr)\s*[\d,]+|\b\d{1,4}[-/]\d{1,2}[-/]\d{1,4}\b)|\b(?:\d{2,4}[ -]\d{2,4}|\d{3,8})\b",
    )
});
static PAN: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?i)\b[a-z]{5}\d{4}[a-z]\b"));
static EMAIL: LazyLock<Regex> = LazyLock::new(|| pattern(r"[\w.+%-]+@[\w-]+(?:\.[\w-]+)+"));
static UPI: LazyLock<Regex> = LazyLock::new(|| pattern(r"[\w.-]{2,}@[A-Za-z]\w+"));
/// A long number, alone or in groups of three or more digits, so that dates are left alone.
static LONG_NUMBER: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"(?:\+\d{1,3}[ -]?)?\d{3,}(?:[ -]\d{3,})*"));

/// `text` without private details.
pub fn redact(text: &str, removed: &mut Removed) -> String {
    let text = redact_password(text, removed);
    let text = replace(&EMAIL, &text, PrivateDetail::EmailAddress, removed);
    let text = replace(&UPI, &text, PrivateDetail::UpiId, removed);
    let text = redact_numbers(&text, removed);
    let text = replace(&PAN, &text, PrivateDetail::Pan, removed);
    redact_codes(&text, removed)
}

fn redact_password(text: &str, removed: &mut Removed) -> String {
    PASSWORD
        .replace_all(text, |found: &Captures<'_>| {
            removed.insert(PrivateDetail::Password);
            format!(
                "{}{}{}",
                &found[1],
                &found[2],
                PrivateDetail::Password.marker()
            )
        })
        .into_owned()
}

fn redact_codes(text: &str, removed: &mut Removed) -> String {
    CODE_SENTENCE
        .replace_all(text, |sentence: &Captures<'_>| {
            SHORT_NUMBER
                .replace_all(&sentence[0], |number: &Captures<'_>| {
                    if number.get(1).is_some() {
                        return number[0].to_owned();
                    }
                    removed.insert(PrivateDetail::Code);
                    PrivateDetail::Code.marker()
                })
                .into_owned()
        })
        .into_owned()
}

fn replace(pattern: &Regex, text: &str, detail: PrivateDetail, removed: &mut Removed) -> String {
    pattern
        .replace_all(text, |_: &Captures<'_>| {
            removed.insert(detail);
            detail.marker()
        })
        .into_owned()
}

fn redact_numbers(text: &str, removed: &mut Removed) -> String {
    LONG_NUMBER
        .replace_all(text, |found: &Captures<'_>| match classify(&found[0]) {
            Some(detail) => {
                removed.insert(detail);
                detail.marker()
            }
            None => found[0].to_owned(),
        })
        .into_owned()
}

/// What a number most likely is. Anything of nine digits or more could be an account number.
fn classify(number: &str) -> Option<PrivateDetail> {
    let digits: Vec<u32> = number.chars().filter_map(digit).collect();
    let first = digits.first().copied().unwrap_or_default();
    match digits.len() {
        0..=8 => None,
        _ if number.starts_with('+') => Some(PrivateDetail::PhoneNumber),
        10 if first >= 6 => Some(PrivateDetail::PhoneNumber),
        12 if first >= 2 => Some(PrivateDetail::AadhaarNumber),
        13..=19 if passes_luhn(&digits) => Some(PrivateDetail::CardNumber),
        _ => Some(PrivateDetail::AccountNumber),
    }
}

/// The value of a digit, also in the Indic scripts. In another script the value can be wrong, and the
/// number then counts as an account number instead of a card number.
fn digit(symbol: char) -> Option<u32> {
    if !symbol.is_numeric() {
        return None;
    }
    // The decimal digits of every Indic script start at a code point ending in 6.
    symbol
        .to_digit(10)
        .or_else(|| Some((u32::from(symbol) + 10) % 16))
}

fn passes_luhn(digits: &[u32]) -> bool {
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(index, digit)| match index % 2 {
            0 => *digit,
            _ if digit * 2 > 9 => digit * 2 - 9,
            _ => digit * 2,
        })
        .sum();
    sum.is_multiple_of(10)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn redacted(text: &str) -> (String, Vec<PrivateDetail>) {
        let mut removed = Removed::new();
        let text = redact(text, &mut removed);
        (text, removed.into_iter().collect())
    }

    #[test]
    fn removes_each_kind_of_detail() {
        for (text, expected, detail) in [
            (
                "I typed 4111 1111 1111 1111 there",
                "I typed [card number removed] there",
                PrivateDetail::CardNumber,
            ),
            (
                "card 4111-1111-1111-1111.",
                "card [card number removed].",
                PrivateDetail::CardNumber,
            ),
            (
                "Aadhaar 2345 6789 0123",
                "Aadhaar [Aadhaar number removed]",
                PrivateDetail::AadhaarNumber,
            ),
            (
                "my pan ABCDE1234F",
                "my pan [PAN removed]",
                PrivateDetail::Pan,
            ),
            (
                "account 12345678901",
                "account [account number removed]",
                PrivateDetail::AccountNumber,
            ),
            (
                "call 98765 43210",
                "call [phone number removed]",
                PrivateDetail::PhoneNumber,
            ),
            (
                "call +91 98765 43210",
                "call [phone number removed]",
                PrivateDetail::PhoneNumber,
            ),
            (
                "asha@mail.example wrote",
                "[email address removed] wrote",
                PrivateDetail::EmailAddress,
            ),
            (
                "paid asha@okbank",
                "paid [UPI ID removed]",
                PrivateDetail::UpiId,
            ),
            (
                "the OTP was 482913",
                "the OTP was [code or PIN removed]",
                PrivateDetail::Code,
            ),
            (
                "482 913 is your otp",
                "[code or PIN removed] is your otp",
                PrivateDetail::Code,
            ),
            (
                "OTP asked for 4111 1111 1111 1111",
                "OTP asked for [card number removed]",
                PrivateDetail::CardNumber,
            ),
            (
                "password: hunter2",
                "password: [password removed]",
                PrivateDetail::Password,
            ),
            (
                "password is: hunter2",
                "password is: [password removed]",
                PrivateDetail::Password,
            ),
            (
                "pwd:- hunter2",
                "pwd:- [password removed]",
                PrivateDetail::Password,
            ),
            (
                "gave the CVV no. 123",
                "gave the CVV no. [code or PIN removed]",
                PrivateDetail::Code,
            ),
            (
                "the password is hunter2",
                "the password is [password removed]",
                PrivateDetail::Password,
            ),
        ] {
            assert_eq!(
                redacted(text),
                (expected.to_owned(), vec![detail]),
                "{text}"
            );
        }
    }

    #[test]
    fn reads_indic_digits() {
        assert_eq!(redacted("कॉल ९८७६५ ४३२१०").1, [PrivateDetail::PhoneNumber]);
        assert_eq!(
            redacted("४१११ ११११ ११११ ११११").1,
            [PrivateDetail::CardNumber]
        );
    }

    #[test]
    fn keeps_ordinary_text() {
        for text in [
            "It came on 22-12-2026 at 17:55 and asked for my password and OTP.",
            "They wanted Rs 5000 before the OTP.",
            "It said ₹ 49999 was debited in 2026.",
            "Open 24 hours, branch 1234",
        ] {
            assert_eq!(redacted(text), (text.to_owned(), vec![]));
        }
    }
}
