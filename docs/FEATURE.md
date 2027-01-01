# Scambuster Features

An English-language site for people in India who received a suspected bank impersonation message. A visitor can submit information privately to this installation or go straight to help. The operator alone can inspect stored submissions. There is no account, public feed, lookup of other reports, verdict, automated investigation or forwarding to another organization.

Supported describes behavior present in the reviewed revision. Required identifies approved work that remains. Open questions are outside those commitments.

## Feature Index

| ID | Area | Outcome | Status |
| --- | --- | --- | --- |
| [F-001](#f-001-collect-a-report) | Report intake | Collect a report | Supported |
| [F-002](#f-002-bound-and-validate-text) | Report intake | Bound and validate text | Supported |
| [F-003](#f-003-conceal-screenshot-regions) | Report intake | Conceal screenshot regions | Supported |
| [F-004](#f-004-normalize-submitted-images) | Report intake | Normalize submitted images | Supported |
| [F-005](#f-005-submit-once-and-see-next-steps) | Report intake | Submit once and see next steps | Supported |
| [F-006](#f-006-minimize-identifying-data) | Privacy and interpretation | Minimize identifying data | Supported |
| [F-007](#f-007-render-inert-evidence) | Privacy and interpretation | Render inert evidence | Supported |
| [F-008](#f-008-describe-clues-without-a-verdict) | Privacy and interpretation | Describe clues without a verdict | Supported |
| [F-009](#f-009-prioritize-immediate-action) | Help and reporting | Prioritize immediate action | Supported |
| [F-010](#f-010-resolve-bank-contacts) | Help and reporting | Resolve bank contacts | Supported |
| [F-011](#f-011-offer-independent-escalation) | Help and reporting | Offer independent escalation | Supported |
| [F-012](#f-012-retain-owner-only-reports) | Operator controls | Retain owner-only reports | Supported |
| [F-013](#f-013-expire-and-bound-storage) | Operator controls | Expire and bound storage | Supported |
| [F-014](#f-014-expose-limited-service-information) | Operator controls | Expose limited service information | Supported |

## Report intake

### F-001 Collect a report

**Supported.** Use one form for the suspected web address, named bank, arrival method and local date and time. Offer SMS, WhatsApp, email, phone call, social media, search or advertising and other. Allow a free-form bank outside the directory. Warn against sending passwords, OTPs or card details. The note and screenshot are optional.

**Acceptance.** Complete the form with an unlisted bank and no attachment. Missing required data identifies the affected field without claiming receipt.

### F-002 Bound and validate text

**Supported.** Limit address to 2048 bytes, bank to 120 characters and note to 4000 characters. Send link, bank, arrival and receivedAt (RFC3339 with offset), optional note and screenshot. Accept web addresses and their disarmed hxxp and hxxps spellings. Reject unsupported schemes, local-only hostnames and embedded spaces. Remove directional control characters before presenting user text.

**Acceptance.** A disarmed HTTPS address with bracketed dots can be submitted. A non-web scheme fails validation without a visit to the address.

### F-003 Conceal screenshot regions

**Supported.** Let the visitor select a picture, mark areas to cover before submission and discard an unwanted attachment. The server must receive and process the supplied image. Advise against sending an unneeded picture. Apply permanent cover to the saved pixels.

**Acceptance.** Cover an account area and submit. The owner's copy cannot reveal those pixels by removing a visual overlay.

### F-004 Normalize submitted images

**Supported.** Accept PNG, JPEG or WebP as base64 data with hiddenAreas described by left, top, width and height in displayed image coordinates. Bound the screenshot to 5 MB, at most 50 hidden areas and 16 million decoded pixels. Apply orientation, flatten transparency safely, discard metadata, shrink the long side to at most 2400 pixels and re-encode as JPEG. Reject undecodable or excessive images. Limit decoder memory to 128 MiB and concurrent image work to two.

**Acceptance.** A rotated image remains upright with hidden areas in the intended location. An unreadable file cannot become a raw attachment.

### F-005 Submit once and see next steps

**Supported.** Disable repeat submission while sending. Bound a JSON submission including encoded image to 7 MiB plus 64 KiB and simultaneous reports to twenty. Show field or submission errors without private internals. Confirm only local receipt, show removal information and point to help.

**Acceptance.** After a rejected image, remove it and resubmit. Success never implies the bank or police received the report.

## Privacy and interpretation

### F-006 Minimize identifying data

**Supported.** Remove recognized passwords, codes, card, Aadhaar, PAN and account numbers, phones, email addresses, UPI IDs and private address details from stored text. Recognize Indic digits. Record categories removed without retaining matched values. Preserve ordinary context. Automated cleanup cannot promise full anonymity.

**Acceptance.** A note with an ordinary sentence and a recognized phone number retains the narrative and reports removal without reproducing the number.

### F-007 Render inert evidence

**Supported.** Remove query values and identifying address details. Disarm scheme and dots in the reported link and links embedded in text. Escape user text in the saved page. Do not resolve, visit, submit to or contact a suspected site.

**Acceptance.** An owner opening a report sees readable inert text, neither an active link nor a request to its origin.

### F-008 Describe clues without a verdict

**Supported.** Compare the parsed hostname with a recognized bank's domain on label boundaries. Distinguish official matches, another bank and outside bank.in. Describe borrowed names, obscured hosts, numeric hosts, lookalike characters, shorteners, application downloads and unencrypted transport when detected. Do not infer an unknown bank's zone.

**Acceptance.** A name merely containing the bank name gets no official-match credit. Even a matching domain is never declared safe.

## Help and reporting

### F-009 Prioritize immediate action

**Supported.** Keep help accessible independently of submission. Lead with India's 1930 financial fraud helpline for money lost. Give distinct advice for shared credentials or OTPs, installing an app and merely opening a link. Include contacting the bank and checking transactions, isolating an affected phone and using a trusted device, or removing downloads and monitoring the account as applicable.

**Acceptance.** A person who installed an app can find urgent isolation advice without supplying data. Someone who only opened a page receives separate guidance.

### F-010 Resolve bank contacts

**Supported.** Match bank identifier, name or known alias. Put a verified bank contact first for State Bank of India, HDFC Bank and ICICI Bank. Show the source for the contact. For others direct the visitor to the number on their own card or passbook. Do not derive a contact from the submitted page.

**Acceptance.** An unknown bank receives the general reporting channels and a trusted lookup instruction without an invented email address.

### F-011 Offer independent escalation

**Supported.** Explain the purpose of the National Cyber Crime Reporting Portal, Sanchar Saathi's suspicious communication reporting and Google's phishing report. Order the channels as bank, cybercrime portal, Chakshu, CERT-In and Google. Offer Chakshu for a suspicious call, SMS or WhatsApp message within 30 days without financial loss. Show the official destination and supporting source. The person chooses and files each external report separately.

**Acceptance.** Help still offers a police complaint path if no money was lost. Opening an external resource never updates a local report as externally filed.

## Operator controls

### F-012 Retain owner-only reports

**Supported.** Keep each cleaned report as a standalone HTML page containing address, bank, arrival details, note, cleaned image, clues and removal categories. Restrict the reports directory to the server user (0700) and files to that user (0600). No database, per-user keys or public retrieval. The operator must protect the disk and backups.

**Acceptance.** The owner can open the local page without a database. A second visitor cannot retrieve it through the site.

### F-013 Expire and bound storage

**Supported.** Check hourly and remove reports after 90 days. Limit the collection to 1 GiB. At capacity refuse new writes with REPORTS_FULL and keep Get Help accessible. Never evict unexpired reports. Backups have independent retention. Report storage failure without presenting an unsuccessful write as complete.

**Acceptance.** After the next cleanup an expired report is absent while an eligible newer report remains. No deletion from an offline backup is promised.

### F-014 Expose limited service information

**Supported.** Serve form submission, health and help guidance through the application service. Place behind a TLS reverse proxy. Bound connections to 1024, headers to ten seconds, requests to thirty seconds and graceful shutdown to eight seconds. Default to same-origin web access. Keep rejection details private. Offer OpenAPI and its viewer only in local development builds with documentation enabled.

**Acceptance.** A deployed container returns no API explorer. A local developer can read the schema without registering an account.

## Open Questions

Additional verified banks and Indian languages require owner decisions. Contact availability changes over time. The cybercrime portal and Google reporting form were not confirmed reachable in the recorded contact review.
