## The product

Scambuster is a proposed personal project for reducing the harm of bank impersonation in India. The product scope here is a defensive reporting and education flow: help someone recognize a suspicious page, preserve useful evidence without exposing account details, and get the report to someone authorized to act.

## Reporter experience

- A person who receives a suspicious link can provide the URL, alleged bank name, time and how it reached them. Let them optionally add a screenshot or short description without requiring that they visit the site again. Give a clear warning not to enter credentials, OTPs or banking details.
- Help the reporter identify what is observed versus suspected. Preserve sufficient context for review while allowing redaction. Do not declare a site malicious solely because an automated check guessed so, and do not publish sensitive submissions to other users.
- Produce a concise report the user can review and send to the bank, hosting provider or appropriate reporting authority. Give plain-language next steps for someone who already entered account data, including using the bank’s official contact channels. Do not claim a report has been filed or that a site has been taken down unless that is known.

### Additional project details

- Use the Scambuster personal repository. Provide a simple web intake for a suspected phishing URL such as an SBI impersonation. Let users capture the claimed brand, time, a brief description and optional redacted evidence without collecting bank credentials, OTPs or real customer data.
- Produce a report the user can review and send to the bank, hosting provider or relevant reporting authority. Provide basic victim guidance. For demonstrations, use synthetic records only in a local fixture you control.

## Scope and validation

### Additional project details

- The original third-party form automation and service-disruption proposal is out of scope. Do not automate submissions or interactions with suspected sites.

No automated interactions with suspected sites, repeated submissions or service disruption. Use synthetic examples only on local or owned fixtures for demonstrations. A useful first test is a fictional bank impersonation example: a reporter can produce a redacted report and find the next safe step without visiting the page or providing any real account information.

## Licensing

MIT licensing is permitted for this personal project. Check existing licenses and third-party obligations before applying it; do not assume it is already in place.
