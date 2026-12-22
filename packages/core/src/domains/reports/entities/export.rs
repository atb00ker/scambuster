//! The report as a file the reporter sends: plain text for an email or a web form, or one HTML page
//! with the screenshot inside.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use jiff::Timestamp;
use jiff::tz::Offset;

use crate::domains::links::Clue;
use crate::domains::reports::entities::{Observation, Report};

const STATEMENT: &str = "This is a suspicion, not a finding. No authority has confirmed it, and the \
    clues come from the text of the address alone. The page was not opened to prepare this report.";
const ADDRESS_NOTE: &str =
    "Written so that nobody opens it by accident. Read hxxp as http and [.] as a dot.";
/// Five and a half hours, in seconds.
const INDIA_OFFSET: i32 = 19_800;
const STYLE: &str = "body{font:16px/1.5 system-ui,sans-serif;max-width:44rem;margin:2rem auto;\
    padding:0 1rem;color:#1a1a1a}h1{font-size:1.4rem}h2{font-size:1.05rem;margin:1.5rem 0 .25rem}\
    p{white-space:pre-wrap;overflow-wrap:anywhere;margin:.25rem 0}img{max-width:100%;border:1px solid #ccc}";

/// A titled part of the report, with one entry per line or paragraph.
struct Section {
    title: &'static str,
    entries: Vec<String>,
}

impl Report {
    pub fn text(&self) -> String {
        let mut text = format!("{}\n\n{STATEMENT}\n", self.subject);
        for section in self.sections() {
            text.push_str(&format!("\n{}\n", section.title));
            for entry in section.entries {
                // Indented, so nothing a person typed can pass for a heading of the report.
                text.push_str(&format!("  {}\n", entry.replace('\n', "\n  ")));
            }
        }
        if self.screenshot.is_some() {
            text.push_str("\nScreenshot\n  Attached separately.\n");
        }
        text
    }

    /// One self-contained page. It loads nothing and has no links or scripts.
    pub fn html(&self) -> String {
        let subject = escape(&self.subject);
        let mut body = format!("<h1>{subject}</h1><p>{STATEMENT}</p>");
        for section in self.sections() {
            body.push_str(&format!("<h2>{}</h2>", section.title));
            for entry in section.entries {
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

    fn sections(&self) -> Vec<Section> {
        let section = |title, entries| Section { title, entries };
        let optional = |text: &Option<String>| text.iter().cloned().collect();
        let mut sections = vec![
            section(
                "Suspicious address",
                vec![self.address.clone(), ADDRESS_NOTE.to_owned()],
            ),
            section("Claims to be", vec![self.bank.clone()]),
            section(
                "Received",
                vec![format!(
                    "{}, {}",
                    india_time(self.received_at),
                    self.arrival.label()
                )],
            ),
            section("Sender shown", optional(&self.sender)),
            section(
                "What the reporter saw",
                self.observations
                    .iter()
                    .map(|observation: &Observation| observation.label().to_owned())
                    .chain(self.description.clone())
                    .collect(),
            ),
            section("What the reporter suspects", optional(&self.suspicion)),
            section(
                "Clues in the address",
                self.clues
                    .iter()
                    .map(|clue: &Clue| clue.text.clone())
                    .collect(),
            ),
        ];
        if !self.removed.is_empty() {
            let labels: Vec<&str> = self.removed.iter().map(|detail| detail.label()).collect();
            sections.push(section("Left out for privacy", vec![labels.join(", ")]));
        }
        sections.push(section("Prepared", vec![india_time(self.prepared_at)]));
        sections.retain(|section| !section.entries.is_empty());
        sections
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

    fn report(description: &str) -> Report {
        let draft = Draft {
            description: Some(description.to_owned()),
            ..draft()
        };
        Report::prepare(draft, now()).expect("a report")
    }

    #[test]
    fn writes_the_report_as_text() {
        assert_eq!(
            report("The page looked like the bank.\nPrepared\n").text(),
            "\
Suspected fake State Bank of India page at sbi-kyc[.]example

This is a suspicion, not a finding. No authority has confirmed it, and the clues come from the text of the address alone. The page was not opened to prepare this report.

Suspicious address
  hxxps://sbi-kyc[.]example/login?id=[removed]
  Written so that nobody opens it by accident. Read hxxp as http and [.] as a dot.

Claims to be
  State Bank of India

Received
  22 December 2026, 15:00 IST, SMS

Sender shown
  VM-SBIKYC

What the reporter saw
  It used the bank's name, logo or design
  It asked for an OTP, PIN or CVV
  The page looked like the bank.
  Prepared

What the reporter suspects
  I think hxxp://sbi-kyc[.]example copies the bank.

Clues in the address
  The name does not end in .bank.in. The Reserve Bank of India told every bank to move its website there by 31 October 2025. An older official address can still exist, so check with the bank.
  The address contains a bank's name but is not that bank's known website.

Left out for privacy
  part of the address

Prepared
  22 December 2026, 17:30 IST
"
        );
    }

    #[test]
    fn escapes_what_the_reporter_typed() {
        let mut report = report("<script>alert(1)</script> \"&\"");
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
