# Camera

Camera is the Rust backend for the Oscars alternative-results application.

Run commands from this directory.

Run the service with:

```bash
cargo run
```

The initial service listens on `127.0.0.1:3000` and exposes `GET /health/live`.

## Local checks

Run the complete local check set with:

```bash
./scripts/check.sh
```

The individual commands are:

```bash
cargo fmt --all -- --check
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
```
