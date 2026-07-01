//! Known-word filter for sentence mining (PLAN.md §4.5, §12; AGENTS.md §5.2).
//!
//! [`KnownWordFilter`] implements [`SentenceProcessor`] by reading the token
//! list produced by [`SimpleTokenizer`](crate::sentence_mining::SimpleTokenizer)
//! from the context metadata (key [`TOKENS_KEY`]), dropping any token whose
//! lowercased form is in the known-words set, and writing the surviving
//! (unknown) tokens back to the context metadata under [`UNKNOWN_WORDS_KEY`].
//! Downstream processors (e.g. cloze generator) consume the unknown list.
use std::collections::HashSet;
use word_memorizer_core::error::CoreError;
use word_memorizer_core::traits::sentence_processor::{SentenceContext, SentenceProcessor};
use super::tokenizer::TOKENS_KEY;
/// Metadata key under which [`KnownWordFilter`] stores the filtered unknown
/// tokens as a `serde_json::Value::Array` of `Value::String`.
pub const UNKNOWN_WORDS_KEY: &str="unknown_words";
/// Filters known words out of a token stream.
///
/// Words are matched case-insensitively: both the stored set and the lookup
/// are lowercased. The `threshold` field stores the SRS interval threshold
/// that qualifies a word as "known" (PLAN.md §12); it is not enforced here
/// but is carried so callers (e.g. the DI container) can read it back.
///
/// Construct via [`KnownWordFilter::new`] or [`Default`]. When used as a
/// [`SentenceProcessor`], the filter reads `context.metadata[TOKENS_KEY]`,
/// removes known tokens, and writes the unknown tokens to
/// `context.metadata[UNKNOWN_WORDS_KEY]`.
#[derive(Default)]
pub struct KnownWordFilter{
    known_words: HashSet<String>,
    threshold: i64,
}
impl KnownWordFilter{
    /// Create a new filter with `known_words` (matched case-insensitively)
    /// and the SRS interval `threshold` that qualifies a word as "known".
    pub fn new(known_words: Vec<String>, threshold: i64) -> Self{
        KnownWordFilter{
            known_words: known_words.into_iter().map(|w| w.to_lowercase()).collect(),
            threshold,
        }
    }
    /// Return `true` if `word` (compared case-insensitively) is in the known set.
    pub fn is_known(&self, word: &str) -> bool{
        self.known_words.contains(&word.to_lowercase())
    }
    /// Add `word` to the known set (lowercased automatically).
    pub fn add_known(&mut self, word: String){
        self.known_words.insert(word.to_lowercase());
    }
    /// Number of known words currently tracked.
    pub fn count(&self) -> usize{
        self.known_words.len()
    }
    /// The configured SRS interval threshold.
    pub fn threshold(&self) -> i64{
        self.threshold
    }
    /// Return the subset of `tokens` that are NOT known, preserving order.
    pub fn filter_unknown(&self, tokens: &[String]) -> Vec<String>{
        tokens.iter().filter(|t| !self.is_known(t)).cloned().collect()
    }
}
impl SentenceProcessor for KnownWordFilter{
    fn name(&self) -> &str{
        "known_word_filter"
    }
    fn process(&self, mut context: SentenceContext) -> Result<SentenceContext, CoreError>{
        let tokens: Vec<String>=context.metadata.get(TOKENS_KEY)
            .and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        let unknown=self.filter_unknown(&tokens);
        let arr: Vec<serde_json::Value>=unknown.into_iter().map(serde_json::Value::String).collect();
        context.metadata.insert(UNKNOWN_WORDS_KEY.to_string(), serde_json::Value::Array(arr));
        Ok(context)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use word_memorizer_core::models::word::ExampleSentence;
    use std::collections::BTreeMap;
    #[test]
    fn name_is_known_word_filter(){
        let filter=KnownWordFilter::default();
        assert_eq!(filter.name(), "known_word_filter");
    }
    #[test]
    fn filter_unknown_removes_known_words(){
        let filter=KnownWordFilter::new(vec!["hello".to_string(), "world".to_string()], 21);
        let tokens=vec!["hello".to_string(), "rust".to_string(), "world".to_string(), "code".to_string()];
        let unknown=filter.filter_unknown(&tokens);
        assert_eq!(unknown, vec!["rust".to_string(), "code".to_string()]);
    }
    #[test]
    fn is_known_is_case_insensitive(){
        let filter=KnownWordFilter::new(vec!["Hello".to_string()], 21);
        assert!(filter.is_known("hello"));
        assert!(filter.is_known("HELLO"));
        assert!(filter.is_known("Hello"));
        assert!(!filter.is_known("world"));
    }
    #[test]
    fn empty_filter_passes_all_through(){
        let filter=KnownWordFilter::default();
        let tokens=vec!["hello".to_string(), "world".to_string()];
        let unknown=filter.filter_unknown(&tokens);
        assert_eq!(unknown, tokens);
    }
    #[test]
    fn add_known_adds_word(){
        let mut filter=KnownWordFilter::default();
        assert!(!filter.is_known("rust"));
        filter.add_known("Rust".to_string());
        assert!(filter.is_known("rust"));
        assert!(filter.is_known("RUST"));
    }
    #[test]
    fn count_returns_known_word_count(){
        let filter=KnownWordFilter::new(vec!["a".to_string(), "b".to_string(), "c".to_string()], 21);
        assert_eq!(filter.count(), 3);
    }
    #[test]
    fn count_starts_at_zero_for_default(){
        let filter=KnownWordFilter::default();
        assert_eq!(filter.count(), 0);
    }
    #[test]
    fn threshold_returns_configured_value(){
        let filter=KnownWordFilter::new(vec![], 42);
        assert_eq!(filter.threshold(), 42);
    }
    #[test]
    fn filter_unknown_preserves_order(){
        let filter=KnownWordFilter::new(vec!["b".to_string()], 21);
        let tokens=vec!["a".to_string(), "b".to_string(), "c".to_string(), "d".to_string()];
        let unknown=filter.filter_unknown(&tokens);
        assert_eq!(unknown, vec!["a".to_string(), "c".to_string(), "d".to_string()]);
    }
    #[test]
    fn process_filters_tokens_from_metadata(){
        let filter=KnownWordFilter::new(vec!["hello".to_string()], 21);
        let mut metadata=BTreeMap::new();
        let tokens=vec![
            serde_json::Value::String("hello".to_string()),
            serde_json::Value::String("rust".to_string()),
            serde_json::Value::String("world".to_string()),
        ];
        metadata.insert(TOKENS_KEY.to_string(), serde_json::Value::Array(tokens));
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "hello rust world".to_string(),
                translation: None,
            },
            target_word: "rust".to_string(),
            metadata,
        };
        let out=filter.process(context).expect("process ok");
        let stored=out.metadata.get(UNKNOWN_WORDS_KEY).expect("unknown_words key present");
        let arr=stored.as_array().expect("unknown_words is array");
        assert_eq!(arr.len(), 2);
        assert_eq!(arr[0].as_str(), Some("rust"));
        assert_eq!(arr[1].as_str(), Some("world"));
    }
    #[test]
    fn process_without_tokens_key_writes_empty(){
        let filter=KnownWordFilter::new(vec!["hello".to_string()], 21);
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "hello".to_string(),
                translation: None,
            },
            target_word: "hello".to_string(),
            metadata: BTreeMap::new(),
        };
        let out=filter.process(context).expect("process ok");
        let stored=out.metadata.get(UNKNOWN_WORDS_KEY).expect("unknown_words key present");
        let arr=stored.as_array().expect("unknown_words is array");
        assert!(arr.is_empty());
    }
    #[test]
    fn process_preserves_sentence_and_target(){
        let filter=KnownWordFilter::default();
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "hello world".to_string(),
                translation: None,
            },
            target_word: "hello".to_string(),
            metadata: BTreeMap::new(),
        };
        let out=filter.process(context).expect("process ok");
        assert_eq!(out.sentence.sentence, "hello world");
        assert_eq!(out.target_word, "hello");
    }
    #[test]
    fn filter_is_object_safe(){
        let filter: Box<dyn SentenceProcessor>=Box::new(KnownWordFilter::default());
        assert_eq!(filter.name(), "known_word_filter");
    }
}
