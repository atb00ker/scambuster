# Requirements Coverage

Where each part of the [requirements](./requirements.md) stands.

| Requirement | Where | State |
| --- | --- | --- |
| One form with the link, bank, how and when | `/`, `POST /api/v1/reports` | Done |
| Optional note and screenshot, with private areas hidden | `/` | Done |
| Warn never to type a password, OTP or card number | `/` | Done |
| Remove private details before storing | `packages/core` (`privacy`), `packages/images` | Done |
| Only the owner reads reports, deleted after 90 days | [ADR-005](../adr/005-reports-kept-for-the-owner.md), `packages/storage` | Done |
| What to do next, with every official place to report | `/help`, `GET /api/v1/guidance` | Done |
| Never call a site malicious, or claim that others have the report | [Scope](./scope.md) | Done |
| No automated contact with suspected sites | [Scope](./scope.md) | Done, enforced by the dependency checks |
| MIT license | [LICENSE](../../LICENSE) | Done |

## Gaps

- **More banks.** Only banks whose contact was read on an official page are listed. For any other bank, the page points to the number on the card or passbook.
- **Unopened links.** The Cyber Crime Portal and the Google form did not open for the check ([contacts](./scope.md#adding-a-contact)).
- **Languages.** Everything is in English. Hindi and other Indian languages are an owner decision.
