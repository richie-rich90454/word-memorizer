//! Core trait definitions for `word-memorizer`.
//!
//! Every business capability is exposed as a narrow, object-safe trait so
//! that the engine crate, plugins, and the DI container can swap
//! implementations via `Box<dyn Trait>` (see AGENTS.md §5).
pub mod srs_engine;
pub use srs_engine::*;
pub mod study_mode;
pub use study_mode::*;
pub mod tts;
pub use tts::*;
pub mod dictionary;
pub use dictionary::*;
pub mod import_export;
pub use import_export::*;
pub mod sentence_processor;
pub use sentence_processor::*;
pub mod gamification_rule;
pub use gamification_rule::*;
pub mod card_renderer;
pub use card_renderer::*;
pub mod morphology;
pub use morphology::*;
