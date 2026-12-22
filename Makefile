.PHONY: help install update update-latest setup dev dev-api dev-web contracts test audit check build clean

.DEFAULT_GOAL := help

CONTRACTS_TS := packages/contracts/ts/generated

help:
	@echo "Targets:"
	@echo "  install        Install pnpm and Cargo dependencies"
	@echo "  update         Update dependencies within semver ranges"
	@echo "  update-latest  Update pnpm dependencies to latest stable (Cargo: see README)"
	@echo "  setup          Install and copy the env samples"
	@echo "  dev            Run API (:3000) + web (:4000)"
	@echo "  dev-api        Run the API only"
	@echo "  dev-web        Run the web dev server only"
	@echo "  contracts      Regenerate TypeScript bindings from Rust contracts"
	@echo "  test           Rust and TypeScript unit tests"
	@echo "  audit          Dependency advisories, licenses, and sources (needs cargo-deny and the network)"
	@echo "  check          Format, lint, type-check, test, and check dependency boundaries"
	@echo "  build          Release API binary + production web bundle"
	@echo "  clean          Wipe build output and dependencies"

install:
	pnpm install
	cargo fetch

update:
	pnpm update
	cargo update

update-latest:
	pnpm update-latest
	cargo update

setup: install
	cp -n apps/api/.env.sample apps/api/.env.local 2>/dev/null || true
	cp -n apps/web/.env.example apps/web/.env.local 2>/dev/null || true

dev:
	$(MAKE) --no-print-directory -j 2 dev-api dev-web

dev-api:
	bash scripts/dev-api.sh

dev-web:
	pnpm --filter @scambuster/web dev

contracts:
	rm -rf $(CONTRACTS_TS)
	cargo test -q -p scambuster-contracts export_bindings

test:
	cargo test --workspace
	pnpm test

check:
	cargo fmt --all
	pnpm check:fix:all
	pnpm check:markdown:fix
	cargo clippy --workspace --all-targets --all-features -- -D warnings
	cargo clippy -p scambuster-api --all-targets --no-default-features -- -D warnings
	bash scripts/lint-rust-imports.sh
	pnpm type-check
	$(MAKE) --no-print-directory test
	pnpm boundaries

# The Security workflow runs the same checks; `deny.toml` holds the rules.
audit:
	@command -v cargo-deny >/dev/null || (echo "Install cargo-deny first: cargo install --locked cargo-deny" && false)
	cargo deny --all-features check
	pnpm audit --prod

build:
	cargo build --release -p scambuster-api
	pnpm --filter @scambuster/web build

clean:
	cargo clean
	find . -name node_modules -type d -prune -exec rm -rf {} +
	find . \( -name dist -o -name out -o -name .run \) -type d -prune -exec rm -rf {} +
