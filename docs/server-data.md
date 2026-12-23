# Data on the Server

What a Scambuster server stores, field by field, and who can read it. This page follows the code as of December 2026. [ADR-005](./adr/005-reports-kept-for-the-owner.md) has the reasons.

There is no database and there are no accounts. Submitted reports are the only data, and only the owner of the server can read them.

## Fields

Each report is one HTML page in `REPORTS_DIR`. The folder is open to the server's user only (`0700`), and so is each file (`0600`).

| Field | What is stored |
| --- | --- |
| Address of the suspected page | Without the values after `?`, written so that nobody opens it by accident |
| Bank that the message named | As typed, cleaned |
| How and when the message arrived | As chosen |
| Note | Cleaned |
| Screenshot | Built again without metadata, with the hidden areas painted over |
| Clues about the address | Calculated from its text |
| What was removed | Kinds of private details, never the details |
| Time of the report | When the server received it |

Before a report is stored, the server removes card numbers, codes, passwords and similar details. This can miss something.

## What Is Never Stored

- The network address or anything else about the person who reports, unless they wrote it into the note or it is on the screenshot.
- Card numbers, codes and passwords that the check recognized.
- Anything in the log that a person typed. It names the route, status and field.

## Where End-to-End Encryption Does Not Apply

| Case | Why |
| --- | --- |
| Submitting a report | The server has to read the text and the picture to remove private details. Until then they are in its memory |
| Stored reports | The owner opens them as ordinary pages. They could be sealed for a key of the owner, which this version does not do |
| Accounts | There are none, so nobody has a key |

Reports are readable for whoever has the disk or a backup. Encrypt both.

## How Long It Stays

Reports are deleted after 90 days, checked every hour. All of them together take at most 1 GiB. Copies in backups stay as long as the backups do.

## Differences From the Design

None found.
