//! Composite dictionary aggregator (PLAN.md §4.3, §11; AGENTS.md §5.2 Composite).
//!
//! [`CompositeDictionary`] implements [`DictionaryService`] by delegating to a
//! `Vec<Box<dyn DictionaryEngine>>`. Each [`DictionaryService::lookup_all`]
//! call queries every registered engine, then merges entries that share the
//! same spelling (case-insensitive): part-of-speech entries are concatenated,
//! examples and synonym/antonym/tag lists are unioned and deduplicated. The
//! first non-`None` frequency, etymology, and morphology win.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::word::{ExampleSentence, WordEntry};
use word_memorizer_core::traits::dictionary::{DictionaryEngine, DictionaryService, LookupOptions};
/// Composite dictionary aggregating multiple [`DictionaryEngine`] sources.
///
/// Implements the Composite pattern (AGENTS.md §5.2): it owns a
/// `Vec<Box<dyn DictionaryEngine>>` and delegates [`DictionaryService`]
/// operations across all of them, merging results that share a spelling.
pub struct CompositeDictionary{
    engines: Vec<Box<dyn DictionaryEngine>>,
}
impl CompositeDictionary{
    /// Create an empty composite with no child engines.
    pub fn new() -> Self{
        CompositeDictionary{ engines: vec![] }
    }
    /// Builder-style constructor that seeds the composite with one engine.
    pub fn with_engine(engine: Box<dyn DictionaryEngine>) -> Self{
        CompositeDictionary{ engines: vec![engine] }
    }
    /// Append a child [`DictionaryEngine`] to the composite (plugin extension point).
    pub fn add_engine(&mut self, engine: Box<dyn DictionaryEngine>){
        self.engines.push(engine);
    }
    /// Number of child engines currently registered.
    pub fn engine_count(&self) -> usize{
        self.engines.len()
    }
    /// Merge [`WordEntry`]s that share a spelling (case-insensitive).
    ///
    /// Entries are grouped by lowercased `spelling`, preserving first-seen
    /// order. Within a group:
    /// - `pos_entries` are concatenated.
    /// - `examples` are concatenated and deduplicated (by equality).
    /// - `synonyms`/`antonyms`/`tags` are unioned and deduplicated.
    /// - The first non-`None` `frequency`, `etymology`, and `morphology` win.
    pub fn merge_word_entries(entries: Vec<WordEntry>) -> Vec<WordEntry>{
        let mut merged: Vec<WordEntry>=vec![];
        for entry in entries{
            let key=entry.spelling.to_lowercase();
            let existing=merged.iter_mut().find(|e| e.spelling.to_lowercase()==key);
            match existing{
                Some(target)=>{
                    merge_into(target, entry);
                }
                None=>{
                    merged.push(entry);
                }
            }
        }
        merged
    }
}
impl Default for CompositeDictionary{
    fn default() -> Self{
        CompositeDictionary::new()
    }
}
impl DictionaryService for CompositeDictionary{
    fn lookup_all(&self, term: &str, options: &LookupOptions) -> Result<Vec<WordEntry>, CoreError>{
        let mut entries=vec![];
        for engine in &self.engines{
            if let Some(entry)=engine.lookup(term, options)?{
                entries.push(entry);
            }
        }
        Ok(Self::merge_word_entries(entries))
    }
    fn list_engines(&self) -> Vec<String>{
        self.engines.iter().map(|e| e.id().to_string()).collect()
    }
}
/// Fold `source` into `target`, concatenating and deduplicating list fields.
fn merge_into(target: &mut WordEntry, source: WordEntry){
    target.pos_entries.extend(source.pos_entries);
    extend_unique_examples(&mut target.examples, source.examples);
    extend_unique(&mut target.synonyms, source.synonyms);
    extend_unique(&mut target.antonyms, source.antonyms);
    extend_unique(&mut target.tags, source.tags);
    if target.frequency.is_none(){
        target.frequency=source.frequency;
    }
    if target.etymology.is_none(){
        target.etymology=source.etymology;
    }
    if target.morphology.is_none(){
        target.morphology=source.morphology;
    }
}
/// Extend `target` with `source` items, skipping duplicates (order-preserving).
fn extend_unique(target: &mut Vec<String>, source: Vec<String>){
    for item in source{
        if !target.contains(&item){
            target.push(item);
        }
    }
}
/// Extend `target` examples with `source` items, skipping duplicates.
fn extend_unique_examples(target: &mut Vec<ExampleSentence>, source: Vec<ExampleSentence>){
    for item in source{
        if !target.contains(&item){
            target.push(item);
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use word_memorizer_core::models::word::{Definition, PartOfSpeech, PosEntry, WordMorphology};
    use std::collections::BTreeMap;
    fn make_entry(spelling: &str, pos: PartOfSpeech, def_text: &str) -> WordEntry{
        WordEntry{
            spelling: spelling.to_string(),
            pronunciation: None,
            pos_entries: vec![PosEntry{
                pos,
                definitions: vec![Definition{
                    text: def_text.to_string(),
                    example: None,
                    synonyms: vec![],
                    source: None,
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
    struct DummyEngine{
        id: &'static str,
        entry: Option<WordEntry>,
    }
    impl DummyEngine{
        fn new(id: &'static str, entry: WordEntry) -> Self{
            DummyEngine{ id, entry: Some(entry) }
        }
        fn missing(id: &'static str) -> Self{
            DummyEngine{ id, entry: None }
        }
    }
    impl DictionaryEngine for DummyEngine{
        fn id(&self) -> &str{
            self.id
        }
        fn lookup(&self, term: &str, _options: &LookupOptions) -> Result<Option<WordEntry>, CoreError>{
            match &self.entry{
                Some(entry) if entry.spelling.eq_ignore_ascii_case(term)=>{
                    Ok(Some(entry.clone()))
                }
                _=>Ok(None),
            }
        }
        fn supported_languages(&self) -> Vec<String>{
            vec!["en".to_string()]
        }
    }
    #[test]
    fn empty_composite_returns_no_entries(){
        let composite=CompositeDictionary::new();
        let opts=LookupOptions::default();
        let entries=composite.lookup_all("hello", &opts).expect("lookup_all ok");
        assert!(entries.is_empty());
        assert_eq!(composite.engine_count(), 0);
        assert!(composite.list_engines().is_empty());
    }
    #[test]
    fn single_engine_returns_matching_entry(){
        let entry=make_entry("hello", PartOfSpeech::Interjection, "greeting");
        let composite=CompositeDictionary::with_engine(Box::new(DummyEngine::new("dummy", entry)));
        let opts=LookupOptions::default();
        let entries=composite.lookup_all("hello", &opts).expect("lookup_all ok");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].spelling, "hello");
        assert_eq!(composite.engine_count(), 1);
    }
    #[test]
    fn single_engine_misses_unknown_term(){
        let entry=make_entry("hello", PartOfSpeech::Interjection, "greeting");
        let composite=CompositeDictionary::with_engine(Box::new(DummyEngine::new("dummy", entry)));
        let opts=LookupOptions::default();
        let entries=composite.lookup_all("missing", &opts).expect("lookup_all ok");
        assert!(entries.is_empty());
    }
    #[test]
    fn multiple_engines_aggregate_distinct_words(){
        let hello=make_entry("hello", PartOfSpeech::Interjection, "greeting");
        let world=make_entry("world", PartOfSpeech::Noun, "the earth");
        let mut composite=CompositeDictionary::new();
        composite.add_engine(Box::new(DummyEngine::new("a", hello)));
        composite.add_engine(Box::new(DummyEngine::new("b", world)));
        let opts=LookupOptions::default();
        let hello_entries=composite.lookup_all("hello", &opts).expect("lookup_all ok");
        assert_eq!(hello_entries.len(), 1);
        assert_eq!(hello_entries[0].spelling, "hello");
        let world_entries=composite.lookup_all("world", &opts).expect("lookup_all ok");
        assert_eq!(world_entries.len(), 1);
        assert_eq!(world_entries[0].spelling, "world");
        assert_eq!(composite.engine_count(), 2);
    }
    #[test]
    fn multiple_engines_same_word_merge_pos_entries(){
        let mut first=make_entry("run", PartOfSpeech::Verb, "to move quickly");
        let mut second=make_entry("run", PartOfSpeech::Noun, "an act of running");
        first.synonyms=vec!["sprint".to_string()];
        second.synonyms=vec!["jog".to_string()];
        let mut composite=CompositeDictionary::new();
        composite.add_engine(Box::new(DummyEngine::new("a", first)));
        composite.add_engine(Box::new(DummyEngine::new("b", second)));
        let opts=LookupOptions::default();
        let entries=composite.lookup_all("run", &opts).expect("lookup_all ok");
        assert_eq!(entries.len(), 1);
        let merged=&entries[0];
        assert_eq!(merged.spelling, "run");
        assert_eq!(merged.pos_entries.len(), 2);
        assert_eq!(merged.pos_entries[0].pos, PartOfSpeech::Verb);
        assert_eq!(merged.pos_entries[1].pos, PartOfSpeech::Noun);
        assert_eq!(merged.synonyms.len(), 2);
    }
    #[test]
    fn merge_word_entries_dedupes_by_spelling_case_insensitive(){
        let first=make_entry("Hello", PartOfSpeech::Interjection, "greeting");
        let second=make_entry("hello", PartOfSpeech::Noun, "a greeting instance");
        let merged=CompositeDictionary::merge_word_entries(vec![first, second]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].pos_entries.len(), 2);
    }
    #[test]
    fn merge_word_entries_preserves_first_spelling(){
        let first=make_entry("Hello", PartOfSpeech::Interjection, "greeting");
        let second=make_entry("hello", PartOfSpeech::Noun, "a greeting instance");
        let merged=CompositeDictionary::merge_word_entries(vec![first, second]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].spelling, "Hello");
    }
    #[test]
    fn merge_word_entries_dedupes_examples(){
        let mut first=make_entry("hi", PartOfSpeech::Interjection, "greeting");
        first.examples.push(ExampleSentence{
            sentence: "Hi there!".to_string(),
            translation: None,
        });
        let mut second=make_entry("hi", PartOfSpeech::Noun, "a greeting");
        second.examples.push(ExampleSentence{
            sentence: "Hi there!".to_string(),
            translation: None,
        });
        second.examples.push(ExampleSentence{
            sentence: "Say hi.".to_string(),
            translation: None,
        });
        let merged=CompositeDictionary::merge_word_entries(vec![first, second]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].examples.len(), 2);
    }
    #[test]
    fn merge_word_entries_dedupes_synonyms_and_antonyms(){
        let mut first=make_entry("big", PartOfSpeech::Adjective, "large");
        first.synonyms=vec!["large".to_string(), "huge".to_string()];
        first.antonyms=vec!["small".to_string()];
        let mut second=make_entry("big", PartOfSpeech::Adjective, "of great size");
        second.synonyms=vec!["huge".to_string(), "vast".to_string()];
        second.antonyms=vec!["small".to_string(), "tiny".to_string()];
        let merged=CompositeDictionary::merge_word_entries(vec![first, second]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].synonyms, vec!["large".to_string(), "huge".to_string(), "vast".to_string()]);
        assert_eq!(merged[0].antonyms, vec!["small".to_string(), "tiny".to_string()]);
    }
    #[test]
    fn merge_word_entries_dedupes_tags(){
        let mut first=make_entry("hi", PartOfSpeech::Interjection, "greeting");
        first.tags=vec!["common".to_string(), "informal".to_string()];
        let mut second=make_entry("hi", PartOfSpeech::Noun, "a greeting");
        second.tags=vec!["informal".to_string(), "spoken".to_string()];
        let merged=CompositeDictionary::merge_word_entries(vec![first, second]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].tags, vec!["common".to_string(), "informal".to_string(), "spoken".to_string()]);
    }
    #[test]
    fn merge_word_entries_keeps_first_non_none_frequency(){
        let mut first=make_entry("run", PartOfSpeech::Verb, "to move");
        first.frequency=None;
        let mut second=make_entry("run", PartOfSpeech::Noun, "an act of running");
        second.frequency=Some(5.5);
        let merged=CompositeDictionary::merge_word_entries(vec![first, second]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].frequency, Some(5.5));
    }
    #[test]
    fn merge_word_entries_keeps_first_frequency_when_present(){
        let mut first=make_entry("run", PartOfSpeech::Verb, "to move");
        first.frequency=Some(4.0);
        let mut second=make_entry("run", PartOfSpeech::Noun, "an act of running");
        second.frequency=Some(5.5);
        let merged=CompositeDictionary::merge_word_entries(vec![first, second]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].frequency, Some(4.0));
    }
    #[test]
    fn merge_word_entries_keeps_first_non_none_etymology_and_morphology(){
        let mut first=make_entry("unhappy", PartOfSpeech::Adjective, "sad");
        first.etymology=None;
        first.morphology=None;
        let mut second=make_entry("unhappy", PartOfSpeech::Adjective, "not happy");
        second.etymology=Some("un- + happy".to_string());
        second.morphology=Some(WordMorphology{
            prefix: Some("un".to_string()),
            root: Some("happy".to_string()),
            suffix: None,
            components: vec![],
        });
        let merged=CompositeDictionary::merge_word_entries(vec![first, second]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].etymology, Some("un- + happy".to_string()));
        assert!(merged[0].morphology.is_some());
    }
    #[test]
    fn merge_word_entries_empty_input_returns_empty(){
        let merged=CompositeDictionary::merge_word_entries(vec![]);
        assert!(merged.is_empty());
    }
    #[test]
    fn merge_word_entries_distinct_words_kept_separate(){
        let first=make_entry("hello", PartOfSpeech::Interjection, "greeting");
        let second=make_entry("world", PartOfSpeech::Noun, "the earth");
        let merged=CompositeDictionary::merge_word_entries(vec![first, second]);
        assert_eq!(merged.len(), 2);
    }
    #[test]
    fn list_engines_returns_ids_in_registration_order(){
        let hello=make_entry("hello", PartOfSpeech::Interjection, "greeting");
        let mut composite=CompositeDictionary::new();
        composite.add_engine(Box::new(DummyEngine::new("alpha", hello.clone())));
        composite.add_engine(Box::new(DummyEngine::new("beta", hello.clone())));
        composite.add_engine(Box::new(DummyEngine::missing("gamma")));
        assert_eq!(composite.list_engines(), vec!["alpha".to_string(), "beta".to_string(), "gamma".to_string()]);
    }
    #[test]
    fn list_engines_empty_when_no_engines(){
        let composite=CompositeDictionary::new();
        assert!(composite.list_engines().is_empty());
    }
    #[test]
    fn with_engine_seeds_single_engine(){
        let hello=make_entry("hello", PartOfSpeech::Interjection, "greeting");
        let composite=CompositeDictionary::with_engine(Box::new(DummyEngine::new("only", hello)));
        assert_eq!(composite.engine_count(), 1);
        assert_eq!(composite.list_engines(), vec!["only".to_string()]);
    }
    #[test]
    fn add_engine_increments_count(){
        let hello=make_entry("hello", PartOfSpeech::Interjection, "greeting");
        let mut composite=CompositeDictionary::with_engine(Box::new(DummyEngine::new("a", hello.clone())));
        assert_eq!(composite.engine_count(), 1);
        composite.add_engine(Box::new(DummyEngine::new("b", hello)));
        assert_eq!(composite.engine_count(), 2);
    }
    #[test]
    fn default_is_empty_composite(){
        let composite=CompositeDictionary::default();
        assert_eq!(composite.engine_count(), 0);
        assert!(composite.list_engines().is_empty());
    }
    #[test]
    fn composite_is_dictionary_service_object(){
        let composite: Box<dyn DictionaryService>=Box::new(CompositeDictionary::new());
        let opts=LookupOptions::default();
        let entries=composite.lookup_all("anything", &opts).expect("lookup_all ok");
        assert!(entries.is_empty());
        assert!(composite.list_engines().is_empty());
    }
    fn assert_engine_object_safe(_: Box<dyn DictionaryEngine>){}
    #[test]
    fn engine_trait_is_object_safe(){
        let entry=make_entry("hi", PartOfSpeech::Interjection, "greeting");
        assert_engine_object_safe(Box::new(DummyEngine::new("x", entry)));
    }
}
