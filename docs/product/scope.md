# Defensive Scope

Scambuster helps one person do three things: recognize a suspected fake bank page, keep useful evidence without private details, and take it to someone who may act on it. The [requirements](./requirements.md) ask for this; this page draws the boundary.

## In Scope

| Part | What Scambuster does |
| --- | --- |
| Evidence | Takes what the person already has: the address, the time, how it arrived, what they saw, a screenshot |
| Privacy | Removes card numbers, codes, passwords and similar details, and rebuilds the screenshot without its metadata |
| Report | Writes a report that the person reads, corrects, saves and sends |
| Guidance | Gives next steps for each situation and lists official channels with their source |
| Education | Shows fictional examples and explains what to notice |

## Out of Scope

- Opening, scanning, looking up or taking a screenshot of a suspected site, also through a third party.
- Filling in a form on a suspected site, or sending it false data.
- Repeated submissions, denial of service, or anything else that disrupts a site.
- Sending a report for the person. They choose the recipient and send it.
- Publishing or sharing submissions, and any public list of reported sites.
- Collecting credentials, OTPs, card numbers or identity numbers.
- Investigating the people behind a site.

## Words

| Word | Meaning here |
| --- | --- |
| Observed | What the reporter saw, or what the address itself says |
| Suspected | What the reporter thinks. A report is always about a suspected page |
| Confirmed | Only the bank, the police or CERT-In can say this. Scambuster never does |

A clue in an address, such as a bank's name on a domain outside `bank.in`, is an observation. The absence of clues never means that a page is safe.

## Adding a Contact

A wrong contact sends a victim to the wrong place. Add one only after reading it on the organization's own website, with a link to that page. Update `CHECKED_ON` after reading every contact again.

## Examples

Examples use names and addresses reserved for documentation (`.example`, `203.0.113.0/24`), so none can lead to a real page or belong to a real bank.
