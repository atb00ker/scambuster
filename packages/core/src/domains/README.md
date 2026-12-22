# Domains

| Domain | What it holds |
| --- | --- |
| `banks` | The banks with a verified website and phishing contact |
| `links` | Reads a suspicious address as text, writes it so that nobody opens it by accident, and lists clues in it |
| `privacy` | Removes card numbers, codes, passwords and other private details from what a person typed |
| `reports` | Turns what a reporter noticed into a report they can review and export |
| `guidance` | What to do next, and the official channels |
| `demonstrations` | Fictional examples for practice |

## Rules

- Nothing here does IO, and nothing ever contacts an address that a person reports. See [ADR-002](../../../../docs/adr/002-no-accounts-and-nothing-stored.md).
- Entities and services contain business rules only. They never use `axum`, an image codec or another framework crate. What they need from outside is a port, such as `ScreenshotCleaner`, and the clock is an argument.
- Services return `DomainResult<T>` and fail with `DomainError` variants that carry human-readable messages. A message never repeats what the person typed. HTTP mapping lives in `scambuster-middleware`.
- A clue is never a verdict. Text says what was observed and what is suspected, and never that a site is malicious, that a report was filed or that a site was taken down.
- A contact goes into `banks` or `guidance` only with the official page that shows it, read on the day in `CHECKED_ON`.
- Re-export a domain's public API from `packages/core/src/lib.rs`, and keep unit tests in a `#[cfg(test)] mod tests` block at the bottom of the file under test.
