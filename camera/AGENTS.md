# Camera Guidelines

## Service boundary

Camera owns the backend API, PostgreSQL data, Google Sheet imports, TMDB enrichment, and app-owned media references.

Handlers translate HTTP requests. Application modules own business flows. Repository modules own SQLx queries. Integration modules own calls to Google Sheets, TMDB, and Cloudinary.

Do not put SQL in handlers or call external providers directly from handlers.

## Story and Task delivery

Work on one Camera Story at a time. Before starting a Task, read the sibling Tasks and dependency links.

Independent Tasks can run in parallel and should each target `main`. Dependent Tasks must always use stacked pull requests: the first targets `main`, and later pull requests target the previous branch until the chain is ready to merge. Never target `main` for a dependent Task. Retarget remaining pull requests to `main` after their parent changes merge.

When Cursor provides a stack workflow, create/register the stack there as well as setting the GitHub PR base branches, then verify the full chain in the stack preview.

For stacked PRs targeting a non-default branch, manually link each PR to its Task in GitHub's Development relationship. `Closes #<task-number>` alone is not enough because GitHub ignores closing keywords when the PR does not target the default branch.

Each Task normally produces one branch and one pull request. If a Task is too large for one review, split it into several pull requests while keeping the same Task issue. Close the parent Story only after all of its Tasks are complete.

## Project status

Todo means planned but not started. In Progress means implementation has started. In Review means the Task pull request is open. A merged Task PR moves the Task to Done and closes it. Stories and Epics are not marked Done automatically when all children finish; they may stay In Progress until explicitly accepted. Moving a Story or Epic to Done closes it, and reopening it moves it back to In Progress.

## Planned commands

Run commands from `camera/`.

Format: `cargo fmt --all -- --check`

Check: `cargo check`

Lint: `cargo clippy --all-targets -- -D warnings`

Test: `cargo test`

SQLx: `cargo sqlx prepare --check`

Full check: `./scripts/check.sh`

## Database safety

Use PostgreSQL for integration tests. Never run reset or destructive migration commands against a production database.

Never edit an applied migration. Add a new migration instead.

## External data

TMDB enriches films and people but does not own award results. Keep provider payloads in cache tables. Preserve Google Sheet history with stable source keys and row hashes.

## Maintenance

Keep this file updated when Camera commands, boundaries, or dependencies change.
