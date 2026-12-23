---
name: architecture
description: DDD layer boundaries and dependency direction for this workspace. Use when adding crates or packages, wiring dependencies across layers, reviewing architecture, or unsure where code belongs (core vs images vs contracts vs middleware vs apps).
paths:
  - "packages/**"
  - "apps/**"
---

# Architecture

## When to Use

- Adding or moving code between crates
- Reviewing dependency direction or boundaries
- Unsure whether logic belongs in core, images, contracts, middleware, or an app

Dependencies point inward: adapters depend on the domain, never the reverse. See [docs/adr/001-domain-driven-design.md](../../../docs/adr/001-domain-driven-design.md).

## Layers

| Crate / package | Contains | Must NOT depend on |
| --- | --- | --- |
| `packages/core` (`scambuster-core`) | Domains, services, ports, `DomainError`, shared types | `axum`, `image`, `tokio`, `utoipa`, `tower*`, `hyper`, images, contracts, middleware, logger, apps |
| `packages/images` (`scambuster-images`) | `ScreenshotCleaner` with an image codec | apps, contracts, middleware, `axum`, `utoipa` |
| `packages/contracts` (`scambuster-contracts` + `@scambuster/contracts`) | Request/response DTOs, OpenAPI schemas, TS bindings, Zod schemas | core, images, apps, `axum` |
| `packages/middleware` (`scambuster-middleware`) | CORS, error handler, request id, request logger, `JsonBody` | images, apps |
| `packages/logger` (`scambuster-logger`) | tracing subscriber setup | images, apps |
| `apps/api` (`scambuster-api`) | Composition root, OpenAPI routes, entrypoints | (may use every crate above) |
| `apps/web` (`@scambuster/web`) | API clients, pages, components | Server internals. Use HTTP and `@scambuster/contracts` |

`boundaries.config.mjs` encodes these rules; `pnpm boundaries` checks them against `cargo metadata`. Read each rule's `comment` when unsure. `deny.toml` bans HTTP clients and DNS resolvers from the whole build.

Before you add a dependency to core or a domain crate, read [domain-driven design](https://github.com/atb00ker/dotmcp/blob/main/development/skills/domain-driven-design/SKILL.md). `pnpm boundaries` refuses any crate that is missing from the `only` list of its `approved-only` rule, and the owner approves additions.

## Logging Port

Every crate logs through the `tracing` macros (the facade); only `scambuster-logger` installs a subscriber. Core may use `tracing` but never `tracing-subscriber` or the logger crate.

## Error Handling

```rust
// BAD: build an HTTP response in a handler for a domain failure
return (StatusCode::NOT_FOUND, Json(json!({ "error": "Not found" }))).into_response();

// GOOD: fail in the service; HttpError maps DomainError to status + body
return Err(DomainError::not_found("Widget", id.to_string()));
```

Infrastructure failures use `DomainError::internal("<dotted.key>", error)` and become `500` with a generic message. HTTP envelopes: `/api-response-patterns`. Log keys: `structured-logging` rule.

## Composition Root

`apps/api/src/helpers/bootstrap.rs` (`ApiContext::create`) parses config, installs the logger and calls `create_app`. Services and adapters are built in `create_app`, stored in `AppState` and read by handlers via `State<AppState>`.

## Verification

```bash
pnpm boundaries
```
