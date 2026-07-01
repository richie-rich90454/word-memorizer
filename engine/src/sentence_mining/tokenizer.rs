//! Simple whitespace/punctuation tokenizer for sentence mining (PLAN.md §4.5, AGENTS.md §5.2).
//!
//! [`SimpleTokenizer`] implements [`SentenceProcessor`] by splitting the input
//! sentence on whitespace and ASCII punctuation, lowercasing each token, and
//! storing the resulting token list in the context `metadata` under the key
//! [`TOKENS_KEY`]. It is the default first step of the sentence-mining pipeline.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::traits::sentence_processor::{SentenceContext, SentenceProcessor};
/// Metadata key under which [`SimpleTokenizer`] stores its token list as a
/// `serde_json::Value::Array` of `Value::String`.
pub const TOKENS_KEY: &str="tokens";
/// Default sentence-mining tokenizer.
///
/// Splits text on whitespace and ASCII punctuation, lowercases tokens, and
/// drops empty fragments. Construct via [`SimpleTokenizer::new`] or
/// [`Default`]. When used as a [`SentenceProcessor`], the token list is written
/// to `context.metadata[TOKENS_KEY]` so downstream processors (known-word
/// filter, cloze generator) can consume it.
pub struct SimpleTokenizer;
impl SimpleTokenizer{
    /// Create a new tokenizer.
    pub fn new() -> Self{
        SimpleTokenizer
    }
    /// Tokenize `text` into lowercased, non-empty, punctuation-free tokens.
    ///
    /// Splits on any character that is whitespace (`char::is_whitespace`) or
    /// ASCII punctuation (`char::is_ascii_punctuation`), lowercases each
    /// fragment, and discards empties. The order of tokens matches their order
    /// in the input. Non-ASCII alphabetic characters are preserved within
    /// tokens; only ASCII punctuation acts as a separator.
    ///
    /// # Examples
    /// ```
    /// use word_memorizer_engine::sentence_mining::SimpleTokenizer;
    /// let t=SimpleTokenizer::new();
    /// assert_eq!(t.tokenize("Hello, world!"), vec!["hello".to_string(), "world".to_string()]);
    /// ```
    pub fn tokenize(&self, text: &str) -> Vec<String>{
        text.split(|c: char| c.is_whitespace() || c.is_ascii_punctuation())
            .map(|s| s.to_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    }
}
impl Default for SimpleTokenizer{
    fn default() -> Self{
        SimpleTokenizer::new()
    }
}
impl SentenceProcessor for SimpleTokenizer{
    fn name(&self) -> &str{
        "simple_tokenizer"
    }
    fn process(&self, mut context: SentenceContext) -> Result<SentenceContext, CoreError>{
        let tokens=self.tokenize(&context.sentence.sentence);
        let arr: Vec<serde_json::Value>=tokens.into_iter().map(serde_json::Value::String).collect();
        context.metadata.insert(TOKENS_KEY.to_string(), serde_json::Value::Array(arr));
        Ok(context)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use word_memorizer_core::models::word::ExampleSentence;
    use std::collections::BTreeMap;
    #[test]
    fn name_is_simple_tokenizer(){
        let tokenizer=SimpleTokenizer::new();
        assert_eq!(tokenizer.name(), "simple_tokenizer");
    }
    #[test]
    fn tokenize_basic_sentence(){
        let tokenizer=SimpleTokenizer::new();
        let tokens=tokenizer.tokenize("Hello, world!");
        assert_eq!(tokens, vec!["hello".to_string(), "world".to_string()]);
    }
    #[test]
    fn tokenize_handles_punctuation(){
        let tokenizer=SimpleTokenizer::new();
        let tokens=tokenizer.tokenize("well; known: a,b.c? d! e;f");
        assert_eq!(
            tokens,
            vec![
                "well".to_string(),
                "known".to_string(),
                "a".to_string(),
                "b".to_string(),
                "c".to_string(),
                "d".to_string(),
                "e".to_string(),
                "f".to_string(),
            ]
        );
    }
    #[test]
    fn tokenize_empty_string_returns_empty(){
        let tokenizer=SimpleTokenizer::new();
        let tokens=tokenizer.tokenize("");
        assert!(tokens.is_empty());
    }
    #[test]
    fn tokenize_only_punctuation_returns_empty(){
        let tokenizer=SimpleTokenizer::new();
        let tokens=tokenizer.tokenize("...,,,;;!!");
        assert!(tokens.is_empty());
    }
    #[test]
    fn tokenize_lowercases_mixed_case(){
        let tokenizer=SimpleTokenizer::new();
        let tokens=tokenizer.tokenize("HeLLo WORLd");
        assert_eq!(tokens, vec!["hello".to_string(), "world".to_string()]);
    }
    #[test]
    fn tokenize_preserves_non_ascii_letters(){
        let tokenizer=SimpleTokenizer::new();
        let tokens=tokenizer.tokenize("café naïve");
        assert_eq!(tokens, vec!["café".to_string(), "naïve".to_string()]);
    }
    #[test]
    fn tokenize_multiple_spaces(){
        let tokenizer=SimpleTokenizer::new();
        let tokens=tokenizer.tokenize("  hello   world  ");
        assert_eq!(tokens, vec!["hello".to_string(), "world".to_string()]);
    }
    #[test]
    fn default_equals_new(){
        let a=SimpleTokenizer::new();
        let b=SimpleTokenizer;
        assert_eq!(a.tokenize("Hi"), b.tokenize("Hi"));
    }
    #[test]
    fn process_stores_tokens_in_metadata(){
        let tokenizer=SimpleTokenizer::new();
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "Hello, world!".to_string(),
                translation: None,
            },
            target_word: "hello".to_string(),
            metadata: BTreeMap::new(),
        };
        let out=tokenizer.process(context).expect("process ok");
        let stored=out.metadata.get(TOKENS_KEY).expect("tokens key present");
        let arr=stored.as_array().expect("tokens is array");
        assert_eq!(arr.len(), 2);
        assert_eq!(arr[0].as_str(), Some("hello"));
        assert_eq!(arr[1].as_str(), Some("world"));
    }
    #[test]
    fn process_preserves_sentence_and_target(){
        let tokenizer=SimpleTokenizer::new();
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "Hello, world!".to_string(),
                translation: None,
            },
            target_word: "hello".to_string(),
            metadata: BTreeMap::new(),
        };
        let out=tokenizer.process(context).expect("process ok");
        assert_eq!(out.sentence.sentence, "Hello, world!");
        assert_eq!(out.target_word, "hello");
    }
    #[test]
    fn process_on_empty_sentence(){
        let tokenizer=SimpleTokenizer::new();
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "".to_string(),
                translation: None,
            },
            target_word: "".to_string(),
            metadata: BTreeMap::new(),
        };
        let out=tokenizer.process(context).expect("process ok");
        let stored=out.metadata.get(TOKENS_KEY).expect("tokens key present");
        let arr=stored.as_array().expect("tokens is array");
        assert!(arr.is_empty());
    }
    #[test]
    fn tokenizer_is_object_safe(){
        let tokenizer: Box<dyn SentenceProcessor>=Box::new(SimpleTokenizer::new());
        assert_eq!(tokenizer.name(), "simple_tokenizer");
    }
}
