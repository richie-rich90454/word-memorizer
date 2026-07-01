//! Study-mode implementations (PLAN.md §4.2, AGENTS.md §5.2).
//!
//! Each submodule defines a [`StudyMode`](word_memorizer_core::traits::study_mode::StudyMode)
//! strategy and its [`StudySession`](word_memorizer_core::traits::study_mode::StudySession)
//! handle. Shared helpers live in [`base`].
pub mod base;
pub use base::*;
pub mod classic_flashcard;
pub use classic_flashcard::*;
pub mod typed_production;
pub use typed_production::*;
pub mod listening_mc;
pub use listening_mc::*;
pub mod listening_typed;
pub use listening_typed::*;
