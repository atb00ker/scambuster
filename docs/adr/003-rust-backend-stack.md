# ADR-003: Rust Backend Stack

## Status

Accepted

## Context

Scambuster follows the [shared template](https://github.com/atb00ker/template-rust-init) so that it can take over its fixes. This records the parts in use and what this project adds.

## Decision

| Concern | Choice |
| --- | --- |
| HTTP | axum on Tokio, `tower-http` for CORS |
| OpenAPI | `utoipa`; Swagger UI compiled in and served only in `local` |
| Logs | `tracing`, readable locally and JSON elsewhere |
| Errors | `DomainError` (`thiserror`), mapped to HTTP by `HttpError` |
| Contracts | Rust DTOs, ts-rs bindings and Zod schemas ([ADR-004](./004-contracts-and-type-sharing.md)) |
| Addresses | `url`, the parser that follows the browsers' standard, so clues match what a browser would open |
| Text cleaning | `regex`, whose running time grows only with the length of the text |
| Screenshots | `image`, with only PNG, JPEG and WebP turned on and limits on size and memory |
| Time | `jiff` |
| Tests | `cargo test`, Bruno for HTTP |

- The [container](../deployment-container.md) runs a static server as a non-root user in `scratch`. It holds no CA certificates, because the server makes no outbound requests.
- Workspace lints forbid `unsafe` and deny `println!`, `eprintln!` and `dbg!`.

## Consequences

### Positive

- One small container without a database.
- Fixes in the template carry over.

### Negative

- Two toolchains, Cargo and pnpm.
- Decoding untrusted pictures is the riskiest code here. It is memory safe, and limited in size and in how many run at once.

## References

- [ADR-001: Domain-Driven Design](./001-domain-driven-design.md)
