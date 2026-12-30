#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

: "${DATABASE_URL:?DATABASE_URL must be set for Camera checks}"

sqlx migrate run --source migrations
cargo fmt --all -- --check
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
cargo sqlx prepare --check
