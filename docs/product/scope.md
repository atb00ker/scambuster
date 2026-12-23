# Defensive Scope

Scambuster lets one person report a suspected fake bank page without opening it, and shows them what to do next and who else to tell. The [requirements](./requirements.md) ask for this; this page draws the boundary.

## In Scope

| Part | What Scambuster does |
| --- | --- |
| Form | Takes the address, the bank, how and when it arrived, and optionally a note and a screenshot |
| Privacy | Removes card numbers, codes, passwords and similar details before storing, and rebuilds the screenshot without its metadata |
| Report | Stores the report for the owner alone and deletes it after 90 days ([ADR-005](../adr/005-reports-kept-for-the-owner.md)) |
| What to do next | Lists the official places to report, the bank first, and steps to keep money safe |

The website has two pages, the form and what to do next. Get Help opens the second one without a report. There are no apps.

## Out of Scope

- Opening, scanning, looking up or taking a screenshot of a suspected site, also through a third party.
- Filling in a form on a suspected site, or sending it false data.
- Repeated submissions, denial of service, or anything else that disrupts a site.
- Sending a report to a bank or an authority. The person does that, and the site says that nobody else has the report yet.
- Publishing or sharing submissions, and any public list of reported sites.
- Collecting credentials, OTPs, card numbers or identity numbers.
- Investigating the people behind a site.

## Words

| Word | Meaning here |
| --- | --- |
| Submitted | Scambuster has stored the report. No bank or authority has it |
| Suspected | What the reporter thinks. A report is always about a suspected page |
| Confirmed | Only the bank, the police or CERT-In can say this. Scambuster never does |

A clue in an address, such as a bank's name on a domain outside `bank.in`, is an observation for the owner. The absence of clues never means that a page is safe.

## Adding a Contact

A wrong contact sends a victim to the wrong place. Add one only after reading it on the organization's own website, with a link to that page. Update `CHECKED_ON` after reading every contact again.

Checked on 23 December 2026:

| Contact | Read on | Not verified |
| --- | --- | --- |
| Bank contacts | The bank's own page, as a stored copy | HDFC Bank shows an older `hdfcbank.com` address in some other languages |
| 1930 and Chakshu | [sancharsaathi.gov.in](https://sancharsaathi.gov.in/sfc/) | |
| Cyber Crime Portal | [Home Ministry press release](https://www.pib.gov.in/PressReleasePage.aspx?PRID=2036395), which describes its option to report a suspicious website | The portal itself did not open for the check |
| CERT-In | [CERT-In booklet](https://www.csk.gov.in/documents/CERT-In-NCSAM-Book_2025-10-01.pdf) | |
| Google Safe Browsing | [Google's developer documentation](https://developers.google.com/safe-browsing/v4/reporting), which gives the link | The form itself did not open for the check |

## Test Data

Tests and docs use names and addresses reserved for documentation (`.example`, `203.0.113.0/24`), so none can lead to a real page or belong to a real bank.
