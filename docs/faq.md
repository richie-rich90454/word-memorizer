# FAQ

Common questions about `word-memorizer`. For the full architectural picture, start at the [Architecture Overview](./architecture/overview.md). For contribution questions, see [Contributing](./contributing.md).

## Installation

### Which platforms are supported?

`word-memorizer` ships installers for Windows (MSI/NSIS), macOS (DMG for both `aarch64` and `x86_64`), and Linux (AppImage). The CI matrix in [`.github/workflows/ci.yml`](https://github.com/your-org/word-memorizer/blob/main/.github/workflows/ci.yml) builds and tests on all three.

### What are the system requirements?

- Rust latest stable (for building from source).
- Node.js 20+ (for the frontend).
- Tauri CLI (for desktop builds).
- Piper TTS daemon (optional — only for high-quality offline voices; the app falls back to system TTS).

### Is there a portable build?

Yes. The Linux AppImage and the Windows `.zip` builds run without installation. The macOS DMG is a standard drag-to-Applications install.

## Usage

### Where is my data stored?

All data is local-first. The SQLite database, TTS cache, and plugin data live under your OS's app-data directory (e.g. `%APPDATA%\word-memorizer` on Windows, `~/Library/Application Support/word-memorizer` on macOS, `~/.local/share/word-memorizer` on Linux). No data leaves your machine. See [Backup](./backend/import-export.md) for export options.

### Can I sync across devices?

Not yet. The database schema already reserves `uuid` and `updated_at` columns on every table (see [AGENTS.md §12](./AGENTS.md)) so a future cloud-sync feature can land without a migration. The UI shows "Coming soon" placeholders for community/sync features.

### How do I add my own word list?

Use the import dialog (drag-and-drop or file picker) in the Decks view. Supported formats: CSV (headered, `spelling` column required), JSON wordlist, plain text (one word per line), Anki `.apkg`, and Quizlet. See [Import / Export](./backend/import-export.md) for the format details.

### Can I change the SRS algorithm?

Yes. The `SrsEngine` trait is a strategy interface (see [SM-2 SRS Engine](./backend/srs-engine.md)); a plugin implementing `SrsEngine` can replace `Sm2Engine` via the [plugin system](./architecture/plugin-system.md). The default `Sm2Engine` is the canonical scheduler wired by `ContainerBuilder`.

## Plugins

### How do I write a plugin?

Implement the `Plugin` trait from `core/src/plugin/api.rs`, compile to a `.dll`/`.so`/`.dylib`, and drop it in the `mods/` directory next to the app binary. The `PluginManager` scans `mods/` on startup, registers the plugin, and routes its provided extensions (study modes, dictionary engines, TTS engines, etc.) into the `ServiceContainer`. See the [Plugin System](./architecture/plugin-system.md) docs and the `example_study_mode_tone_drill` plugin under `plugins/`.

### Which extension points exist?

- `StudyMode` — add a new study mode (see [Study Modes](./backend/study-modes.md)).
- `DictionaryEngine` — add a new dictionary source (see [Dictionary](./backend/dictionary.md)).
- `TtsEngine` — add a new TTS backend (see [TTS](./backend/tts.md)).
- `ImportFormat` / `ExportFormat` — add new import/export formats (see [Import / Export](./backend/import-export.md)).
- `SentenceProcessor` — insert a step into the sentence-mining chain (see [Sentence Mining](./backend/sentence-mining.md)).
- `GamificationRule` — add XP sources or custom achievements (see [Gamification](./backend/gamification.md)).

### Is there a plugin store?

Not yet. The UI has a placeholder page reserved for a future plugin marketplace. Plugins today are distributed as binaries (GitHub releases, forum posts, etc.) and dropped into `mods/` manually.

## Data privacy

### Does the app phone home?

No. `word-memorizer` is local-first; no telemetry, analytics, or remote calls are made. The only network access is when you opt to download voice models or dictionary data via the in-app downloader (which fetches from the official GitHub releases).

### Where do dictionary data files come from?

WordNet, ECDICT, and CC-CEDICT SQLite databases are bundled with the full installer or fetched on demand by `scripts/download_dictionary_data.sh` (see [Dictionary](./backend/dictionary.md)). All three are open data (MIT-compatible licenses).

## Offline mode

### Does the app work fully offline?

Yes. After the initial install (which may bundle the Piper voice model and dictionary data), the app runs with no network connection. TTS falls back to the system voice if the Piper daemon is unavailable (see [TTS](./backend/tts.md) fallback chain). Dictionary lookups are served entirely from the bundled SQLite files.

### Can I use it without Piper?

Yes. Piper is optional. Without it, the app uses the platform TTS (macOS `say`, Windows SAPI, Linux speech-dispatcher). The mock TTS engine is used in tests and when neither Piper nor system TTS is available.

## Development

### How do I run the tests?

```sh
cargo test --workspace --exclude word-memorizer
npm run lint
npx tsc --noEmit
```

The `--exclude word-memorizer` skips the Tauri app crate whose `build.rs` cannot run in the sandboxed environment. See [Testing Strategy](./testing/strategy.md) and [Coverage](./testing/coverage.md).

### How do I run coverage locally?

```sh
./scripts/coverage.sh
```

This runs `cargo tarpaulin` across the workspace (excluding the Tauri app crate) and writes the HTML report to `coverage/tarpaulin-report.html`. See [Coverage](./testing/coverage.md).

### Where do I report bugs or request features?

Use the GitHub issue templates: [bug report](https://github.com/your-org/word-memorizer/issues/new?template=bug_report.md), [feature request](https://github.com/your-org/word-memorizer/issues/new?template=feature_request.md), or [plugin submission](https://github.com/your-org/word-memorizer/issues/new?template=plugin_submission.md).

## Cross-links

- [Architecture Overview](./architecture/overview.md)
- [Contributing](./contributing.md)
- [AGENTS.md](./AGENTS.md)
