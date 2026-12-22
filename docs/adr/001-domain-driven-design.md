# ADR-001: Domain-Driven Design and Clean Architecture

## Status

Accepted

## Context

The rules that matter here decide what is removed from a report, what counts as a clue and which contact is shown. They must be easy to read and test without a server. The structure follows the [shared template](https://github.com/atb00ker/template-rust-init), without its database and authentication ([ADR-002](./002-no-accounts-and-nothing-stored.md)).

## Decision

Dependencies point inward: adapters depend on the domain, never the reverse.

```mermaid
flowchart TB
  subgraph apps [Apps]
    Web["apps/web (Rsbuild SPA)"]
    API["apps/api (axum)"]
  end

  subgraph packages [Packages]
    Contracts["packages/contracts - DTOs, OpenAPI, TS bindings"]
    Core["packages/core - domains and ports"]
    Images["packages/images - screenshot cleaner"]
    MW["packages/middleware"]
    Log["packages/logger"]
  end

  Web -->|HTTP| API
  Web --> Contracts
  API --> Contracts
  API --> Core
  API --> Images
  API --> MW
  API --> Log
  MW --> Core
  MW --> Contracts
  Images --> Core
  Log --> Core
```

- **`packages/core`** holds the domains and the ports they need. It does no IO and takes the clock as an argument.
- **`packages/images`** implements the `ScreenshotCleaner` port with an image codec.
- **`packages/contracts`** holds the DTOs that the API and the web app share ([ADR-004](./004-contracts-and-type-sharing.md)).
- **`packages/middleware`** and **`packages/logger`** are shared HTTP and logging adapters.
- **`apps/api`** builds the services, maps requests to them and errors to responses.
- **`apps/web`** talks to the API over HTTP.

Cargo and `pnpm boundaries` enforce the rules. The [`add-domain` skill](../../.claude/skills/add-domain/SKILL.md) lists the steps for a new domain.

## Consequences

### Positive

- The privacy and wording rules are tested as plain functions.
- The image codec can change without touching a rule.

### Negative

- DTOs repeat the shape of the domain types and need mapping code.

## References

- [ADR-003: Rust Backend Stack](./003-rust-backend-stack.md)
- [ADR-004: Contracts and Type Sharing](./004-contracts-and-type-sharing.md)
