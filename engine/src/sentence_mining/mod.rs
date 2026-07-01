//! Sentence-mining pipeline implementations (PLAN.md §4.5, §12; AGENTS.md §5.2).
//!
//! Each submodule provides a [`SentenceProcessor`](word_memorizer_core::traits::sentence_processor::SentenceProcessor)
//! strategy for the sentence-mining chain of responsibility. The default
//! pipeline assembles a tokenizer, a known-word filter, and a cloze generator;
//! plugins insert additional steps by pushing `Box<dyn SentenceProcessor>`
//! into [`Pipeline`](crate::sentence_mining::pipeline::SentenceMiningPipeline).
pub mod tokenizer;
pub use tokenizer::*;
pub mod known_words;
pub use known_words::*;
pub mod cloze_generator;
pub use cloze_generator::*;
pub mod pipeline;
pub use pipeline::*;
