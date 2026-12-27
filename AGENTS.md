# Repository Guidelines

## Work unit

Work on one GitHub Story at a time. Each Task is normally one branch and one pull request. Tasks are the reviewable pieces of that Story.

Story issue: include the full implementation context and acceptance criteria.

Task issue: implement one coherent part of the parent Story and update the Story's acceptance criteria only when the whole Story is complete.

## Story and Task delivery

Work on one Story at a time. Before starting a Task, read the sibling Tasks and their dependency links.

Independent Tasks may be worked on in parallel and should target `main` in separate pull requests. Chained Tasks must always use stacked pull requests: the first targets `main`, and each later pull request targets the previous branch until the chain is ready to merge. Never target `main` for a dependent Task. Retarget the remaining pull requests to `main` as their parents merge.

When Cursor provides a stack workflow, create/register the stack there as well as setting the GitHub PR base branches. Verify the stack preview shows the complete chain.

For stacked PRs targeting a non-default branch, manually link each PR to its Task in GitHub's Development relationship. `Closes #<task-number>` alone is not enough because GitHub ignores closing keywords when the PR does not target the default branch.

Each Task normally produces one pull request. If a Task is too large for one review, split its implementation into several pull requests while keeping the same Task issue; do not create extra Task issues just to represent those pull requests.

## Project status

Update the GitHub Project status as work moves:

Todo: planned but not started.

In Progress: implementation has started on a branch.

In Review: the Task PR is open and ready for review.

Done: a Task PR is merged and the Task is closed. Stories and Epics are not marked Done automatically when all children finish; they may remain In Progress until explicitly accepted. When a Story or Epic is moved to Done, close that issue. When it is reopened, move it back to In Progress.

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

Use one pull request per Task by default. A Story may be completed through several Task pull requests. Target `main` for independent Tasks.

PR title format: `<type>(<scope>): <Task title> (#<task-number>)`

The PR description must include the sections from `.github/pull_request_template.md`. Use `Closes #<task-number>` when the Task is complete, and close the parent Story only after all its Tasks are complete.

Before opening a PR, run the checks documented in the relevant service `AGENTS.md`.

## Camera boundaries

Camera owns the backend API, PostgreSQL data, imports, TMDB enrichment, and app-owned media references.

Keep SQL in repository modules, business flows in application modules, HTTP translation in handlers, and external calls in integration modules.

## Safety

Never commit secrets, production data, or provider credentials. Never edit an applied database migration; add a new migration instead.

## Maintenance

Keep this file and the service guidance updated when commands, tooling, boundaries, or local dependencies change.
