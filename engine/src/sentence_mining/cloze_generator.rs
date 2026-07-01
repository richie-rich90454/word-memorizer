//! Cloze generator for sentence mining (PLAN.md §4.5, §12; AGENTS.md §5.2).
//!
//! [`ClozeGenerator`] implements [`SentenceProcessor`] by replacing the
//! `target_word` inside the context's example sentence with a `___` blank
//! (case-insensitive, whole-word match) and storing both the blanked sentence
//! and a [`WordEntry`] in the context metadata. The generated `WordEntry`
//! uses the target word as `spelling` and the blanked sentence as the single
//! example, so downstream consumers can render a fill-in-the-blank card.
use std::collections::BTreeMap;
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::word::{ExampleSentence, WordEntry};
use word_memorizer_core::traits::sentence_processor::{SentenceContext, SentenceProcessor};
/// Metadata key under which [`ClozeGenerator`] stores the blanked sentence as
/// a `serde_json::Value::String`.
pub const CLOZE_KEY: &str="cloze";
/// Metadata key under which [`ClozeGenerator`] stores the generated
/// [`WordEntry`] list as a `serde_json::Value::Array` (one entry per target).
pub const WORD_ENTRIES_KEY: &str="word_entries";
/// Tag attached to every cloze-generated [`WordEntry`].
pub const CLOZE_TAG: &str="cloze";
/// Generates fill-in-the-blank (cloze) sentences for unknown words.
///
/// Construct via [`ClozeGenerator::new`] or [`Default`]. The
/// [`SentenceProcessor::process`] implementation blanks the
/// `context.target_word` inside `context.sentence.sentence`, writes the
/// blanked sentence to `context.metadata[CLOZE_KEY]`, and writes a
/// [`WordEntry`] (spelling = target word, example = blanked sentence) to
/// `context.metadata[WORD_ENTRIES_KEY]`.
pub struct ClozeGenerator;
impl ClozeGenerator{
    /// Create a new cloze generator.
    pub fn new() -> Self{
        ClozeGenerator
    }
    /// Replace every whole-word occurrence of `word` in `sentence` with `___`.
    ///
    /// Matching is case-insensitive and respects word boundaries: only
    /// maximal runs of alphanumeric characters (`char::is_alphanumeric`) are
    /// candidates for replacement. Non-matching words and all punctuation are
    /// preserved verbatim. If `word` is empty, `sentence` is returned unchanged.
    ///
    /// # Examples
    /// ```
    /// use word_memorizer_engine::sentence_mining::ClozeGenerator;
    /// let g=ClozeGenerator::new();
    /// assert_eq!(g.blank_word("Hello, world!", "hello"), "___, world!");
    /// ```
    pub fn blank_word(&self, sentence: &str, word: &str) -> String{
        if word.is_empty(){
            return sentence.to_string();
        }
        let target=word.to_lowercase();
        let mut result=String::with_capacity(sentence.len());
        let mut current=String::new();
        for c in sentence.chars(){
            if c.is_alphanumeric(){
                current.push(c);
            }
            else{
                if !current.is_empty(){
                    if current.to_lowercase()==target{
                        result.push_str("___");
                    }
                    else{
                        result.push_str(&current);
                    }
                    current.clear();
                }
                result.push(c);
            }
        }
        if !current.is_empty(){
            if current.to_lowercase()==target{
                result.push_str("___");
            }
            else{
                result.push_str(&current);
            }
        }
        result
    }
    /// Generate a single cloze [`WordEntry`] for `target_word` in `sentence`.
    ///
    /// The returned entry has `spelling = target_word`, one example whose
    /// `sentence` is the blanked form of `sentence`, and the tag `"cloze"`.
    /// Returns [`CoreError::InvalidInput`] if `target_word` is empty.
    pub fn generate_cloze(&self, sentence: &str, target_word: &str) -> Result<WordEntry, CoreError>{
        if target_word.is_empty(){
            return Err(CoreError::InvalidInput("target word must not be empty".to_string()));
        }
        let cloze=self.blank_word(sentence, target_word);
        Ok(WordEntry{
            spelling: target_word.to_string(),
            pronunciation: None,
            pos_entries: vec![],
            examples: vec![ExampleSentence{
                sentence: cloze,
                translation: None,
            }],
            synonyms: vec![],
            antonyms: vec![],
            frequency: None,
            etymology: None,
            morphology: None,
            tags: vec![CLOZE_TAG.to_string()],
            extensions: BTreeMap::new(),
        })
    }
    /// Generate a cloze [`WordEntry`] for each word in `target_words`.
    ///
    /// Each entry blanks only its own target word, leaving the others intact.
    /// Returns [`CoreError::InvalidInput`] if any target word is empty.
    pub fn generate_clozes(&self, sentence: &str, target_words: &[String]) -> Result<Vec<WordEntry>, CoreError>{
        target_words.iter().map(|w| self.generate_cloze(sentence, w)).collect()
    }
}
impl Default for ClozeGenerator{
    fn default() -> Self{
        ClozeGenerator::new()
    }
}
impl SentenceProcessor for ClozeGenerator{
    fn name(&self) -> &str{
        "cloze_generator"
    }
    fn process(&self, mut context: SentenceContext) -> Result<SentenceContext, CoreError>{
        if context.target_word.is_empty(){
            return Ok(context);
        }
        let cloze=self.blank_word(&context.sentence.sentence, &context.target_word);
        context.metadata.insert(CLOZE_KEY.to_string(), serde_json::Value::String(cloze.clone()));
        let entry=self.generate_cloze(&context.sentence.sentence, &context.target_word)?;
        let entry_json=serde_json::to_value(&entry).map_err(|e| CoreError::Serialization(e.to_string()))?;
        context.metadata.insert(WORD_ENTRIES_KEY.to_string(), serde_json::Value::Array(vec![entry_json]));
        Ok(context)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use word_memorizer_core::models::word::ExampleSentence;
    use std::collections::BTreeMap;
    #[test]
    fn name_is_cloze_generator(){
        let gen=ClozeGenerator::new();
        assert_eq!(gen.name(), "cloze_generator");
    }
    #[test]
    fn blank_word_replaces_target(){
        let gen=ClozeGenerator::new();
        let result=gen.blank_word("Hello, world!", "hello");
        assert_eq!(result, "___, world!");
    }
    #[test]
    fn blank_word_case_insensitive(){
        let gen=ClozeGenerator::new();
        let result=gen.blank_word("HELLO World hello", "hello");
        assert_eq!(result, "___ World ___");
    }
    #[test]
    fn blank_word_word_not_in_sentence(){
        let gen=ClozeGenerator::new();
        let result=gen.blank_word("Hello, world!", "rust");
        assert_eq!(result, "Hello, world!");
    }
    #[test]
    fn blank_word_empty_word_returns_sentence(){
        let gen=ClozeGenerator::new();
        let result=gen.blank_word("Hello, world!", "");
        assert_eq!(result, "Hello, world!");
    }
    #[test]
    fn blank_word_respects_word_boundaries(){
        let gen=ClozeGenerator::new();
        let result=gen.blank_word("I am wording this", "word");
        assert_eq!(result, "I am wording this");
    }
    #[test]
    fn blank_word_multiple_occurrences(){
        let gen=ClozeGenerator::new();
        let result=gen.blank_word("go and go again", "go");
        assert_eq!(result, "___ and ___ again");
    }
    #[test]
    fn generate_cloze_returns_word_entry(){
        let gen=ClozeGenerator::new();
        let entry=gen.generate_cloze("Hello, world!", "hello").expect("cloze ok");
        assert_eq!(entry.spelling, "hello");
        assert_eq!(entry.examples.len(), 1);
        assert_eq!(entry.examples[0].sentence, "___, world!");
        assert!(entry.examples[0].translation.is_none());
        assert_eq!(entry.tags, vec!["cloze".to_string()]);
        assert!(entry.pronunciation.is_none());
        assert!(entry.pos_entries.is_empty());
        assert!(entry.synonyms.is_empty());
        assert!(entry.antonyms.is_empty());
        assert!(entry.frequency.is_none());
        assert!(entry.etymology.is_none());
        assert!(entry.morphology.is_none());
        assert!(entry.extensions.is_empty());
    }
    #[test]
    fn generate_cloze_empty_target_returns_error(){
        let gen=ClozeGenerator::new();
        let result=gen.generate_cloze("Hello, world!", "");
        assert!(result.is_err());
        match result{
            Err(CoreError::InvalidInput(_))=>{}
            _=>panic!("expected InvalidInput error"),
        }
    }
    #[test]
    fn generate_clozes_multiple_words(){
        let gen=ClozeGenerator::new();
        let sentence="The quick brown fox jumps";
        let targets=vec!["quick".to_string(), "fox".to_string()];
        let entries=gen.generate_clozes(sentence, &targets).expect("clozes ok");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].spelling, "quick");
        assert_eq!(entries[0].examples[0].sentence, "The ___ brown fox jumps");
        assert_eq!(entries[1].spelling, "fox");
        assert_eq!(entries[1].examples[0].sentence, "The quick brown ___ jumps");
    }
    #[test]
    fn generate_clozes_empty_list_returns_empty(){
        let gen=ClozeGenerator::new();
        let entries=gen.generate_clozes("Hello", &[]).expect("clozes ok");
        assert!(entries.is_empty());
    }
    #[test]
    fn generate_clozes_propagates_error_on_empty_word(){
        let gen=ClozeGenerator::new();
        let targets=vec!["hello".to_string(), "".to_string()];
        let result=gen.generate_clozes("Hello, world!", &targets);
        assert!(result.is_err());
    }
    #[test]
    fn default_impl_exists(){
        let _: ClozeGenerator=ClozeGenerator::new();
        let _: ClozeGenerator=ClozeGenerator;
    }
    #[test]
    fn process_stores_cloze_in_metadata(){
        let gen=ClozeGenerator::new();
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "Hello, world!".to_string(),
                translation: None,
            },
            target_word: "hello".to_string(),
            metadata: BTreeMap::new(),
        };
        let out=gen.process(context).expect("process ok");
        let cloze=out.metadata.get(CLOZE_KEY).expect("cloze key present");
        assert_eq!(cloze.as_str(), Some("___, world!"));
    }
    #[test]
    fn process_stores_word_entry_in_metadata(){
        let gen=ClozeGenerator::new();
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "Hello, world!".to_string(),
                translation: None,
            },
            target_word: "hello".to_string(),
            metadata: BTreeMap::new(),
        };
        let out=gen.process(context).expect("process ok");
        let entries=out.metadata.get(WORD_ENTRIES_KEY).expect("word_entries key present");
        let arr=entries.as_array().expect("word_entries is array");
        assert_eq!(arr.len(), 1);
        let entry: WordEntry=serde_json::from_value(arr[0].clone()).expect("deserialize entry");
        assert_eq!(entry.spelling, "hello");
        assert_eq!(entry.examples[0].sentence, "___, world!");
    }
    #[test]
    fn process_empty_target_word_passes_through(){
        let gen=ClozeGenerator::new();
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "Hello, world!".to_string(),
                translation: None,
            },
            target_word: "".to_string(),
            metadata: BTreeMap::new(),
        };
        let out=gen.process(context).expect("process ok");
        assert!(!out.metadata.contains_key(CLOZE_KEY));
        assert!(!out.metadata.contains_key(WORD_ENTRIES_KEY));
    }
    #[test]
    fn process_preserves_sentence_and_target(){
        let gen=ClozeGenerator::new();
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "Hello, world!".to_string(),
                translation: None,
            },
            target_word: "hello".to_string(),
            metadata: BTreeMap::new(),
        };
        let out=gen.process(context).expect("process ok");
        assert_eq!(out.sentence.sentence, "Hello, world!");
        assert_eq!(out.target_word, "hello");
    }
    #[test]
    fn generator_is_object_safe(){
        let gen: Box<dyn SentenceProcessor>=Box::new(ClozeGenerator::new());
        assert_eq!(gen.name(), "cloze_generator");
    }
}
