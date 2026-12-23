---
name: add-domain
description: Add a new domain end-to-end in this workspace (types, port, service, adapter, contract, API route, web client). Use when adding features or new business domains.
argument-hint: "<DomainName>"
---

# Add Domain

Follow the [layering decision](../../../docs/adr/001-domain-driven-design.md) and the [domain rules](../../../packages/core/src/domains/README.md) for `$ARGUMENTS`. Check the [scope](../../../docs/product/scope.md) first. Skip the steps the change does not need.

## 1. Domain in Core

`packages/core/src/domains/<name>/`: one `mod.rs` for a small domain, or `entities/`, `ports/` and `services/` once it grows. `reports` is the full example, `guidance` the small one.

- Constructors validate and return `DomainResult<T>`. Messages are human-readable, name a field with `.with_field("name")` and never repeat the input.
- Pass the clock as an argument.
- What the domain needs from outside is an `async_trait` port, such as `ScreenshotCleaner`.
- Re-export the public types from `packages/core/src/lib.rs`, and add a row to the domain table.

## 2. Adapter

Implement a port in its own crate under `packages/`, as `packages/images` and `packages/storage` do. Fail with `DomainError::internal("<crate>.<area>.<outcome>", error)` for faults of the server. Add a rule to `boundaries.config.mjs`. `packages/storage` keeps reports as files; storing anything else needs a decision next to [ADR-005](../../../docs/adr/005-reports-kept-for-the-owner.md) first.

## 3. Contract

`packages/contracts/src/<name>.rs`, re-exported from `lib.rs`:

```rust
#[derive(Clone, Debug, Deserialize, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct WidgetDto { pub id: String, pub name: String }
```

Request types also get `deny_unknown_fields`. Run `make contracts`, then add Zod schemas to `packages/contracts/ts/index.ts` with `satisfies z.ZodType<WidgetDto>`. Core never depends on contracts.

## 4. API Route

- `apps/api/src/routes/<name>.rs` with `#[utoipa::path(...)]` handlers, merged in `routes/mod.rs`. Mapping between DTOs and domain types is in `routes/convert.rs`.
- Read bodies with `scambuster_middleware::JsonBody<T>`, path parameters with `PathParams<T>` and query strings with `QueryParams<T>`, so malformed input gets the shared `400` body.
- Return `Result<Json<DetailsResponse<WidgetDto>>, HttpError>`; `?` converts `DomainError`.
- Build the service in `create_app` and store it in `AppState`.

## 5. Web

- Path in `apps/web/src/api/endpoints.ts`, client in `apps/web/src/api/routes/<name>.ts` with `apiFetch` and the contract schema.
- Page in `apps/web/src/routes/<name>/page.tsx` with `<PageTitle page="Widgets" />`, a constant in `path.ts` and a `<Route>` in `index.tsx`.

## 6. Tests

- Core: `#[cfg(test)] mod tests` at the bottom of the file under test.
- API: colocated tests with `crate::helpers::testing::{app, get, post}`.
- Bruno: a numbered folder under `apps/api/tests/bruno/` (`/bruno-tests`).
- Run the [local checks](../../../CLAUDE.md#local-checks).

## Related

- Layer boundaries: `/architecture`
- Response envelopes: `/api-response-patterns`
- Error messages and log keys: `/dotted-error-messages`
