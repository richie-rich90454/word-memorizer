//! Engine crate for `word-memorizer`.
//!
//! Contains all default business-logic implementations of the traits defined
//! in `word-memorizer-core`. No traits or models are defined here; every
//! public type implements a trait from `core` and is exposed for assembly
//! into the `ServiceContainer` (AGENTS.md §5).
pub mod srs;
pub mod tts;
pub mod study_modes;
pub mod gamification;
pub mod import_export;
pub mod dictionary;
pub mod morphology;
pub mod sentence_mining;
pub mod backup;
