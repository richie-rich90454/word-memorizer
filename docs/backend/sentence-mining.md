# Sentence Mining

`word-memorizer` extracts unknown words and cloze sentences from arbitrary text through a Chain of Responsibility pipeline of `SentenceProcessor` trait objects. The default chain (splitter, tokenizer, known-word filter, POS filter, dictionary validator, cloze generator) lives in `engine`; plugins extend the chain by pushing additional `Box<dyn SentenceProcessor>` (see [Plugin System](../architecture/plugin-system.md)). This realises the Chain of Responsibility pattern from [AGENTS.md §5.2](../../AGENTS.md).

Source: [`core/src/traits/sentence_processor.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/traits/sentence_processor.rs), [`engine/src/sentence_mining/`](https://github.com/your-org/word-memorizer/blob/main/engine/src/sentence_mining/).

## `SentenceProcessor` trait

`SentenceProcessor` is the Chain of Responsibility handler. Each processor transforms a `SentenceContext` and passes it to the next; the final context carries the accumulated metadata (tokens, unknown words, cloze sentences, generated `WordEntry` list).

```rust
pub trait SentenceProcessor: Send+Sync{
    fn name(&self) -> &str;
    fn process(&self, context: SentenceContext) -> Result<SentenceContext, CoreError>;
}
pub struct SentenceContext{
    pub sentence: ExampleSentence,
    pub target_word: String,
    pub metadata: BTreeMap<String, serde_json::Value>,
}
```

`metadata` is a free-form `BTreeMap<String, serde_json::Value>` so processors can stash per-step results (cloze blanks, POS tags, generated `WordEntry`s) under well-known keys without coupling to each other.

## `SentenceMiningPipeline`

`SentenceMiningPipeline` assembles the chain and executes it sequentially on a `SentenceContext`. Each processor receives the output of the previous one; if any processor returns `Err`, the chain short-circuits and the error propagates.

```rust
pub struct SentenceMiningPipeline{
    processors: Vec<Box<dyn SentenceProcessor>>,
}
impl SentenceMiningPipeline{
    pub fn new() -> Self;
    pub fn add_processor(&mut self, processor: Box<dyn SentenceProcessor>);
    pub fn processor_count(&self) -> usize;
    pub fn run(&self, context: SentenceContext) -> Result<SentenceContext, CoreError>;
    pub fn process(&self, text: &str) -> Result<Vec<WordEntry>, CoreError>;
    pub fn process_sentences(&self, text: &str) -> Result<Vec<String>, CoreError>;
    pub fn extract_unknown_words(&self, text: &str, known_words: &[String]) -> Result<Vec<String>, CoreError>;
}
```

`process` is a convenience wrapper that creates a context from raw text (empty target word) and extracts any generated `WordEntry` list from the final metadata under the `WORD_ENTRIES_KEY` slot. `process_sentences` splits text on `.`, `!`, `?` and trims each fragment. `extract_unknown_words` is a self-contained convenience that tokenizes and filters known words without depending on the registered processors.

## Default chain

The default pipeline order (PLAN.md §4.5) is:

1. **`SentenceSplitter`** — splits a paragraph into sentences (delimiters: `.`, `!`, `?`).
2. **`SimpleTokenizer`** (`engine/src/sentence_mining/tokenizer.rs`) — splits a sentence into word tokens.
3. **`KnownWordFilter`** (`engine/src/sentence_mining/known_words.rs`) — removes tokens whose interval across all skills exceeds the known-word threshold.
4. **`POSFilter`** — keeps only content words (noun, verb, adjective, adverb).
5. **`DictionaryValidator`** — checks each candidate exists in the composite dictionary (see [Dictionary](./dictionary.md)).
6. **`ClozeGenerator`** (`engine/src/sentence_mining/cloze_generator.rs`) — blanks the target word in the sentence and produces a `WordEntry` with the cloze sentence as an example.

Each step can be individually replaced by a plugin: implement `SentenceProcessor`, push it onto the pipeline via `add_processor`, and the chain runs it in order.

## Known-word threshold

`KnownWordFilter` queries the database for any card where `spelling = word` and, for all skills, `interval > threshold`. The threshold is dynamically adjusted so learners with a larger vocabulary treat more words as known:

```
threshold = 21 * (1 + (user_vocab_size / 5000))
```

capped at `60` days. `user_vocab_size` is the number of cards the learner has reviewed at least once. The base of `21` days corresponds to roughly three SM-2 success intervals — a word scheduled three weeks out is considered "known".

The standalone `extract_unknown_words` helper on `SentenceMiningPipeline` uses `KnownWordFilter::new(known_words.to_vec(), 0)` for a simple case-insensitive set membership check (threshold `0` means every supplied known word is filtered out).

## Cloze generation

`ClozeGenerator` blanks the `target_word` in `context.sentence.sentence` (replacing it with `___`) and pushes a `WordEntry` into `context.metadata` under `WORD_ENTRIES_KEY`:

```rust
let pipeline=SentenceMiningPipeline::new();
pipeline.add_processor(Box::new(SimpleTokenizer::new()));
pipeline.add_processor(Box::new(ClozeGenerator::new()));
let context=SentenceContext{
    sentence: ExampleSentence{ sentence: "Hello, world!".to_string(), translation: None },
    target_word: "hello".to_string(),
    metadata: BTreeMap::new(),
};
let out=pipeline.run(context).expect("run ok");
let entries=extract_word_entries(&out).expect("extract ok");
assert_eq!(entries[0].spelling, "hello");
assert_eq!(entries[0].examples[0].sentence, "___, world!");
```

The `cloze` metadata key also carries the blanked sentence string for direct UI consumption.

## Usage example

```rust
let pipeline=SentenceMiningPipeline::new();
let known=vec!["hello".to_string(), "world".to_string()];
let unknown=pipeline.extract_unknown_words("hello rust world code", &known).expect("extract ok");
assert_eq!(unknown, vec!["rust".to_string(), "code".to_string()]);
```

## Cross-links

- [Architecture Overview](../architecture/overview.md) — Chain of Responsibility in the workspace.
- [Dictionary](./dictionary.md) — `DictionaryValidator` step uses the composite.
- [Plugin System](../architecture/plugin-system.md) — `Plugin::provide_sentence_processors` extension point.
- [SM-2 SRS Engine](./srs-engine.md) — `KnownWordFilter` reads `SkillProgress::interval_days`.
