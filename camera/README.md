# Camera

Camera is the Rust backend for the Oscars alternative-results application.

Run the service with:

```bash
cargo run -p camera
```

The initial service listens on `127.0.0.1:3000` and exposes `GET /health/live`.

## Local checks

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Run commands from the repository root.
