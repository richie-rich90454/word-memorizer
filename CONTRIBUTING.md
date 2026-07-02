# Contributing to word-memorizer

Thanks for your interest in contributing! This is a short pointer to the full contribution guide; the canonical documentation lives in [`docs/contributing.md`](./docs/contributing.md) and the project rules in [`AGENTS.md`](./AGENTS.md).

## Quick start

1. Install Rust (latest stable), Node.js 20+, and the Tauri CLI (`cargo install tauri-cli`).
2. Clone the repo and install frontend dependencies: `npm install`.
3. Verify the gates pass before you start:
   ```sh
   cargo test --workspace --exclude word-memorizer
   cargo clippy --workspace --exclude word-memorizer --all-targets -- -D warnings
   npx tsc --noEmit
   npm run lint
   ```
4. Pick a task or open an issue, write a failing test first (TDD), then implement.

## Commit policy

- **Commit as you go** — every tiny logical change is one commit.
- **Conventional Commits** — `feat(core): add SrsEngine trait`, `fix(srs): correct ease factor bound`, `test(srs): add property test`, `docs(di): explain ServiceContainer builder`.
- **No broken builds** — every commit must pass `cargo test`, `cargo clippy`, `tsc`, and linting.
- **Rebase, don't merge** — keep linear history.

## Code style & architecture

All formatting and architectural rules are in [`AGENTS.md`](./AGENTS.md). Key points:

- 4-space indentation, no tabs, no blank lines in source files, opening brace on the same line as the statement.
- Everything is a trait in `core/`; concrete implementations live in `engine/`; the Tauri app and frontend depend only on trait objects.
- No `unwrap()`/`expect()` in production code — handle errors with `Result`/`Option` and `CoreError`.
- 100% line + branch coverage required for all Rust code.

## Documentation

Every public trait, struct, and module must have a corresponding `.md` file in `docs/`. Update `docs/` in the same commit as the code change. See [`docs/`](./docs/) for the Vitepress site.

## Issue & PR templates

Use the GitHub issue templates (bug report, feature request, plugin submission) and the pull request template — they encode the checklist the CI gates enforce.

For the full guide, see [docs/contributing.md](./docs/contributing.md).
