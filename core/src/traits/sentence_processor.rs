//! Sentence-mining processor interface (PLAN.md §12, AGENTS.md §5.2).
//!
//! [`SentenceProcessor`] is the Chain of Responsibility handler interface.
//! The sentence-mining pipeline is a `Vec<Box<dyn SentenceProcessor>>`
//! executed sequentially: each processor transforms [`SentenceContext`] and
//! passes it to the next. Default steps (splitter, tokenizer,
//! known-word filter, POS filter, dictionary validator, cloze generator)
//! live in the `engine` crate; plugins can insert additional steps.
use crate::error::CoreError;
use crate::models::word::ExampleSentence;
/// Mutable payload flowing through the sentence-mining chain.
#[derive(Debug, Clone)]
pub struct SentenceContext{
    /// The example sentence under inspection.
    pub sentence: ExampleSentence,
    /// Word the pipeline is mining a sentence for.
    pub target_word: String,
    /// Free-form per-processor metadata (cloze blanks, POS tags, …).
    pub metadata: std::collections::BTreeMap<String, serde_json::Value>,
}
/// Chain of Responsibility handler for sentence mining (AGENTS.md §5.2).
pub trait SentenceProcessor: Send+Sync{
    /// Human-readable step name (e.g. `"known_word_filter"`).
    fn name(&self) -> &str;
    /// Transform `context` and return it for the next processor.
    fn process(&self, context: SentenceContext) -> Result<SentenceContext, CoreError>;
}
#[cfg(test)]
mod tests{
    use super::*;
    struct NoOpProcessor;
    impl SentenceProcessor for NoOpProcessor{
        fn name(&self) -> &str{
            "noop"
        }
        fn process(&self, context: SentenceContext) -> Result<SentenceContext, CoreError>{
            Ok(context)
        }
    }
    fn _assert_object_safe(_: Box<dyn SentenceProcessor>){}
    #[test]
    fn no_op_processor_passes_context_through(){
        let processor=NoOpProcessor;
        let context=SentenceContext{
            sentence: ExampleSentence{
                sentence: "Hello, world!".to_string(),
                translation: None,
            },
            target_word: "hello".to_string(),
            metadata: std::collections::BTreeMap::new(),
        };
        let out=processor.process(context).expect("process ok");
        assert_eq!(out.sentence.sentence, "Hello, world!");
        assert_eq!(out.target_word, "hello");
        assert_eq!(processor.name(), "noop");
    }
}
