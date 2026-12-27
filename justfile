set windows-shell := ["powershell.exe", "-NoProfile", "-Command"]

default:
    @just --list

check:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features -- -D warnings

test:
    cargo test --workspace

# The fleet's quality gates; settings in craft-gates.toml.
gates:
    uv run python ../mcp-central-docs/scripts/craft-gates.py all --app-root .

run-app:
    cargo run -p writercraft-app --bin writercraft

run-mcp:
    cargo run -p writercraft-mcp -- --stdio

# Headless check of app and CLI, from scripts/craft.config.psd1.
smoke:
    powershell -NoProfile -ExecutionPolicy Bypass -File start.ps1 -Smoke

# Build and stage dist/. Nothing is published.
release-dry:
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1

# Authenticode-sign the staged executables and installer in dist/.
sign-release:
    powershell -NoProfile -ExecutionPolicy Bypass -File scripts/sign-release.ps1
