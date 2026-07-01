//! ECDICT dictionary engine stub (PLAN.md §11.1, AGENTS.md §5.2).
//!
//! [`EcdictEngine`] is the [`DictionaryEngine`] backed by the bundled ECDICT
//! SQLite database (English-Chinese). This is a stub implementation:
//! [`EcdictEngine::lookup`] returns `Ok(None)` until the data file is bundled.
//!
//! The real implementation will load from
//! `app/src-tauri/resources/dictionary_data/ecdict.db` (PLAN.md §11.1) via
//! Tauri's resource path resolver, querying the ECDICT table and building a
//! [`WordEntry`] with English definitions and Chinese translations as example
//! translations. `supported_languages` reports `["en", "zh"]`.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::word::WordEntry;
use word_memorizer_core::traits::dictionary::{DictionaryEngine, LookupOptions};
/// ECDICT-backed [`DictionaryEngine`] (stub).
///
/// Construct via [`EcdictEngine::new`] or [`Default`]. Lookups return
/// `Ok(None)` until the bundled `ecdict.db` SQLite resource is wired in.
pub struct EcdictEngine;
impl EcdictEngine{
    /// Create a new ECDICT engine stub.
    pub fn new() -> Self{
        EcdictEngine
    }
}
impl Default for EcdictEngine{
    fn default() -> Self{
        EcdictEngine::new()
    }
}
impl DictionaryEngine for EcdictEngine{
    fn id(&self) -> &str{
        "ecdict"
    }
    fn lookup(&self, _term: &str, _options: &LookupOptions) -> Result<Option<WordEntry>, CoreError>{
        // TODO: load from bundled ecdict.db SQLite file
        Ok(None)
    }
    fn supported_languages(&self) -> Vec<String>{
        vec!["en".to_string(), "zh".to_string()]
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn id_is_ecdict(){
        let engine=EcdictEngine::new();
        assert_eq!(engine.id(), "ecdict");
    }
    #[test]
    fn lookup_returns_none_as_stub(){
        let engine=EcdictEngine::new();
        let opts=LookupOptions::default();
        let result=engine.lookup("hello", &opts).expect("lookup ok");
        assert!(result.is_none());
    }
    #[test]
    fn lookup_returns_none_for_any_term(){
        let engine=EcdictEngine::new();
        let opts=LookupOptions::default();
        assert!(engine.lookup("serendipity", &opts).expect("lookup ok").is_none());
        assert!(engine.lookup("你好", &opts).expect("lookup ok").is_none());
        assert!(engine.lookup("", &opts).expect("lookup ok").is_none());
    }
    #[test]
    fn supported_languages_returns_en_and_zh(){
        let engine=EcdictEngine::new();
        assert_eq!(engine.supported_languages(), vec!["en".to_string(), "zh".to_string()]);
    }
    #[test]
    fn new_returns_ecdict_engine(){
        let engine=EcdictEngine::new();
        assert_eq!(engine.id(), "ecdict");
        assert_eq!(engine.supported_languages().len(), 2);
    }
    #[test]
    fn engine_is_object_safe(){
        let engine: Box<dyn DictionaryEngine>=Box::new(EcdictEngine::new());
        assert_eq!(engine.id(), "ecdict");
    }
    fn assert_default_implemented<T: Default>(){}
    #[test]
    fn default_is_implemented(){
        assert_default_implemented::<EcdictEngine>();
    }
}
