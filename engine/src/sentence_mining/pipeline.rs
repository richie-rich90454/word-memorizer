//! Sentence-mining pipeline (PLAN.md §4.5, §12; AGENTS.md §5.2 Chain of Responsibility).
//!
//! [`SentenceMiningPipeline`] assembles a chain of
//! [`SentenceProcessor`](word_memorizer_core::traits::sentence_processor::SentenceProcessor)
//! trait objects and executes them sequentially on a [`SentenceContext`]. Each
//! processor transforms the context and passes it to the next; the final
//! context carries the accumulated metadata (tokens, unknown words, cloze
//! sentences, generated [`WordEntry`](word_memorizer_core::models::word::WordEntry)
//! list). Plugins extend the chain by pushing additional `Box<dyn SentenceProcessor>`.
use std::collections::BTreeMap;
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::word::{ExampleSentence, WordEntry};
use word_memorizer_core::traits::sentence_processor::{SentenceContext, SentenceProcessor};
use super::cloze_generator::WORD_ENTRIES_KEY;
use super::known_words::KnownWordFilter;
use super::tokenizer::SimpleTokenizer;
/// Chain-of-responsibility pipeline for sentence mining.
///
/// Construct via [`SentenceMiningPipeline::new`] (empty) and extend with
/// [`SentenceMiningPipeline::add_processor`]. [`SentenceMiningPipeline::run`]
/// executes every processor in insertion order, passing the context through.
/// [`SentenceMiningPipeline::process`] is a convenience wrapper that creates a
/// context from raw text (empty target word) and extracts any generated
/// [`WordEntry`] list from the final metadata. For cloze generation, use
/// [`SentenceMiningPipeline::run`] with a context whose `target_word` is set.
pub struct SentenceMiningPipeline{
    processors: Vec<Box<dyn SentenceProcessor>>,
}
impl SentenceMiningPipeline{
    /// Create an empty pipeline with no processors.
    pub fn new() -> Self{
        SentenceMiningPipeline{
            processors: Vec::new(),
        }
    }
    /// Append `processor` to the end of the chain.
    pub fn add_processor(&mut self, processor: Box<dyn SentenceProcessor>){
        self.processors.push(processor);
    }
    /// Number of processors currently in the chain.
    pub fn processor_count(&self) -> usize{
        self.processors.len()
    }
    /// Execute every processor in insertion order on `context`.
    ///
    /// Each processor receives the output of the previous one; if any
    /// processor returns `Err`, the chain short-circuits and the error
    /// propagates to the caller.
    pub fn run(&self, mut context: SentenceContext) -> Result<SentenceContext, CoreError>{
        for processor in &self.processors{
            context=processor.process(context)?;
        }
        Ok(context)
    }
    /// Run the chain on `text` (empty target word) and extract generated
    /// [`WordEntry`]s from the final context metadata.
    ///
    /// Returns an empty `Vec` if no processor wrote to the
    /// [`WORD_ENTRIES_KEY`] metadata slot (e.g. no cloze generator in the
    /// chain, or the target word was empty). Use [`run`](Self::run) directly
    /// when you need to supply a target word or inspect intermediate metadata.
    pub fn process(&self, text: &str) -> Result<Vec<WordEntry>, CoreError>{
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: text.to_string(),
                translation: None,
            },
            target_word: String::new(),
            metadata: BTreeMap::new(),
        };
        let final_context=self.run(context)?;
        extract_word_entries(&final_context)
    }
    /// Split `text` into trimmed, non-empty sentences.
    ///
    /// Sentences are delimited by `.`, `!`, or `?`. Leading/trailing whitespace
    /// is stripped from each sentence; empty fragments are discarded.
    pub fn process_sentences(&self, text: &str) -> Result<Vec<String>, CoreError>{
        Ok(text
            .split(['.', '!', '?'])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect())
    }
    /// Tokenize `text` and return the tokens that are NOT in `known_words`.
    ///
    /// Uses [`SimpleTokenizer`] for tokenization and [`KnownWordFilter`] for
    /// filtering (case-insensitive). This is a self-contained convenience
    /// that does not depend on the processors registered in the pipeline.
    pub fn extract_unknown_words(&self, text: &str, known_words: &[String]) -> Result<Vec<String>, CoreError>{
        let tokenizer=SimpleTokenizer::new();
        let tokens=tokenizer.tokenize(text);
        let filter=KnownWordFilter::new(known_words.to_vec(), 0);
        Ok(filter.filter_unknown(&tokens))
    }
}
impl Default for SentenceMiningPipeline{
    fn default() -> Self{
        SentenceMiningPipeline::new()
    }
}
/// Deserialize the [`WordEntry`] list stored under [`WORD_ENTRIES_KEY`] in
/// `context.metadata`. Returns an empty `Vec` if the key is absent or not an
/// array. Returns [`CoreError::Serialization`] if any element fails to
/// deserialize.
fn extract_word_entries(context: &SentenceContext) -> Result<Vec<WordEntry>, CoreError>{
    match context.metadata.get(WORD_ENTRIES_KEY){
        Some(serde_json::Value::Array(arr))=>{
            arr.iter()
                .map(|v| serde_json::from_value(v.clone()).map_err(|e| CoreError::Serialization(e.to_string())))
                .collect()
        }
        _=>Ok(vec![]),
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::sentence_mining::ClozeGenerator;
    use word_memorizer_core::models::word::ExampleSentence;
    /// Test processor that records its name into a metadata key to prove it ran.
    struct MarkerProcessor{
        label: &'static str,
    }
    impl SentenceProcessor for MarkerProcessor{
        fn name(&self) -> &str{
            self.label
        }
        fn process(&self, mut context: SentenceContext) -> Result<SentenceContext, CoreError>{
            let key="markers".to_string();
            let mut list: Vec<String>=context.metadata.get(&key)
                .and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                .unwrap_or_default();
            list.push(self.label.to_string());
            let arr: Vec<serde_json::Value>=list.into_iter().map(serde_json::Value::String).collect();
            context.metadata.insert(key, serde_json::Value::Array(arr));
            Ok(context)
        }
    }
    /// Test processor that injects a single WordEntry into the metadata, simulating
    /// the ClozeGenerator output for testing `process` extraction.
    struct StubEntryProcessor;
    impl SentenceProcessor for StubEntryProcessor{
        fn name(&self) -> &str{
            "stub_entry"
        }
        fn process(&self, mut context: SentenceContext) -> Result<SentenceContext, CoreError>{
            let entry=WordEntry{
                spelling: "stub".to_string(),
                pronunciation: None,
                pos_entries: vec![],
                examples: vec![ExampleSentence{
                    sentence: "___".to_string(),
                    translation: None,
                }],
                synonyms: vec![],
                antonyms: vec![],
                frequency: None,
                etymology: None,
                morphology: None,
                tags: vec![],
                extensions: BTreeMap::new(),
            };
            let json=serde_json::to_value(&entry).map_err(|e| CoreError::Serialization(e.to_string()))?;
            context.metadata.insert(WORD_ENTRIES_KEY.to_string(), serde_json::Value::Array(vec![json]));
            Ok(context)
        }
    }
    #[test]
    fn new_creates_empty_pipeline(){
        let pipeline=SentenceMiningPipeline::new();
        assert_eq!(pipeline.processor_count(), 0);
    }
    #[test]
    fn default_is_empty(){
        let pipeline=SentenceMiningPipeline::default();
        assert_eq!(pipeline.processor_count(), 0);
    }
    #[test]
    fn add_processor_increments_count(){
        let mut pipeline=SentenceMiningPipeline::new();
        pipeline.add_processor(Box::new(MarkerProcessor{ label: "a" }));
        assert_eq!(pipeline.processor_count(), 1);
        pipeline.add_processor(Box::new(MarkerProcessor{ label: "b" }));
        assert_eq!(pipeline.processor_count(), 2);
    }
    #[test]
    fn empty_pipeline_process_returns_empty(){
        let pipeline=SentenceMiningPipeline::new();
        let entries=pipeline.process("Hello, world!").expect("process ok");
        assert!(entries.is_empty());
    }
    #[test]
    fn empty_pipeline_run_passes_context_through(){
        let pipeline=SentenceMiningPipeline::new();
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "Hello".to_string(),
                translation: None,
            },
            target_word: "hello".to_string(),
            metadata: BTreeMap::new(),
        };
        let out=pipeline.run(context).expect("run ok");
        assert_eq!(out.sentence.sentence, "Hello");
        assert_eq!(out.target_word, "hello");
    }
    #[test]
    fn single_processor_runs(){
        let mut pipeline=SentenceMiningPipeline::new();
        pipeline.add_processor(Box::new(MarkerProcessor{ label: "solo" }));
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "Hello".to_string(),
                translation: None,
            },
            target_word: String::new(),
            metadata: BTreeMap::new(),
        };
        let out=pipeline.run(context).expect("run ok");
        let markers=out.metadata.get("markers").expect("markers key present");
        let arr=markers.as_array().expect("markers is array");
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0].as_str(), Some("solo"));
    }
    #[test]
    fn multiple_processors_run_in_order(){
        let mut pipeline=SentenceMiningPipeline::new();
        pipeline.add_processor(Box::new(MarkerProcessor{ label: "first" }));
        pipeline.add_processor(Box::new(MarkerProcessor{ label: "second" }));
        pipeline.add_processor(Box::new(MarkerProcessor{ label: "third" }));
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "Hello".to_string(),
                translation: None,
            },
            target_word: String::new(),
            metadata: BTreeMap::new(),
        };
        let out=pipeline.run(context).expect("run ok");
        let markers=out.metadata.get("markers").expect("markers key present");
        let arr=markers.as_array().expect("markers is array");
        assert_eq!(arr.len(), 3);
        assert_eq!(arr[0].as_str(), Some("first"));
        assert_eq!(arr[1].as_str(), Some("second"));
        assert_eq!(arr[2].as_str(), Some("third"));
    }
    #[test]
    fn process_extracts_word_entries_from_metadata(){
        let mut pipeline=SentenceMiningPipeline::new();
        pipeline.add_processor(Box::new(StubEntryProcessor));
        let entries=pipeline.process("The quick brown fox").expect("process ok");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].spelling, "stub");
        assert_eq!(entries[0].examples[0].sentence, "___");
    }
    #[test]
    fn process_with_tokenizer_and_cloze_generates_entry(){
        let mut pipeline=SentenceMiningPipeline::new();
        pipeline.add_processor(Box::new(SimpleTokenizer::new()));
        pipeline.add_processor(Box::new(ClozeGenerator::new()));
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "Hello, world!".to_string(),
                translation: None,
            },
            target_word: "hello".to_string(),
            metadata: BTreeMap::new(),
        };
        let out=pipeline.run(context).expect("run ok");
        let entries=extract_word_entries(&out).expect("extract ok");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].spelling, "hello");
        assert_eq!(entries[0].examples[0].sentence, "___, world!");
        let cloze=out.metadata.get("cloze").and_then(|v| v.as_str());
        assert_eq!(cloze, Some("___, world!"));
    }
    #[test]
    fn extract_unknown_words_filters_known(){
        let pipeline=SentenceMiningPipeline::new();
        let known=vec!["hello".to_string(), "world".to_string()];
        let unknown=pipeline.extract_unknown_words("hello rust world code", &known).expect("extract ok");
        assert_eq!(unknown, vec!["rust".to_string(), "code".to_string()]);
    }
    #[test]
    fn extract_unknown_words_empty_known_returns_all(){
        let pipeline=SentenceMiningPipeline::new();
        let unknown=pipeline.extract_unknown_words("hello world", &[]).expect("extract ok");
        assert_eq!(unknown, vec!["hello".to_string(), "world".to_string()]);
    }
    #[test]
    fn extract_unknown_words_case_insensitive(){
        let pipeline=SentenceMiningPipeline::new();
        let known=vec!["Hello".to_string()];
        let unknown=pipeline.extract_unknown_words("HELLO rust", &known).expect("extract ok");
        assert_eq!(unknown, vec!["rust".to_string()]);
    }
    #[test]
    fn extract_unknown_words_empty_text_returns_empty(){
        let pipeline=SentenceMiningPipeline::new();
        let unknown=pipeline.extract_unknown_words("", &[]).expect("extract ok");
        assert!(unknown.is_empty());
    }
    #[test]
    fn process_sentences_splits_on_punctuation(){
        let pipeline=SentenceMiningPipeline::new();
        let sentences=pipeline.process_sentences("Hello world. How are you? I am fine!").expect("sentences ok");
        assert_eq!(sentences, vec![
            "Hello world".to_string(),
            "How are you".to_string(),
            "I am fine".to_string(),
        ]);
    }
    #[test]
    fn process_sentences_handles_empty_string(){
        let pipeline=SentenceMiningPipeline::new();
        let sentences=pipeline.process_sentences("").expect("sentences ok");
        assert!(sentences.is_empty());
    }
    #[test]
    fn process_sentences_trims_whitespace(){
        let pipeline=SentenceMiningPipeline::new();
        let sentences=pipeline.process_sentences("  Hello  .  World  ").expect("sentences ok");
        assert_eq!(sentences, vec!["Hello".to_string(), "World".to_string()]);
    }
    #[test]
    fn process_sentences_no_terminator_returns_one_sentence(){
        let pipeline=SentenceMiningPipeline::new();
        let sentences=pipeline.process_sentences("Just a phrase").expect("sentences ok");
        assert_eq!(sentences, vec!["Just a phrase".to_string()]);
    }
}
