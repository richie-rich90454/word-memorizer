//! Morphology analyzer implementations.
//!
//! Each module provides a [`MorphologyAnalyzer`](word_memorizer_core::traits::morphology::MorphologyAnalyzer)
//! for a specific language. The default `EnglishMorphologyAnalyzer` lives in
//! [`english`]; plugins can supply analysers for other languages via
//! `Box<dyn MorphologyAnalyzer>`.
pub mod english;
pub use english::*;
