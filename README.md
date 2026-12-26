<!-- markdownlint-disable MD033 MD041 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo/svg/scambuster-mark-white.svg">
  <img src="docs/brand/logo/svg/scambuster-mark.svg" width="88" height="88" alt="" />
</picture>

# Scambuster

[![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![React](https://img.shields.io/badge/React-19-61DAFB?logo=react&logoColor=black)](https://react.dev/)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](./LICENSE)

</div>

Scambuster helps people in India who receive a link to a fake bank page. They fill in one form, press Submit, and see what to do next and every official place to report the link.

- It never opens the reported address.
- It needs no account. Private details such as card numbers and codes are removed before a report is stored.
- Only the person who runs it can read the reports, and they are deleted after 90 days.
- It never says that a page is confirmed fraud, or that a bank or the police have the report.

Scambuster is a personal project and is not affiliated with any bank or authority.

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
| `GET /api/v1/guidance` | Banks for the form, official channels, next steps, and how long reports are kept |
| `POST /api/v1/reports` | Cleans and stores a report, and answers with who else to tell |
| `GET /health` | Liveness |

No route returns a stored report. To read them, open the files in the folder set by `REPORTS_DIR` (`.run/reports` in development).

Try it with a fictional page:

```bash
curl -s http://localhost:3000/api/v1/reports \
  -H 'Content-Type: application/json' \
  -d '{
    "link": "https://examplebank-kyc.example/login?id=77",
    "bank": "Example Bank",
    "receivedAt": "2026-12-22T15:00:00+05:30",
    "arrival": "sms",
    "note": "It asked for my OTP."
  }'
```

## Package Map

| Path | Package | Responsibility |
| --- | --- | --- |
| `apps/api` | `scambuster-api` | axum server, composition root, routes |
| `apps/web` | `@scambuster/web` | Rsbuild and React Router web app |
| `packages/core` | `scambuster-core` | [Domains](./packages/core/src/domains/README.md): reports, links, privacy, guidance, banks |
| `packages/images` | `scambuster-images` | Rebuilds screenshots without metadata and paints over hidden areas |
| `packages/storage` | `scambuster-storage` | Keeps submitted reports as private files |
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
- [Data on the server](./docs/server-data.md), with every stored field and who reads it
- [Environment variables](./docs/env.md), [deployment](./docs/deployment-container.md), [OpenAPI](./docs/openapi.md) and [dependency updates](./docs/dependency-updates.md)
- [Development guidance](./CLAUDE.md)

## License

[MIT](./LICENSE)

See [BRANDING.md](BRANDING.md) for logo and icon reuse, including in forks.
