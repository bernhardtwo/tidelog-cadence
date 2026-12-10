set dotenv-load := false

default: check

profile := env_var_or_default("CADENCE_PROFILE", "")

dev:
    pnpm install --frozen-lockfile
    pnpm --filter @tidelog-cadence/app dev

fmt:
    cargo fmt --all
    pnpm exec biome format --write

lint: ui-build
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo xtask check-text
    cargo xtask check-modules
    cargo xtask check-permissions
    cargo xtask check-deps
    pnpm exec biome check
    pnpm --filter @tidelog-cadence/tokens lint-tokens
    pnpm typecheck

ui-build:
    pnpm --filter @tidelog-cadence/app build

test: ui-build
    cargo test --workspace
    pnpm test

deny:
    cargo deny check bans licenses sources advisories

audit:
    cargo audit

secrets:
    gitleaks detect --source . --no-banner --redact

check: lint test deny audit secrets
