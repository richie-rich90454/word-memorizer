# Architecture Overview

`word-memorizer` is a local-first vocabulary memorisation desktop app built as a Rust workspace with a Tauri 2.0 shell and a thin React frontend. All business logic lives in Rust; the frontend only renders declarative schemas received via Tauri IPC.

## Workspace layout

The Cargo workspace (`Cargo.toml` at repository root) contains five members:

| Crate | Path | Role |
|-------|------|------|
| `word-memorizer-core` | `core/` | Interfaces (traits), data models, error types, plugin API, and the dependency-injection container. No business logic. |
| `word-memorizer-engine` | `engine/` | Default implementations of every core trait: SM-2 SRS engine, study modes, dictionary, TTS wrapper, gamification, import/export, sentence mining. |
| `word-memorizer` | `app/src-tauri/` | Tauri desktop shell: IPC commands, database migrations, resource bundling, plugin loading. |
| `example_study_mode_tone_drill` | `plugins/example_study_mode_tone_drill/` | Example dynamic plugin (`.dll`/`.so`/`.dylib`) demonstrating the modding API. |
| `piper-daemon` | `piper-daemon/` | Standalone TTS daemon binary (Piper) communicated with via IPC. |

## Dependency flow

```
core  ←  engine  ←  app/src-tauri
  ↑
  └── plugins/*  (depend only on core's plugin ABI)
piper-daemon  (standalone binary, no workspace deps)
```

- **`core`** depends on no other workspace crate. It defines the stable ABI (`abi_stable`) that plugins program against.
- **`engine`** depends on `core` and provides concrete implementations of every trait.
- **`app/src-tauri`** depends on both `core` and `engine`, assembling the `ServiceContainer` at startup and exposing Tauri commands to the frontend.
- **Plugins** depend only on `core`'s plugin API (`core::plugin`), never on `engine` or the app. This ensures binary compatibility—plugins compiled against `core` load into any app version with a matching ABI.
- **`piper-daemon`** is a standalone binary with no workspace dependencies.

## Architectural principles

1. **Everything is a trait** — all business components are defined as traits in `core/`, even if only one implementation exists initially. Command handlers and UI code depend on `Box<dyn Trait>`, never concrete types.
2. **Dependency injection** — the `ServiceContainer` (defined in `core/`) is built at startup and passed by reference. No service retrieves its own dependencies; everything is constructor-injected.
3. **Plugin system** — dynamic plugins implement the `Plugin` trait from `core/` and are loaded from a `mods/` directory at runtime via `libloading`. The plugin ABI is stabilised with `abi_stable`.
4. **State belongs to Rust** — React holds only ephemeral UI state (e.g., which tab is active). All business state lives in Rust and is accessed via `invoke` IPC calls.
5. **No business logic in the frontend** — the React app renders declarative schemas produced by `CardRenderer` trait implementations. It never makes decisions about scheduling, scoring, or data access.

## Key crate contents

### `core/`

- `src/error.rs` — `CoreError` enum (unified error type for all core operations).
- `src/models/` — data models: `WordEntry`, `Deck`, `Card`, `Profile`, `SkillProgress`, `XpRecord`, `Achievement`, `Question`, `Answer`, `Feedback`.
- `src/traits/` — interface traits: `SrsEngine`, `StudyMode`, `DictionaryEngine`, `TtsEngine`, `ImportFormat`, `ExportFormat`, `SentenceProcessor`, `GamificationRule`, `CardRenderer`, `MorphologyAnalyzer`.
- `src/plugin/` — plugin API: `Plugin` trait (ABI-stable), `PluginManager`, `PluginContext`.
- `src/di/` — dependency injection: `ServiceContainer`, `ContainerBuilder`, `Provider`.
- `src/events/` — `EventBus` and `Event` enum for decoupled inter-service communication.

### `engine/`

- `src/srs/` — SM-2 implementation with multi-skill tracking and fuzzy scheduling.
- `src/study_modes/` — default study modes (flashcard, typed production, listening, etc.).
- `src/dictionary/` — composite dictionary engine with caching.
- `src/tts/` — TTS engine wrapper with caching decorator.
- `src/gamification/` — XP, achievements, streak tracking.
- `src/import_export/` — Anki, CSV, JSON import/export.
- `src/sentence_mining/` — sentence processing pipeline (chain of responsibility).

### `app/src-tauri/`

- `src/commands/` — Tauri IPC command handlers (mirror REST endpoints).
- `src/db/` — SQLite migrations and connection pooling.
- `src/resources/` — bundled resources (word lists, voice models).
- `src/plugin_loader/` — dynamic plugin discovery and registration.

### `plugins/`

- Each subdirectory is a self-contained dynamic plugin that compiles to a `.dll`/`.so`/`.dylib`. Plugins implement `core::plugin::Plugin` and are loaded at runtime.

### `piper-daemon/`

- A standalone binary wrapping the Piper TTS engine, exposing an IPC interface (Unix socket / named pipe) for the main app to request speech synthesis without blocking the UI thread.
