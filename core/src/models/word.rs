use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PartOfSpeech{
    Noun,
    Pronoun,
    Verb,
    Adjective,
    Adverb,
    Preposition,
    Conjunction,
    Interjection,
    Other(String),
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Definition{
    pub text: String,
    pub example: Option<String>,
    pub synonyms: Vec<String>,
    pub source: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExampleSentence{
    pub sentence: String,
    pub translation: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Pronunciation{
    pub ipa: Option<String>,
    pub audio: BTreeMap<String, String>,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WordMorphology{
    pub prefix: Option<String>,
    pub root: Option<String>,
    pub suffix: Option<String>,
    pub components: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PosEntry{
    pub pos: PartOfSpeech,
    pub definitions: Vec<Definition>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WordEntry{
    pub spelling: String,
    pub pronunciation: Option<Pronunciation>,
    pub pos_entries: Vec<PosEntry>,
    pub examples: Vec<ExampleSentence>,
    pub synonyms: Vec<String>,
    pub antonyms: Vec<String>,
    pub frequency: Option<f64>,
    pub etymology: Option<String>,
    pub morphology: Option<WordMorphology>,
    pub tags: Vec<String>,
    pub extensions: BTreeMap<String, serde_json::Value>,
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn word_entry_round_trips(){
        let mut audio=BTreeMap::new();
        audio.insert("us".to_string(), "https://example.com/us.mp3".to_string());
        let mut extensions=BTreeMap::new();
        extensions.insert("note".to_string(), serde_json::Value::String("extra".to_string()));
        let entry=WordEntry{
            spelling: "hello".to_string(),
            pronunciation: Some(Pronunciation{
                ipa: Some("/həˈloʊ/".to_string()),
                audio,
            }),
            pos_entries: vec![PosEntry{
                pos: PartOfSpeech::Verb,
                definitions: vec![Definition{
                    text: "to greet".to_string(),
                    example: Some("Hello there!".to_string()),
                    synonyms: vec!["greet".to_string()],
                    source: Some("WordNet".to_string()),
                }],
            }],
            examples: vec![ExampleSentence{
                sentence: "Hello, world!".to_string(),
                translation: Some("你好，世界！".to_string()),
            }],
            synonyms: vec!["greet".to_string()],
            antonyms: vec!["bye".to_string()],
            frequency: Some(4.5),
            etymology: Some("Old English".to_string()),
            morphology: Some(WordMorphology{
                prefix: None,
                root: Some("hello".to_string()),
                suffix: None,
                components: vec![],
            }),
            tags: vec!["greeting".to_string()],
            extensions,
        };
        let json=serde_json::to_string(&entry).expect("serialize");
        let back: WordEntry=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(entry, back);
    }
    #[test]
    fn word_morphology_default_is_empty(){
        let morph=WordMorphology::default();
        assert!(morph.prefix.is_none());
        assert!(morph.root.is_none());
        assert!(morph.suffix.is_none());
        assert!(morph.components.is_empty());
    }
}
