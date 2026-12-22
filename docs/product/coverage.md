# Requirements Coverage

Where each part of the [requirements](./requirements.md) stands. The API is built. The screens are not, so the issues that need one stay open.

| Requirement | Where | State |
| --- | --- | --- |
| Take the address, claimed bank, time and how it arrived | [#5](https://github.com/atb00ker/scambuster/issues/5), `POST /api/v1/reports/preview` | API done, web intake open |
| Optional description and screenshot, without visiting the site again | #5 | API done, web intake open |
| Warn never to enter credentials, OTPs or bank details | [#6](https://github.com/atb00ker/scambuster/issues/6), `GET /api/v1/guidance` | Text done, screen open |
| Separate what was observed from what is suspected | #5, separate fields and separate parts of the report | API done |
| Allow redaction | #5, areas painted over in the screenshot, private details removed from text | API done, drawing the areas open |
| Never call a site malicious because of an automated check | #5, [scope](./scope.md) | Done, clues are listed as observations |
| Never publish a submission to other users | [ADR-002](../adr/002-no-accounts-and-nothing-stored.md) | Done, nothing is stored |
| A concise report to review and send | #5, `POST /api/v1/reports/export` | API done, web review open |
| Next steps for someone who already entered data | #6, `GET /api/v1/guidance` | API done, screen open |
| Official bank contacts | #6, `GET /api/v1/banks` | Done for three banks |
| Never claim that a report was filed or a site taken down | #5, [scope](./scope.md) | Done, Scambuster sends nothing and says so |
| Synthetic examples only | #6, `GET /api/v1/demonstrations` | API done, screen open |
| No automated contact with suspected sites | [Scope](./scope.md), [ADR-002](../adr/002-no-accounts-and-nothing-stored.md) | Done, enforced by the dependency checks |
| Form automation and service disruption | [Scope](./scope.md) | Out of scope |
| MIT license | [#3](https://github.com/atb00ker/scambuster/issues/3), [LICENSE](../../LICENSE) | Done |

## Gaps

- **Web screens.** The intake, the review step, the guidance and the examples need screens. They belong to #5 and #6.
- **More banks.** Only banks whose contact was read on an official page are listed. A report about any other bank works, and points the reader to the number on their card.
- **Languages.** Everything is in English. Hindi and other Indian languages are an owner decision.
