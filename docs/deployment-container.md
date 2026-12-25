# Container Deployment

The [API image](../apps/api/Dockerfile) runs a static Rust server as UID and GID `10001`. The `scratch` image contains only `/server` and an empty `/reports` folder. It needs a volume for the reports, and no database or outbound network. It needs a reverse proxy for HTTPS. Serve the web bundle separately.

## Build and Run

```bash
docker build -f apps/api/Dockerfile -t scambuster-api .
docker run -d --name scambuster-api --read-only --cap-drop ALL \
  --security-opt no-new-privileges --memory 1g \
  -e ENVIRONMENT=production -e HOST=0.0.0.0 \
  -e CORS_ALLOWED_ORIGINS=https://app.example.com \
  -v scambuster-reports:/reports \
  -p 127.0.0.1:3000:3000 scambuster-api
curl --fail http://127.0.0.1:3000/health
```

See the [environment reference](./env.md) for every setting.

## Reading the Reports

Each report is one HTML file in the volume, named after its time in UTC. No page or route shows them. Copy them out and open them in a browser:

```bash
docker cp scambuster-api:/reports ./reports
```

The server deletes a report after 90 days, and refuses new ones while all of them take more than 1 GiB. Delete a file to remove a report earlier. Keep the volume on an encrypted disk, and remember that copies and backups are not deleted. A bind mount instead of a volume must belong to UID `10001`.

## The Reverse Proxy

- **TLS.** Reports hold sensitive text and pictures. Never serve the API over plain HTTP outside the machine.
- **Rate limit.** Every route is open, and anyone can fill the store. Limit `POST` requests per client address.
- **Body size.** Allow 8 MB for `/api/v1/reports`.
- **Logs.** Do not log request bodies. Scambuster never puts report data in a URL.
- **Network.** A Docker network with `internal: true` between the proxy and the API blocks outbound traffic, which the server never needs.

The server closes a connection that has not sent its headers within 10 seconds, holds at most 1,024 connections and answers `408` when a request takes longer than 30 seconds. It works on 20 reports and two screenshots at a time and lets others wait, which keeps it under 1 GB of memory.

On `SIGTERM` it gives running requests 8 seconds to finish. `docker stop` kills a container after 10 seconds.

## Web App

```bash
pnpm install --frozen-lockfile
PUBLIC_API_URL=https://api.example.com pnpm --filter @scambuster/web build
```

Serve `apps/web/dist` from a static host with a fallback to `index.html`. Add its origin to `CORS_ALLOWED_ORIGINS`.

If the web app and API share an origin, build without `PUBLIC_API_URL` and route `/api/v1/`
to the API before the static host's fallback.
