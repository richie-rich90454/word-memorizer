//! CC-CEDICT dictionary engine stub (PLAN.md §11.1, AGENTS.md §5.2).
//!
//! [`CcedictEngine`] is the [`DictionaryEngine`] backed by the bundled
//! CC-CEDICT data (Chinese-English). This is a stub implementation:
//! [`CcedictEngine::lookup`] returns `Ok(None)` until the data file is
//! bundled.
//!
//! The real implementation will load from
//! `app/src-tauri/resources/dictionary_data/cc_cedict.db` (PLAN.md §11.1) via
//! Tauri's resource path resolver, parsing CC-CEDICT entries (traditional and
//! simplified hanzi, pinyin, and English glosses) into a [`WordEntry`].
//! `supported_languages` reports `["zh", "en"]`.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::word::WordEntry;
use word_memorizer_core::traits::dictionary::{DictionaryEngine, LookupOptions};
/// CC-CEDICT-backed [`DictionaryEngine`] (stub).
///
/// Construct via [`CcedictEngine::new`] or [`Default`]. Lookups return
/// `Ok(None)` until the bundled `cc_cedict.db` resource is wired in.
pub struct CcedictEngine;
impl CcedictEngine{
    /// Create a new CC-CEDICT engine stub.
    pub fn new() -> Self{
        CcedictEngine
    }
}
impl Default for CcedictEngine{
    fn default() -> Self{
        CcedictEngine::new()
    }
}
impl DictionaryEngine for CcedictEngine{
    fn id(&self) -> &str{
        "cc_cedict"
    }
    fn lookup(&self, _term: &str, _options: &LookupOptions) -> Result<Option<WordEntry>, CoreError>{
        // TODO: load from bundled CC-CEDICT data file
        Ok(None)
    }
    fn supported_languages(&self) -> Vec<String>{
        vec!["zh".to_string(), "en".to_string()]
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn id_is_cc_cedict(){
        let engine=CcedictEngine::new();
        assert_eq!(engine.id(), "cc_cedict");
    }
    #[test]
    fn lookup_returns_none_as_stub(){
        let engine=CcedictEngine::new();
        let opts=LookupOptions::default();
        let result=engine.lookup("hello", &opts).expect("lookup ok");
        assert!(result.is_none());
    }
    #[test]
    fn lookup_returns_none_for_any_term(){
        let engine=CcedictEngine::new();
        let opts=LookupOptions::default();
        assert!(engine.lookup("你好", &opts).expect("lookup ok").is_none());
        assert!(engine.lookup("serendipity", &opts).expect("lookup ok").is_none());
        assert!(engine.lookup("", &opts).expect("lookup ok").is_none());
    }
    #[test]
    fn supported_languages_returns_zh_and_en(){
        let engine=CcedictEngine::new();
        assert_eq!(engine.supported_languages(), vec!["zh".to_string(), "en".to_string()]);
    }
    #[test]
    fn new_returns_ccedict_engine(){
        let engine=CcedictEngine::new();
        assert_eq!(engine.id(), "cc_cedict");
        assert_eq!(engine.supported_languages().len(), 2);
    }
    #[test]
    fn engine_is_object_safe(){
        let engine: Box<dyn DictionaryEngine>=Box::new(CcedictEngine::new());
        assert_eq!(engine.id(), "cc_cedict");
    }
    fn assert_default_implemented<T: Default>(){}
    #[test]
    fn default_is_implemented(){
        assert_default_implemented::<CcedictEngine>();
    }
}
