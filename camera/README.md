# Camera

Camera is the Rust backend for the Oscars alternative-results application.

Run commands from this directory.

Run the service with:

```bash
cargo run
```

The initial service listens on `127.0.0.1:3000` and exposes `GET /health/live`.

## PostgreSQL

From this directory, copy `.env.example` to `.env`, then start PostgreSQL from the repository root:

```bash
docker compose -f ../infra/docker-compose.yml up -d postgres
sqlx migrate run
sqlx migrate info
DATABASE_URL=postgres://camera:camera@localhost:5432/camera_dev cargo run --bin migrate
cargo sqlx prepare --check
```

Stop PostgreSQL with:

```bash
docker compose -f ../infra/docker-compose.yml down
```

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
