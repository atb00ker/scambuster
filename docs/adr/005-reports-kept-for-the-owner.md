# ADR-005: Reports Are Kept for the Owner Alone

## Status

Accepted. Replaces [ADR-002](./002-no-accounts-and-nothing-stored.md).

## Context

The website is two pages: a form with a Submit button, and a page that says what to do next. ADR-002 stored nothing, so a person had to review, save and send a report on their own. Submit needs a place to send a report. What people enter can still hold card numbers, codes, names and a picture of their screen, and some of them have just lost money.

## Decision

- **Submitted reports are stored, and only the owner can read them.** Each report is one HTML page in a private folder on the server (`REPORTS_DIR`). The folder has mode `0700` and each file `0600`. No route lists or returns a report, so the owner reads them on the server.
- **Private details are removed before storing.** Card numbers, codes, passwords and similar details never reach the disk, and neither do the values after `?` in the address. The screenshot is rebuilt without metadata, with the hidden areas painted over.
- **Reports are deleted after 90 days** (`DAYS_KEPT` in the core). That covers a complaint and its follow-up. The server checks every hour, and the form shows the number.
- **All reports together take at most 1 GiB.** After that the form says that no more reports can be taken. Anyone can submit, so the disk needs a limit.
- **A person is thanked only after their report is on the disk.** The page says that the bank and the police do not have it.
- **There are still no accounts.** A victim can start at once.
- **Logs never hold what a person typed.** They name the route, status and field.
- **Scambuster never contacts a reported address.** It reads an address as text. The build contains no HTTP client and no DNS resolver: `deny.toml` rejects them in the whole dependency tree.

## Consequences

### Positive

- One button is enough to report, and the owner can see what is going around.
- There is no database, no sign-in and no admin page to secure.

### Negative

- A break-in on the server, or a leaked backup, exposes up to 90 days of reports. Encrypt the disk.
- Automatic removal misses things, and no one reviews the text before it is stored.
- Copies in the owner's backups live as long as the backups do.
- Someone can fill the store with false reports. A public deployment needs a rate limit at its proxy.

### Neutral

- The owner learns about new reports by looking in the folder.
- The screenshot reaches the server before it is cleaned, so a public deployment needs TLS.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| PostgreSQL | A server, migrations and backups for files that one person reads |
| An admin page with sign-in | More to attack, on a site whose reports must stay private |
| Send each report to the owner by email | Puts reports in a mailbox without a time limit, and needs mail credentials |
| Send reports to banks from the server | The bank could take it as a complaint by the person, who never made one |

## References

- [Defensive scope](../product/scope.md)
