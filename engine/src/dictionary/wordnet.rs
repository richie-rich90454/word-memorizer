//! WordNet dictionary engine stub (PLAN.md §11.1, AGENTS.md §5.2).
//!
//! [`WordNetEngine`] is the [`DictionaryEngine`] backed by the bundled WordNet
//! SQLite database. This is a stub implementation: [`WordNetEngine::lookup`]
//! returns `Ok(None)` until the data file is bundled.
//!
//! The real implementation will load from
//! `app/src-tauri/resources/dictionary_data/wordnet.db` (PLAN.md §11.1) via
//! Tauri's resource path resolver, querying the WordNet synsets table and
//! building a [`WordEntry`] with part-of-speech entries, definitions, and
//! example sentences.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::word::WordEntry;
use word_memorizer_core::traits::dictionary::{DictionaryEngine, LookupOptions};
/// WordNet-backed [`DictionaryEngine`] (stub).
///
/// Construct via [`WordNetEngine::new`] or [`Default`]. Lookups return
/// `Ok(None)` until the bundled `wordnet.db` SQLite resource is wired in.
pub struct WordNetEngine;
impl WordNetEngine{
    /// Create a new WordNet engine stub.
    pub fn new() -> Self{
        WordNetEngine
    }
}
impl Default for WordNetEngine{
    fn default() -> Self{
        WordNetEngine::new()
    }
}
impl DictionaryEngine for WordNetEngine{
    fn id(&self) -> &str{
        "wordnet"
    }
    fn lookup(&self, _term: &str, _options: &LookupOptions) -> Result<Option<WordEntry>, CoreError>{
        // TODO: load from bundled wordnet.db SQLite file
        Ok(None)
    }
    fn supported_languages(&self) -> Vec<String>{
        vec!["en".to_string()]
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn id_is_wordnet(){
        let engine=WordNetEngine::new();
        assert_eq!(engine.id(), "wordnet");
    }
    #[test]
    fn lookup_returns_none_as_stub(){
        let engine=WordNetEngine::new();
        let opts=LookupOptions::default();
        let result=engine.lookup("hello", &opts).expect("lookup ok");
        assert!(result.is_none());
    }
    #[test]
    fn lookup_returns_none_for_any_term(){
        let engine=WordNetEngine::new();
        let opts=LookupOptions::default();
        assert!(engine.lookup("serendipity", &opts).expect("lookup ok").is_none());
        assert!(engine.lookup("", &opts).expect("lookup ok").is_none());
    }
    #[test]
    fn supported_languages_returns_en_only(){
        let engine=WordNetEngine::new();
        assert_eq!(engine.supported_languages(), vec!["en".to_string()]);
    }
    #[test]
    fn new_returns_wordnet_engine(){
        let engine=WordNetEngine::new();
        assert_eq!(engine.id(), "wordnet");
        assert_eq!(engine.supported_languages(), vec!["en".to_string()]);
    }
    #[test]
    fn engine_is_object_safe(){
        let engine: Box<dyn DictionaryEngine>=Box::new(WordNetEngine::new());
        assert_eq!(engine.id(), "wordnet");
    }
    fn assert_default_implemented<T: Default>(){}
    #[test]
    fn default_is_implemented(){
        assert_default_implemented::<WordNetEngine>();
    }
}
