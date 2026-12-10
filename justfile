set dotenv-load := false

default: check

dev profile=env_var_or_default("CADENCE_PROFILE", ""):
    #!/usr/bin/env bash
    set -euo pipefail
    pnpm install --frozen-lockfile
    dir="{{profile}}"
    if [ -z "$dir" ]; then dir="$(mktemp -d "${TMPDIR:-/tmp}/cadence-profile.XXXXXX")"; fi
    echo "Cadence profile: $dir"
    pnpm exec tauri dev -- -- --profile "$dir"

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
    cargo xtask check-sidecars
    pnpm exec biome check
    pnpm --filter @tidelog-cadence/tokens lint-tokens
    pnpm typecheck

bundle:
    pnpm install --frozen-lockfile
    cargo xtask sidecars
    pnpm exec tauri build --config app/tauri.bundle.conf.json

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
