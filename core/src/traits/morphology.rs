//! Morphology analysis interface (PLAN.md §12, AGENTS.md §5.2).
//!
//! [`MorphologyAnalyzer`] is the strategy interface that decomposes a term
//! into its morphological parts (prefix/root/suffix/components). The default
//! `EnglishMorphologyAnalyzer` lives in the `engine` crate; plugins can
//! supply analysers for other languages via `Box<dyn MorphologyAnalyzer>`.
use crate::error::CoreError;
use crate::models::word::WordMorphology;
/// Strategy interface for morphological decomposition of a term.
pub trait MorphologyAnalyzer: Send+Sync{
    /// Stable analyser identifier (e.g. `"english"`, `"hanzi"`).
    fn id(&self) -> &str;
    /// Decompose `term` into its morphological parts.
    fn analyze(&self, term: &str) -> Result<WordMorphology, CoreError>;
    /// BCP-47 language tags this analyser supports (e.g. `["en-US"]`).
    fn supported_languages(&self) -> Vec<String>;
}
#[cfg(test)]
mod tests{
    use super::*;
    struct EmptyMorphologyAnalyzer;
    impl MorphologyAnalyzer for EmptyMorphologyAnalyzer{
        fn id(&self) -> &str{
            "empty_morphology"
        }
        fn analyze(&self, _term: &str) -> Result<WordMorphology, CoreError>{
            Ok(WordMorphology::default())
        }
        fn supported_languages(&self) -> Vec<String>{
            vec!["en-US".to_string()]
        }
    }
    fn _assert_object_safe(_: Box<dyn MorphologyAnalyzer>){}
    #[test]
    fn empty_morphology_analyzer_returns_default(){
        let analyzer=EmptyMorphologyAnalyzer;
        let morph=analyzer.analyze("unhappiness").expect("analyze ok");
        assert!(morph.prefix.is_none());
        assert!(morph.root.is_none());
        assert!(morph.suffix.is_none());
        assert!(morph.components.is_empty());
        assert_eq!(analyzer.id(), "empty_morphology");
        assert_eq!(analyzer.supported_languages(), vec!["en-US".to_string()]);
    }
}
