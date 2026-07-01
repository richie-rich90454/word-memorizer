//! Import / export format implementations (PLAN.md §14, AGENTS.md §5.2).
//!
//! Each submodule defines a strategy implementation of
//! [`ImportFormat`](word_memorizer_core::traits::import_export::ImportFormat)
//! or [`ExportFormat`](word_memorizer_core::traits::import_export::ExportFormat).
//! The DI container collects them into `Vec<Box<dyn ImportFormat>>` /
//! `Vec<Box<dyn ExportFormat>>` registries; plugins add new formats by
//! supplying additional trait objects.
pub mod plain_text;
pub use plain_text::*;
pub mod csv;
pub use csv::*;
pub mod json_wordlist;
pub use json_wordlist::*;
pub mod anki_apkg;
pub use anki_apkg::*;
pub mod quizlet_export;
pub use quizlet_export::*;
