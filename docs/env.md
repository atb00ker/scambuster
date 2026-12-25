# Environment Variables

`make setup` copies the samples when the targets are missing:

| App | Sample | Target |
| --- | --- | --- |
| API | `apps/api/.env.sample` | `apps/api/.env.local` |
| Web | `apps/web/.env.example` | `apps/web/.env.local` |

Rust binaries read the process environment only. `scripts/with-env.sh <file> <command>` loads a file first (variables already set in the shell win), which is how `make dev` uses `apps/api/.env.local`.

Invalid or missing variables stop the process with a dotted key and every offending name, for example `api.config.env.invalid ENVIRONMENT, PORT`.

## API (`apps/api/.env.local`)

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `ENVIRONMENT` | Yes | none | `local`, `development`, `staging`, or `production` |
| `HOST` | No | `127.0.0.1` | Bind address (`0.0.0.0` in containers) |
| `PORT` | No | `3000` | HTTP port |
| `REPORTS_DIR` | Yes | none | Folder for submitted reports, created with access for the server's user only. The container image sets `/reports` |
| `LOG_LEVEL` | No | `info` | `debug`, `info`, `warn`, or `error` |
| `CORS_ALLOWED_ORIGINS` | No | none | Comma-separated origins browsers may call from, each exactly as the browser sends it: scheme, host, and a port unless it is the default (`https://app.example.com`, `tauri://localhost`). No wildcards, paths, trailing slashes, or default ports (`:443` for `https`); an entry in another form stops the server at startup. `http://localhost` and `http://127.0.0.1` on any port are always allowed in `local` |

The server has no secrets. Every route is open, and `/doc` and `/ui` exist only in `local` ([OpenAPI](./openapi.md)).

## Web (`apps/web/.env.local`)

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `PUBLIC_API_URL` | No | `http://localhost:3000` in development, page origin in production | Base URL for API requests from the browser (inlined at build time). An unset or blank value uses the default. |
