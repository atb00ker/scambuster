//! The report as one HTML page, which is what gets stored. It opens in any browser without a server.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use jiff::Timestamp;
use jiff::tz::Offset;

use crate::domains::reports::entities::Report;

const STATEMENT: &str = "This is a suspicion, not a finding. No authority has confirmed it, and the \
    clues come from the text of the address alone. Scambuster did not open the page.";
const ADDRESS_NOTE: &str =
    "Written so that nobody opens it by accident. Read hxxp as http and [.] as a dot.";
/// Five and a half hours, in seconds.
const INDIA_OFFSET: i32 = 19_800;
const STYLE: &str = "body{font:16px/1.5 system-ui,sans-serif;max-width:44rem;margin:2rem auto;\
    padding:0 1rem;color:#1a1a1a}h1{font-size:1.4rem}h2{font-size:1.05rem;margin:1.5rem 0 .25rem}\
    p{white-space:pre-wrap;overflow-wrap:anywhere;margin:.25rem 0}img{max-width:100%;border:1px solid #ccc}";

impl Report {
    /// One self-contained page. It loads nothing and has no links or scripts.
    pub fn html(&self) -> String {
        let subject = escape(&self.subject);
        let mut body = format!("<h1>{subject}</h1><p>{STATEMENT}</p>");
        for (title, entries) in self.sections() {
            if entries.is_empty() {
                continue;
            }
            body.push_str(&format!("<h2>{title}</h2>"));
            for entry in entries {
                body.push_str(&format!("<p>{}</p>", escape(&entry)));
            }
        }
        if let Some(screenshot) = &self.screenshot {
            body.push_str(&format!(
                "<h2>Screenshot</h2><img alt=\"Screenshot from the reporter\" width=\"{}\" height=\"{}\" src=\"data:image/jpeg;base64,{}\">",
                screenshot.width,
                screenshot.height,
                STANDARD.encode(&screenshot.jpeg)
            ));
        }
        format!(
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
             <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'\">\
             <meta name=\"viewport\" content=\"width=device-width\"><title>{subject}</title>\
             <style>{STYLE}</style></head><body>{body}</body></html>"
        )
    }

    fn sections(&self) -> [(&'static str, Vec<String>); 7] {
        let removed: Vec<&str> = self.removed.iter().map(|detail| detail.label()).collect();
        [
            (
                "Suspicious address",
                vec![self.address.clone(), ADDRESS_NOTE.to_owned()],
            ),
            ("Claims to be", vec![self.bank.clone()]),
            (
                "Received",
                vec![format!(
                    "{}, {}",
                    india_time(self.received_at),
                    self.arrival.label()
                )],
            ),
            (
                "What the reporter wrote",
                self.note.iter().cloned().collect(),
            ),
            (
                "Clues in the address",
                self.clues.iter().map(|clue| clue.text.clone()).collect(),
            ),
            (
                "Left out for privacy",
                (!removed.is_empty())
                    .then(|| removed.join(", "))
                    .into_iter()
                    .collect(),
            ),
            ("Submitted", vec![india_time(self.submitted_at)]),
        ]
    }
}

/// The time on a clock in India, which has had one offset and no daylight saving since 1945.
fn india_time(time: Timestamp) -> String {
    let offset = Offset::from_seconds(INDIA_OFFSET).expect("the offset is a valid constant");
    offset
        .to_datetime(time)
        .strftime("%-d %B %Y, %H:%M IST")
        .to_string()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use crate::domains::reports::entities::report::tests::{draft, now};
    use crate::domains::reports::entities::{Draft, Report, Screenshot};

    fn report(note: Option<&str>) -> Report {
        let draft = Draft {
            note: note.map(str::to_owned),
            ..draft()
        };
        Report::prepare(draft, now()).expect("a report")
    }

    #[test]
    fn holds_what_the_owner_needs() {
        let page = report(Some("It asked for my OTP.")).html();
        for expected in [
            "<h1>Suspected fake State Bank of India page at sbi-kyc[.]example</h1>",
            "<p>hxxps://sbi-kyc[.]example/login?id=[removed]</p>",
            "<p>22 December 2026, 15:00 IST, SMS</p>",
            "<h2>What the reporter wrote</h2><p>It asked for my OTP.</p>",
            "<p>The address contains a bank's name but is not that bank's known website.</p>",
            "<h2>Left out for privacy</h2><p>part of the address</p>",
            "<h2>Submitted</h2><p>22 December 2026, 17:30 IST</p>",
        ] {
            assert!(page.contains(expected), "{expected}");
        }
        assert!(!report(None).html().contains("What the reporter wrote"));
    }

    #[test]
    fn escapes_what_the_reporter_typed() {
        let mut report = report(Some("<script>alert(1)</script> \"&\""));
        report.screenshot = Some(Screenshot {
            jpeg: vec![1, 2, 3],
            width: 4,
            height: 5,
        });
        let page = report.html();
        assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt; &quot;&amp;&quot;"));
        assert!(page.contains("src=\"data:image/jpeg;base64,AQID\""));
        for forbidden in ["<script", "href=", "http://", "https://"] {
            assert!(!page.contains(forbidden), "{forbidden}");
        }
    }
}
