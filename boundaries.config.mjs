// Dependency boundaries between workspace crates, checked by `pnpm boundaries`
// (scripts/boundaries.mjs). Cargo already limits a crate to what its Cargo.toml lists; these
// rules stop the wrong entries from being added there.
//
// `from` is a crate name; `to` lists crates it must not depend on directly (normal or build
// dependencies; dev-dependencies are only compiled for tests and are not checked).
// `only` lists everything a crate may depend on, so a new dependency fails until it is approved.
//
// `deny.toml` bans HTTP clients and DNS resolvers from the whole dependency tree, so no crate can
// contact a reported address.

/** @type {{ forbidden: { name: string, severity: "error" | "warn", comment: string, from: string, to?: string[], only?: string[] }[] }} */
export default {
  forbidden: [
    {
      name: "core-approved-only",
      severity: "error",
      comment:
        "packages/core may depend on these crates only. Put IO, frameworks and SDKs behind a port in an adapter crate; only the owner approves a new one (DotMCP domain-driven-design skill)",
      from: "scambuster-core",
      only: [
        "async-trait",
        "base64",
        "jiff",
        "percent-encoding",
        "regex",
        "serde_json",
        "thiserror",
        "url",
      ],
    },
    {
      name: "core-no-infrastructure",
      severity: "error",
      comment:
        "packages/core must not depend on apps, contracts, adapters, a runtime, or HTTP, image and logging implementations",
      from: "scambuster-core",
      to: [
        "scambuster-api",
        "scambuster-contracts",
        "scambuster-images",
        "scambuster-logger",
        "scambuster-middleware",
        "scambuster-storage",
        "axum",
        "hyper",
        "image",
        "tokio",
        "tower",
        "tower-http",
        "tracing-subscriber",
        "utoipa",
      ],
    },
    {
      name: "images-only-core",
      severity: "error",
      comment:
        "packages/images implements a core port and must not depend on apps, contracts, or HTTP",
      from: "scambuster-images",
      to: [
        "scambuster-api",
        "scambuster-contracts",
        "scambuster-middleware",
        "axum",
        "hyper",
        "utoipa",
      ],
    },
    {
      name: "storage-only-core",
      severity: "error",
      comment:
        "packages/storage implements a core port and must not depend on apps, contracts, or HTTP",
      from: "scambuster-storage",
      to: [
        "scambuster-api",
        "scambuster-contracts",
        "scambuster-images",
        "scambuster-middleware",
        "axum",
        "hyper",
        "utoipa",
      ],
    },
    {
      name: "middleware-no-adapters",
      severity: "error",
      comment: "packages/middleware must not depend on other adapters or apps",
      from: "scambuster-middleware",
      to: ["scambuster-api", "scambuster-images", "scambuster-storage"],
    },
    {
      name: "logger-only-core",
      severity: "error",
      comment: "packages/logger must not depend on apps, contracts, or other adapters",
      from: "scambuster-logger",
      to: [
        "scambuster-api",
        "scambuster-contracts",
        "scambuster-images",
        "scambuster-middleware",
        "axum",
      ],
    },
    {
      name: "contracts-no-infrastructure",
      severity: "error",
      comment: "packages/contracts must stay transport-agnostic (no core, apps, adapters, or axum)",
      from: "scambuster-contracts",
      to: ["scambuster-api", "scambuster-core", "scambuster-images", "axum"],
    },
  ],
};
