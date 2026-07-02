# Import / Export

`word-memorizer` reads cards into and writes cards out of a deck through `ImportFormat` and `ExportFormat` strategy interfaces. The `engine` crate ships default implementations for CSV, JSON wordlist, plain text, Anki `.apkg` (stub), and Quizlet. Plugins add new formats via `Box<dyn ImportFormat>`. This realises the Strategy pattern from [AGENTS.md §5.2](../../AGENTS.md).

Source: [`core/src/traits/import_export.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/traits/import_export.rs), [`engine/src/import_export/`](https://github.com/your-org/word-memorizer/blob/main/engine/src/import_export/).

## `ImportFormat` and `ExportFormat` traits

```rust
pub trait ImportFormat: Send+Sync{
    fn id(&self) -> &str;
    fn supported_extensions(&self) -> Vec<String>;
    fn import(&self, options: &ImportOptions) -> Result<Vec<ImportedCard>, CoreError>;
}
pub trait ExportFormat: Send+Sync{
    fn id(&self) -> &str;
    fn supported_extensions(&self) -> Vec<String>;
    fn export(&self, cards: &[Card], deck: &Deck, options: &ExportOptions) -> Result<PathBuf, CoreError>;
}
```

Both are object-safe so the DI container can hold `Vec<Box<dyn ImportFormat>>` and `Vec<Box<dyn ExportFormat>>` registries. `supported_extensions` returns extensions without the leading dot (e.g. `["csv"]`, `["json"]`).

## `ImportOptions` and `ExportOptions`

```rust
pub struct ImportOptions{
    pub source_path: PathBuf,
    pub target_deck_id: String,
    pub allow_duplicates: bool,
    pub tag_prefix: Option<String>,
}
pub struct ExportOptions{
    pub destination_path: PathBuf,
    pub include_audio: bool,
    pub include_images: bool,
    pub deck_ids: Vec<String>,
}
```

`allow_duplicates` controls whether duplicate spellings are permitted during import. `tag_prefix` is an optional prefix applied to every imported card's tags (useful for batch attribution). `include_audio` / `include_images` on export control whether referenced media assets are bundled alongside the card data.

## `ImportedCard`

One card produced by an importer, plus provenance metadata:

```rust
pub struct ImportedCard{
    pub card: Card,
    pub source_line: Option<usize>,
    pub warnings: Vec<String>,
}
```

`source_line` is the 1-based source line number for line-oriented formats (CSV, plain text, JSON arrays). `warnings` carries non-fatal issues encountered while parsing this card (e.g. missing optional field, recovered encoding error) so the UI can show a preview with caveats before the cards are committed.

## Default formats

### CSV (`engine/src/import_export/csv.rs`)

Headered CSV with a required `spelling` column and optional `definition`, `example`, and `tags` (semicolon-separated) columns. Both singular (`definition`, `example`) and plural (`definitions`, `examples`) header names are accepted via `serde(alias)` so files exported by `CsvExportFormat` round-trip cleanly. Each row becomes an `ImportedCard` whose `WordEntry` is populated with the definition as the first `PosEntry` (using `PartOfSpeech::Other` when no POS can be inferred), the example as the first `ExampleSentence`, and the split tags list.

`CsvExportFormat` writes the inverse layout: one row per card, with `definitions`, `examples`, and `tags` columns joined by `;`. The two formats round-trip: importing an exported file reproduces the original cards (modulo fields outside the CSV schema, such as audio URLs).

### JSON wordlist (`engine/src/import_export/json_wordlist.rs`)

JSON array of objects with `spelling`, `definitions`, `examples`, and `tags` fields. Each object maps directly to a `Card` with a `WordEntry`. Suitable for programmatic interchange and round-tripping with the JSON exporter.

### Plain text (`engine/src/import_export/plain_text.rs`)

One word per line; each line becomes a card with just the spelling (empty `pos_entries`, `examples`). Useful for quick import of a raw wordlist; definitions are filled in later via the dictionary lookup.

### Anki `.apkg` (`engine/src/import_export/anki_apkg.rs`)

Stub. Reads an Anki package (`.apkg` is a SQLite + ZIP archive) and produces `ImportedCard`s with the card front as `spelling` and the back as the first definition. The real parser will use `rusqlite` + `zip` to extract notes and notes' fields; the stub returns an empty list so the import pipeline can be wired without the full Anki schema.

### Quizlet (`engine/src/import_export/quizlet_export.rs`)

Exports to Quizlet's import format (term/definition tab-separated, one per line). The export only includes spelling + first definition per card.

## Import flow

The Tauri `import_cards` command receives an `ImportOptions` and dispatches to the matching `ImportFormat` based on the file extension. The importer runs on a background thread; the UI shows progress via events and a preview of `ImportedCard`s with their `source_line` and `warnings` before the user confirms the commit. Duplicate handling (skip, overwrite, duplicate) is decided by the frontend based on `allow_duplicates` and the preview.

## Export flow

`export_cards` receives an `ExportOptions` and dispatches to the matching `ExportFormat`. The exporter writes `cards` of `deck` to `options.destination_path`, optionally bundling audio/image assets referenced by the cards.

## Usage example

```rust
let importer=CsvImportFormat::new();
let opts=ImportOptions{
    source_path: PathBuf::from("words.csv"),
    target_deck_id: "deck-1".to_string(),
    allow_duplicates: false,
    tag_prefix: Some("imported".to_string()),
};
let cards=importer.import(&opts).expect("import ok");
assert!(cards.iter().all(|c| c.card.spelling.len()>0));
```

## Cross-links

- [Architecture Overview](../architecture/overview.md) — Strategy pattern in the workspace.
- [Plugin System](../architecture/plugin-system.md) — `Plugin::provide_import_formats` extension point.
- [Testing Strategy](../testing/strategy.md) — parsers are fuzz-tested with arbitrary byte input.
