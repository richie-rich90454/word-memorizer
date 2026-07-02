# Coverage

`word-memorizer` enforces the SQLite standard from [AGENTS.md §8](../../AGENTS.md): **100% line coverage and 100% branch coverage** for all Rust code, plus **100% type-safety** in TypeScript. This page documents the coverage tooling, the current status, and how the requirement is enforced in CI.

## Requirement

- **Rust** — 100% line + 100% branch coverage required for all code in `core`, `engine`, `plugins/*`, and `piper-daemon`. The Tauri app crate (`word-memorizer`) is excluded from coverage because its `build.rs` cannot execute in the sandboxed CI environment.
- **TypeScript** — `strict: true` in `tsconfig.json`; no `any` without an inline justification comment. Enforced by ESLint.
- Every commit must pass `cargo test`, `cargo clippy` (with `clippy::all`, `clippy::pedantic`, `clippy::nursery`), `tsc --noEmit`, and `npm run lint`. No broken builds land on `main`.

See [Testing Strategy](./strategy.md) for the full TDD methodology and test taxonomy (unit, property, integration, fuzz, mutation, benchmark, E2E).

## Coverage tools

### `cargo-tarpaulin`

The primary coverage tool. The `scripts/coverage.sh` helper runs the workspace tests with coverage reporting:

```bash
#!/bin/bash
set -euo pipefail
cargo tarpaulin --workspace --exclude word-memorizer --out html --output-dir coverage/
```

The HTML report lands in `coverage/tarpaulin-report.html`. The `--exclude word-memorizer` flag mirrors the CI test command so coverage numbers match the gating pipeline.

### `grcov`

Alternative coverage tool used when `tarpaulin`'s Linux-only restriction matters. `grcov` aggregates `llvm-cov`-style coverage data and is compatible with the LLVM coverage instrumentation built into the Rust toolchain.

### Mutation testing (`cargo-mutants`)

Run weekly (not per-commit) with the aim of **0 surviving mutants**. A surviving mutant indicates a test gap — either a missing assertion or an uncovered branch — and must be closed before the next weekly run. The `proptest` suite on `Sm2Engine` is the primary defence against mutants in the scheduler (see [SM-2 SRS Engine](../backend/srs-engine.md)).

## CI gating

The [CI workflow](https://github.com/your-org/word-memorizer/blob/main/.github/workflows/ci.yml) runs on every push and pull request to `main`:

- **Rust job** (matrix: Ubuntu, Windows, macOS) — `cargo build --workspace --exclude word-memorizer`, `cargo clippy --workspace --exclude word-memorizer --all-targets -- -D warnings`, `cargo test --workspace --exclude word-memorizer`.
- **Frontend job** (Ubuntu) — `npm ci`, `npx tsc --noEmit`, `npm run lint`.

Coverage is collected separately via `scripts/coverage.sh` (developer-run) and the weekly mutation-testing job. The CI gates are correctness gates (build + test + lint); coverage percentage is enforced by review and the weekly mutant run rather than a hard fail in CI, because reaching 100% on a new feature requires the test file to grow alongside the implementation (see [AGENTS.md §2](../../AGENTS.md)).

## Current status

Phase 0 ships **76 tests** workspace-wide (57 in `core` + 19 in `engine`), all passing under:

```sh
cargo test --workspace --exclude word-memorizer
```

| Crate | Tests |
|-------|-------|
| `word-memorizer-core` | 57 |
| `word-memorizer-engine` | 19 |
| **Total** | **76** |

The `--exclude word-memorizer` skips the Tauri app crate whose `build.rs` cannot execute in the sandboxed environment (it requires the Tauri build script); the pure-Rust `core` and `engine` crates compile, lint, and test cleanly.

## Coverage gaps to close

The current test suite exercises the SM-2 algorithm, the DI container, the plugin manager, the dictionary composite, the TTS cache, the sentence-mining pipeline, and the gamification engine exhaustively (property tests + edge cases). Future coverage work:

- **Parsers** (CSV, JSON, plain text, Anki `.apkg`, Quizlet) — fuzz testing harnesses will be added in the import/export phase to exercise the parser entry points with arbitrary byte input (see [Testing Strategy](./strategy.md)).
- **Database operations** — a fake/mock repository will land alongside the SQLx repository layer in the database phase.
- **E2E** — `tauri-driver`/Playwright will cover critical user paths (onboarding, a full review session) against the built Tauri app.
- **Benchmarks** — `criterion` benchmarks for SRS scheduling over 100k cards live in `engine/benches/sm2_benchmark.rs` and guard against hot-path regressions.

## TypeScript coverage

- `strict: true` in `tsconfig.json`; `noImplicitAny`, `strictNullChecks`, etc. all enabled.
- No `any` without an inline justification comment — enforced by ESLint with `typescript-eslint` strict rules.
- `npm run lint` is a CI gate (see the frontend job above).

## Cross-links

- [Testing Strategy](./strategy.md) — TDD methodology and the full test taxonomy.
- [SM-2 SRS Engine](../backend/srs-engine.md) — the property tests that defend the scheduler against mutants.
- [DI Container](../architecture/di-container.md) — wiring tests.
- [Contributing](../contributing.md) — local setup and the verification commands.
