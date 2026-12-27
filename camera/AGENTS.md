# Camera Guidelines

## Service boundary

Camera owns the backend API, PostgreSQL data, Google Sheet imports, TMDB enrichment, and app-owned media references.

Handlers translate HTTP requests. Application modules own business flows. Repository modules own SQLx queries. Integration modules own calls to Google Sheets, TMDB, and Cloudinary.

Do not put SQL in handlers or call external providers directly from handlers.

## Story and Task delivery

Work on one Camera Story at a time. Before starting a Task, read the sibling Tasks and dependency links.

Independent Tasks can run in parallel and should each target `main`. Dependent Tasks should use stacked pull requests: the first targets `main`, and later pull requests target the previous branch until the chain is ready to merge. Retarget remaining pull requests to `main` after their parent changes merge.

Each Task normally produces one branch and one pull request. If a Task is too large for one review, split it into several pull requests while keeping the same Task issue. Close the parent Story only after all of its Tasks are complete.

## Planned commands

Format: `cargo fmt --all -- --check`

Check: `cargo check --workspace`

Lint: `cargo clippy --workspace --all-targets -- -D warnings`

Test: `cargo test --workspace`

SQLx: `cargo sqlx prepare --workspace --check`

## Database safety

Use PostgreSQL for integration tests. Never run reset or destructive migration commands against a production database.

Never edit an applied migration. Add a new migration instead.

## External data

TMDB enriches films and people but does not own award results. Keep provider payloads in cache tables. Preserve Google Sheet history with stable source keys and row hashes.

## Maintenance

Keep this file updated when Camera commands, boundaries, or dependencies change.
