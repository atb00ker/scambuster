<!-- markdownlint-disable MD033 MD041 -->

<div align="center">

<img src="docs/brand/logo/svg/scambuster-icon.svg" width="88" height="88" alt="" />

# Scambuster

[![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](https://react.dev/)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](./LICENSE)

</div>

Scambuster helps people in India who receive a link to a fake bank page. It turns what they noticed into a report without private details, and shows who to tell and what to do next.

- It never opens the reported address and never sends a report by itself.
- It stores nothing and needs no account.
- It never says that a page is confirmed fraud. Only the bank or an authority can.

The API is built. The web app is a skeleton: the screens are tracked in [#5](https://github.com/atb00ker/scambuster/issues/5) and [#6](https://github.com/atb00ker/scambuster/issues/6). Scambuster is a personal project and is not affiliated with any bank or authority.

**Lost money or shared bank details?** Call your bank on the number printed on your card, then call 1930 or use [cybercrime.gov.in](https://cybercrime.gov.in).

## Quick Start

You need Rust stable, Node.js 22 and pnpm 10.

```bash
make setup          # install dependencies and copy the .env.local files
make dev            # API on :3000 and web on :4000
```

Swagger UI is at <http://localhost:3000/ui> in `local`.

## API

| Route | What it does |
| --- | --- |
| `GET /api/v1/banks` | Banks with a verified website and phishing contact |
| `GET /api/v1/guidance` | Next steps for each situation, official channels, and what "suspected" and "confirmed" mean |
| `GET /api/v1/demonstrations` | Fictional examples, each with a report that can be tried |
| `POST /api/v1/reports/preview` | Cleans what the person entered and returns the report to review |
| `POST /api/v1/reports/export` | Returns the reviewed report as text or as one HTML file |
| `GET /health` | Liveness |

Try it with a fictional page:

```bash
curl -s http://localhost:3000/api/v1/reports/preview \
  -H 'Content-Type: application/json' \
  -d '{
    "link": "https://examplebank-kyc.example/login?id=77",
    "bank": "Example Bank",
    "receivedAt": "2026-12-22T15:00:00+05:30",
    "arrival": "sms",
    "description": "It asked for my OTP."
  }'
```

## Package Map

| Path | Package | Responsibility |
| --- | --- | --- |
| `apps/api` | `scambuster-api` | axum server, composition root, routes |
| `apps/web` | `@scambuster/web` | Rsbuild and React Router web app |
| `packages/core` | `scambuster-core` | [Domains](./packages/core/src/domains/README.md): reports, links, privacy, guidance, banks, examples |
| `packages/images` | `scambuster-images` | Rebuilds screenshots without metadata and paints over hidden areas |
| `packages/contracts` | `scambuster-contracts`, `@scambuster/contracts` | DTOs, OpenAPI schemas, TypeScript bindings, Zod schemas |
| `packages/middleware` | `scambuster-middleware` | CORS, errors, request id, request log |
| `packages/logger` | `scambuster-logger` | Log output |

## Commands

| Command | Description |
| --- | --- |
| `make dev` | Run the API and the web app |
| `make check` | Format, lint, type-check, test and check boundaries |
| `make audit` | Advisories, licenses and banned crates (needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)) |
| `make contracts` | Regenerate the TypeScript bindings |
| `bash scripts/test-bruno.sh` | HTTP tests against a running API |

`make help` lists the rest.

## Documentation

- [Idea](./docs/product/idea.md), [requirements](./docs/product/requirements.md), [scope](./docs/product/scope.md) and [coverage](./docs/product/coverage.md)
- [Decisions](./docs/adr/README.md)
- [Environment variables](./docs/env.md), [deployment](./docs/deployment-container.md), [OpenAPI](./docs/openapi.md) and [dependency updates](./docs/dependency-updates.md)
- [Development guidance](./CLAUDE.md)

## License

[MIT](./LICENSE)
