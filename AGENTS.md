# Repository Guidelines

## Work unit

Work on one GitHub Story per branch and pull request. Tasks are the reviewable pieces of that Story.

Story issue: include the full implementation context and acceptance criteria.

Task issue: implement one coherent part of the parent Story and update the Story's acceptance criteria only when the whole Story is complete.

## Story and Task delivery

Work on one Story at a time. Before starting a Task, read the sibling Tasks and their dependency links.

Independent Tasks may be worked on in parallel and should target `main` in separate pull requests. Tasks that depend on one another should use stacked pull requests: the first targets `main`, and each later pull request targets the previous branch until the chain is ready to merge. Retarget the remaining pull requests to `main` as their parents merge.

Each Task normally produces one pull request. If a Task is too large for one review, split its implementation into several pull requests while keeping the same Task issue; do not create extra Task issues just to represent those pull requests.

## Branches

Pattern: `camera/<issue-number>-<short-kebab-title>`

Example: `camera/5-bootstrap-rust-service`

Use `lights/` for frontend work and `action/` only after the Action layer is defined.

## Commits

Format: `<type>(<scope>): <imperative summary> (#<issue>)`

Allowed types: `feat`, `fix`, `test`, `docs`, `refactor`, `chore`, `ci`.

Example: `feat(camera): bootstrap Rust service (#5)`

Keep commits focused. Do not mix unrelated cleanup with Story work.

## Pull requests

Use one pull request per Story. Target `main`.

PR title format: `<type>(<scope>): <Story title> (#<story-number>)`

The PR description must include the sections from `.github/pull_request_template.md`. Use `Closes #<story-number>` only when the complete Story is finished.

Before opening a PR, run the checks documented in the relevant service `AGENTS.md`.

## Camera boundaries

Camera owns the backend API, PostgreSQL data, imports, TMDB enrichment, and app-owned media references.

Keep SQL in repository modules, business flows in application modules, HTTP translation in handlers, and external calls in integration modules.

## Safety

Never commit secrets, production data, or provider credentials. Never edit an applied database migration; add a new migration instead.

## Maintenance

Keep this file and the service guidance updated when commands, tooling, boundaries, or local dependencies change.
