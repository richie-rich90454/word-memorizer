//! Dictionary lookup interfaces (PLAN.md §11, AGENTS.md §5.2).
//!
//! [`DictionaryEngine`] is the strategy interface for a single source
//! (WordNet, ECDICT, CC‑CEDICT, …). [`DictionaryService`] is the composite
//! interface that aggregates results from multiple engines
//! (AGENTS.md §5.2 Composite). Both are object-safe so the DI container can
//! hold `Vec<Box<dyn DictionaryEngine>>` and a single
//! `Box<dyn DictionaryService>`.
use crate::error::CoreError;
use crate::models::word::WordEntry;
/// Tweakables for a single lookup call.
#[derive(Debug, Clone)]
pub struct LookupOptions{
    /// Whether engines should populate [`WordEntry::examples`].
    pub include_examples: bool,
    /// Maximum number of definitions to return per part of speech.
    pub max_definitions: usize,
}
impl Default for LookupOptions{
    fn default() -> Self{
        LookupOptions{ include_examples: true, max_definitions: 10 }
    }
}
/// Strategy interface for a single dictionary source.
pub trait DictionaryEngine: Send+Sync{
    /// Stable engine identifier (e.g. `"wordnet"`, `"ecdict"`).
    fn id(&self) -> &str;
    /// Look up `term`, returning `None` if this source has no entry.
    fn lookup(&self, term: &str, options: &LookupOptions) -> Result<Option<WordEntry>, CoreError>;
    /// BCP-47 language tags this engine can serve (e.g. `["en-US"]`).
    fn supported_languages(&self) -> Vec<String>;
}
/// Composite interface aggregating results from multiple [`DictionaryEngine`]s.
pub trait DictionaryService: Send+Sync{
    /// Look up `term` across every registered engine, merging entries.
    fn lookup_all(&self, term: &str, options: &LookupOptions) -> Result<Vec<WordEntry>, CoreError>;
    /// Identifiers of every underlying engine.
    fn list_engines(&self) -> Vec<String>;
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::models::word::{Definition, PosEntry, PartOfSpeech};
    use std::collections::BTreeMap;
    fn sample_entry(spelling: &str) -> WordEntry{
        WordEntry{
            spelling: spelling.to_string(),
            pronunciation: None,
            pos_entries: vec![PosEntry{
                pos: PartOfSpeech::Interjection,
                definitions: vec![Definition{
                    text: "greeting".to_string(),
                    example: None,
                    synonyms: vec![],
                    source: Some("dummy".to_string()),
                }],
            }],
            examples: vec![],
            synonyms: vec![],
            antonyms: vec![],
            frequency: None,
            etymology: None,
            morphology: None,
            tags: vec![],
            extensions: BTreeMap::new(),
        }
    }
    struct DummyDictionaryEngine;
    impl DictionaryEngine for DummyDictionaryEngine{
        fn id(&self) -> &str{
            "dummy_dict"
        }
        fn lookup(&self, term: &str, _options: &LookupOptions) -> Result<Option<WordEntry>, CoreError>{
            if term=="hello"{
                Ok(Some(sample_entry(term)))
            }
            else{
                Ok(None)
            }
        }
        fn supported_languages(&self) -> Vec<String>{
            vec!["en-US".to_string()]
        }
    }
    struct DummyDictionaryService{
        engines: Vec<Box<dyn DictionaryEngine>>,
    }
    impl DictionaryService for DummyDictionaryService{
        fn lookup_all(&self, term: &str, options: &LookupOptions) -> Result<Vec<WordEntry>, CoreError>{
            let mut entries=Vec::new();
            for engine in &self.engines{
                if let Some(entry)=engine.lookup(term, options)?{
                    entries.push(entry);
                }
            }
            Ok(entries)
        }
        fn list_engines(&self) -> Vec<String>{
            self.engines.iter().map(|e| e.id().to_string()).collect()
        }
    }
    fn _assert_engine_object_safe(_: Box<dyn DictionaryEngine>){}
    fn _assert_service_object_safe(_: Box<dyn DictionaryService>){}
    #[test]
    fn dummy_dictionary_engine_lookup_hits_and_misses(){
        let engine=DummyDictionaryEngine;
        let opts=LookupOptions::default();
        assert!(engine.lookup("hello", &opts).expect("lookup ok").is_some());
        assert!(engine.lookup("missing", &opts).expect("lookup ok").is_none());
        assert_eq!(engine.supported_languages(), vec!["en-US".to_string()]);
    }
    #[test]
    fn dummy_dictionary_service_aggregates_engines(){
        let service=DummyDictionaryService{
            engines: vec![Box::new(DummyDictionaryEngine)],
        };
        let opts=LookupOptions::default();
        let entries=service.lookup_all("hello", &opts).expect("lookup_all ok");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].spelling, "hello");
        assert_eq!(service.list_engines(), vec!["dummy_dict".to_string()]);
    }
    #[test]
    fn lookup_options_default_is_sensible(){
        let opts=LookupOptions::default();
        assert!(opts.include_examples);
        assert_eq!(opts.max_definitions, 10);
    }
}
