# ADR-002: No Accounts, Nothing Stored, No Contact With Reported Sites

## Status

Replaced by [ADR-005](./005-reports-kept-for-the-owner.md)

## Context

A person who reports a fake bank page may just have lost money. What they enter can hold card numbers, codes, their name and a picture of their screen. The [requirements](../product/requirements.md) forbid collecting bank data, publishing submissions and touching a suspected site. The shared template comes with PostgreSQL and room for sign-in.

## Decision

- **Nothing is stored.** A report exists while a request is answered. There is no database, no file and no upload folder. The person keeps the exported file.
- **There are no accounts.** Without stored reports there is nothing to sign in to, and a victim can start at once.
- **Private details are removed on the server**, before the report comes back. The cleaned text and the rebuilt screenshot are all that a client can export.
- **Logs never hold what a person typed.** They name the route, status and field.
- **Scambuster never contacts a reported address.** It reads an address as text. The build contains no HTTP client and no DNS resolver: `deny.toml` rejects them in the whole dependency tree.
- **The person sends the report.** An export needs a request that says the report was reviewed. The address in it is written as `hxxps://name[.]example`, so nobody opens it by accident.

## Consequences

### Positive

- A break-in or a lost backup exposes no reports.
- Hosting is one container without a volume.
- A client bug cannot make the server attack or probe a site.

### Negative

- A report that was not saved is gone.
- There is no history, no count of reports and no duplicate check.
- Automatic removal misses things. The review step stays necessary, and the text says so.

### Neutral

- The screenshot reaches the server over the network before it is cleaned. A public deployment needs TLS and a rate limit at its proxy.
- Storage or accounts would need a new decision that replaces this one.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Store reports in PostgreSQL with sign-in | Collects sensitive data from victims for a feature nobody asked for |
| Clean everything in the browser only | A client that skips a step would export private details; the rules would exist twice |
| Look up the domain owner or the hosting provider | Contacts others about the address and tells them that someone reported it |
| Send reports by email from the server | Turns the service into a mail relay, and the person could not claim the report as theirs |

## References

- [Defensive scope](../product/scope.md)
- [ADR-001: Domain-Driven Design](./001-domain-driven-design.md)
