# Dictionary

`word-memorizer` aggregates multiple offline dictionary sources through a `CompositeDictionary` that implements the Composite pattern from [AGENTS.md §5.2](../../AGENTS.md). Each source is a `DictionaryEngine` strategy; the composite holds a `Vec<Box<dyn DictionaryEngine>>`, queries every engine, and merges entries that share a spelling. Plugins add new sources via the `Plugin` trait.

Source: [`core/src/traits/dictionary.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/traits/dictionary.rs), [`engine/src/dictionary/composite.rs`](https://github.com/your-org/word-memorizer/blob/main/engine/src/dictionary/composite.rs).

## `DictionaryEngine` and `DictionaryService` traits

`DictionaryEngine` is the strategy interface for a single source (WordNet, ECDICT, CC-CEDICT, …). `DictionaryService` is the composite interface aggregating results from multiple engines. Both are object-safe.

```rust
pub trait DictionaryEngine: Send+Sync{
    fn id(&self) -> &str;
    fn lookup(&self, term: &str, options: &LookupOptions) -> Result<Option<WordEntry>, CoreError>;
    fn supported_languages(&self) -> Vec<String>;
}
pub trait DictionaryService: Send+Sync{
    fn lookup_all(&self, term: &str, options: &LookupOptions) -> Result<Vec<WordEntry>, CoreError>;
    fn list_engines(&self) -> Vec<String>;
}
```

`LookupOptions` tweaks a single lookup call:

```rust
pub struct LookupOptions{
    pub include_examples: bool,
    pub max_definitions: usize,
}
impl Default for LookupOptions{
    fn default() -> Self{
        LookupOptions{ include_examples: true, max_definitions: 10 }
    }
}
```

## `CompositeDictionary`

`CompositeDictionary` owns a `Vec<Box<dyn DictionaryEngine>>` and implements `DictionaryService` by delegating `lookup_all` to every child engine, then merging entries that share a spelling (case-insensitive). It is the canonical `dictionary_service` slot wired by `ContainerBuilder`.

```rust
pub struct CompositeDictionary{
    engines: Vec<Box<dyn DictionaryEngine>>,
}
impl CompositeDictionary{
    pub fn new() -> Self;
    pub fn with_engine(engine: Box<dyn DictionaryEngine>) -> Self;
    pub fn add_engine(&mut self, engine: Box<dyn DictionaryEngine>);
    pub fn engine_count(&self) -> usize;
    pub fn merge_word_entries(entries: Vec<WordEntry>) -> Vec<WordEntry>;
}
```

`add_engine` is the plugin extension point: a plugin's `DictionaryEngine` is appended at registration time and is queried on every subsequent lookup.

## Lookup flow

`DictionaryService::lookup_all` queries each registered engine, collects `Option<WordEntry>` results, and merges:

```rust
fn lookup_all(&self, term: &str, options: &LookupOptions) -> Result<Vec<WordEntry>, CoreError>{
    let mut entries=vec![];
    for engine in &self.engines{
        if let Some(entry)=engine.lookup(term, options)?{
            entries.push(entry);
        }
    }
    Ok(Self::merge_word_entries(entries))
}
```

Engines are queried in registration order; the first error short-circuits the lookup and propagates as `CoreError`.

## Merge strategy (`merge_word_entries`)

Entries are grouped by lowercased `spelling`, preserving first-seen order. Within a group:

- `pos_entries` are concatenated.
- `examples` are concatenated and deduplicated (by equality).
- `synonyms`, `antonyms`, and `tags` are unioned and deduplicated (order-preserving).
- The first non-`None` `frequency`, `etymology`, and `morphology` win.

This means a WordNet entry contributing POS + definitions and an ECDICT entry contributing translations/examples for the same spelling produce one merged `WordEntry` with both sources' information, deduplicated lists, and the first-seen metadata. The first spelling form wins (so `"Hello"` and `"hello"` merge under `"Hello"`).

```rust
fn merge_into(target: &mut WordEntry, source: WordEntry){
    target.pos_entries.extend(source.pos_entries);
    extend_unique_examples(&mut target.examples, source.examples);
    extend_unique(&mut target.synonyms, source.synonyms);
    extend_unique(&mut target.antonyms, source.antonyms);
    extend_unique(&mut target.tags, source.tags);
    if target.frequency.is_none(){
        target.frequency=source.frequency;
    }
    if target.etymology.is_none(){
        target.etymology=source.etymology;
    }
    if target.morphology.is_none(){
        target.morphology=source.morphology;
    }
}
```

## Default engines

The `engine` crate ships three default `DictionaryEngine` implementations, each loading its data from a bundled SQLite file under `app/src-tauri/resources/dictionary_data/`:

- **`WordnetEngine`** (`engine/src/dictionary/wordnet.rs`) — English synsets, definitions, and examples from the WordNet SQLite database.
- **`EcdictEngine`** (`engine/src/dictionary/ecdict.rs`) — English-Chinese translations from the ECDICT database (MIT).
- **`CcedictEngine`** (`engine/src/dictionary/ccedict.rs`) — Chinese-English entries from CC-CEDICT.

Data files are accessed via Tauri's resource path resolver at startup. The `scripts/download_dictionary_data.sh` helper fetches the source databases for development builds (see [scripts](https://github.com/your-org/word-memorizer/blob/main/scripts/)).

## Usage example

```rust
let mut composite=CompositeDictionary::new();
composite.add_engine(Box::new(wordnet_engine));
composite.add_engine(Box::new(ecdict_engine));
let opts=LookupOptions::default();
let entries=composite.lookup_all("run", &opts).expect("lookup_all ok");
assert_eq!(entries.len(), 1);
let merged=&entries[0];
assert!(merged.pos_entries.iter().any(|pe| pe.pos==PartOfSpeech::Verb));
assert!(merged.pos_entries.iter().any(|pe| pe.pos==PartOfSpeech::Noun));
```

## Cross-links

- [Architecture Overview](../architecture/overview.md) — composite pattern in the workspace.
- [DI Container](../architecture/di-container.md) — `dictionary_service` is a mandatory slot.
- [Plugin System](../architecture/plugin-system.md) — plugins provide additional `DictionaryEngine`s.
- [Sentence Mining](./sentence-mining.md) — `DictionaryValidator` step uses the composite to validate candidate words.
