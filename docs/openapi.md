# OpenAPI Documentation

The API uses [`utoipa`](https://docs.rs/utoipa) and [`utoipa-axum`](https://docs.rs/utoipa-axum) to generate an OpenAPI 3.1 document from route annotations and contract types.

## Viewing the Spec

With the API running locally (`ENVIRONMENT=local`):

- **OpenAPI JSON**: <http://localhost:3000/doc>
- **Swagger UI**: <http://localhost:3000/ui>

Both routes exist only in `local`, where they need no token. In every other environment they answer `404`, so a deployed API does not publish its route list. They belong to the API crate's `docs` feature, on by default; the [container image](./deployment-container.md) is built without it and carries neither the routes nor the Swagger UI assets.

Swagger UI is compiled into the server by [`utoipa-swagger-ui`](https://docs.rs/utoipa-swagger-ui) with its `vendored` feature: the build downloads nothing, and the page loads every asset from the API under its own content security policy (`SWAGGER_UI_POLICY`), with no request to another host.

## Adding a Documented Route

1. Define the DTOs in `packages/contracts` with `ToSchema` ([ADR-004](./adr/004-contracts-and-type-sharing.md)).
2. Annotate the handler with `#[utoipa::path]` and register it with `routes!`. [`routes/reports.rs`](../apps/api/src/routes/reports.rs) is an example with a request body and errors, [`routes/guidance.rs`](../apps/api/src/routes/guidance.rs) one without.
3. Merge the router in `apps/api/src/routes/mod.rs` and add a tag to `ApiDoc` in the same file.
4. Restart the API and open `/ui`.
