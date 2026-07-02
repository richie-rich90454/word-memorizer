# word-memorizer

> Local‑first, scientifically‑backed vocabulary memorisation desktop app (背单词), English MVP, language‑agnostic core.

`word-memorizer` is a Tauri 2.0 desktop app whose business logic lives entirely in Rust and whose React frontend is a thin UI that renders declarative schemas received via IPC. The architecture is enterprise‑grade OOP in Rust (traits as interfaces, dependency injection, factories) with a Minecraft‑style dynamic plugin system (`.so`/`.dll`/`.dylib`), and 100% line + branch test coverage.

## Features

- **SM‑2 spaced repetition** with multi‑skill tracking, fuzzy scheduling (±10% jitter), and a post‑lapse ease boost.
- **Four default study modes** — Classic Flashcard, Typed Production, Listening Multiple‑Choice, Listening Typed — plus a plugin API for more.
- **Composite offline dictionary** aggregating WordNet, ECDICT, and CC‑CEDICT with intelligent merging.
- **Piper TTS** with a fallback chain (Piper daemon → system TTS → mock) and on‑disk audio cache.
- **Sentence mining** pipeline (chain of responsibility) that extracts unknown words and cloze sentences from arbitrary text.
- **Gamification** — XP, levels, streaks with a freeze system, and achievements.
- **Import / Export** — CSV, JSON, plain text, Anki `.apkg` (stub), Quizlet.
- **Dynamic plugins** — extend any trait (study mode, dictionary, TTS, gamification, …) without touching the core.
- **i18n** — eight locales via Fluent, all UI strings localised.
- **Accessibility** — Radix UI, full keyboard navigation, high‑contrast mode, `prefers‑reduced-motion`.
- **Local‑first** — SQLite database, your data never leaves your machine.

## Quick start (build from source)

### Prerequisites

- Rust (latest stable)
- Node.js 20+
- Tauri CLI (`cargo install tauri-cli`)
- (Optional) Piper TTS daemon for high‑quality offline voices

### Build & run

```sh
# Install frontend dependencies
npm install

# Run the desktop app in development
npm run tauri dev

# Build the release installer
npm run tauri build
```

### Verify the gates (Rust + frontend)

```sh
cargo test --workspace --exclude word-memorizer
cargo clippy --workspace --exclude word-memorizer --all-targets -- -D warnings
npx tsc --noEmit
npm run lint
```

The `--exclude word-memorizer` skips the Tauri app crate whose `build.rs` cannot run in the sandboxed environment; the pure‑Rust `core` and `engine` crates compile, lint, and test cleanly.

## Architecture overview

The Cargo workspace has five members:

| Crate | Path | Role |
|-------|------|------|
| `word-memorizer-core` | `core/` | Interfaces (traits), data models, error types, plugin API, DI container. No business logic. |
| `word-memorizer-engine` | `engine/` | Default implementations of every core trait (SM‑2, study modes, dictionary, TTS, gamification, …). |
| `word-memorizer` | `app/src-tauri/` | Tauri desktop shell: IPC commands, DB migrations, resource bundling, plugin loading. |
| `example_study_mode_tone_drill` | `plugins/` | Example dynamic plugin demonstrating the modding API. |
| `piper-daemon` | `piper-daemon/` | Standalone Piper TTS daemon binary (IPC over Unix socket / named pipe). |

```
core  ←  engine  ←  app/src-tauri
  ↑
  └── plugins/*  (depend only on core's plugin ABI)
piper-daemon  (standalone binary)
```

Every business component is a trait in `core`; command handlers and UI depend on `Box<dyn Trait>`, never concrete types. The `ServiceContainer` is built at startup via `ContainerBuilder` and passed by reference. See the [Architecture Overview](./docs/architecture/overview.md) in the docs for the full picture, and [AGENTS.md](./AGENTS.md) for the binding project rules.

## Development setup

1. Clone the repo.
2. `npm install` for the frontend.
3. Run the gates above to verify a clean baseline.
4. Pick a task (see the docs site's "Open Issues" page) and start with a failing test (TDD).
5. Commit as you go — every tiny logical change is one Conventional Commit (`feat(core): …`, `fix(srs): …`, `test(srs): …`, `docs(di): …`).

For the full contribution guide, see [CONTRIBUTING.md](./CONTRIBUTING.md) and [docs/contributing.md](./docs/contributing.md).

## Documentation

The Vitepress documentation site lives in [`docs/`](./docs/) and mirrors the code structure:

- [Architecture](./docs/architecture/overview.md) — overview, DI container, plugin system.
- [Backend](./docs/backend/srs-engine.md) — SM‑2, study modes, dictionary, TTS, sentence mining, gamification, import/export, i18n.
- [Frontend](./docs/frontend/component-tree.md) — component tree, accessibility, animations.
- [Testing](./docs/testing/strategy.md) — strategy and coverage.
- [FAQ](./docs/faq.md) — common questions.

Build the docs locally with `npx vitepress dev docs`.

## Scripts

- `scripts/download_dictionary_data.sh` — fetch WordNet / ECDICT / CC‑CEDICT SQLite databases into `app/src-tauri/resources/dictionary_data/`.
- `scripts/coverage.sh` — run `cargo tarpaulin` across the workspace and emit an HTML coverage report.

## License

MIT — see [LICENSE](./LICENSE).
