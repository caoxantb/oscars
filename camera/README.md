# Camera

Camera is the Rust backend for the Oscars alternative-results application.

Run commands from this directory.

Run the service with:

```bash
cargo run
```

The initial service listens on `127.0.0.1:3000` and exposes `GET /health/live`.

## Local checks

```bash
cargo fmt --all -- --check
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
```
