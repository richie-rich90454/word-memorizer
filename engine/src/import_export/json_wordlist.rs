//! JSON wordlist import / export formats (PLAN.md §14, AGENTS.md §5.2).
//!
//! [`JsonWordlistImportFormat`] reads a JSON array of objects shaped like
//! ```text
//! [{"spelling":"apple","definitions":["a fruit"],"examples":["I like apples."],"tags":["fruit","food"]}]
//! ```
//! Each entry becomes an [`ImportedCard`] whose [`WordEntry`] is populated
//! with the first definition as a [`PosEntry`] (using
//! [`PartOfSpeech::Other`] since the JSON shape carries no POS metadata),
//! each example as an [`ExampleSentence`], and the tags list verbatim.
//!
//! [`JsonWordlistExportFormat`] writes the inverse layout: one JSON object
//! per card with `definitions` / `examples` / `tags` arrays aggregated from
//! the card's [`WordEntry`]. The two formats round-trip.
use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::card::Card;
use word_memorizer_core::models::deck::Deck;
use word_memorizer_core::models::word::{Definition, ExampleSentence, PartOfSpeech, PosEntry, WordEntry};
use word_memorizer_core::traits::import_export::{ExportFormat, ExportOptions, ImportFormat, ImportOptions, ImportedCard};
/// JSON object schema for one wordlist entry.
///
/// `spelling` is required; the other fields default to empty vectors when
/// missing from the object.
#[derive(Debug, Deserialize, Serialize)]
struct JsonEntry{
    spelling: String,
    #[serde(default)]
    definitions: Vec<String>,
    #[serde(default)]
    examples: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
}
/// JSON wordlist importer.
///
/// Construct via [`JsonWordlistImportFormat::new`] or [`Default`]. The format
/// id is `"json_wordlist"` and the only supported extension is `"json"`.
pub struct JsonWordlistImportFormat;
impl JsonWordlistImportFormat{
    /// Create a new JSON wordlist importer.
    pub fn new() -> Self{
        JsonWordlistImportFormat
    }
}
impl Default for JsonWordlistImportFormat{
    fn default() -> Self{
        Self::new()
    }
}
impl ImportFormat for JsonWordlistImportFormat{
    fn id(&self) -> &str{
        "json_wordlist"
    }
    fn supported_extensions(&self) -> Vec<String>{
        vec!["json".to_string()]
    }
    fn import(&self, options: &ImportOptions) -> Result<Vec<ImportedCard>, CoreError>{
        let content=std::fs::read_to_string(&options.source_path)?;
        let entries: Vec<JsonEntry>=serde_json::from_str(&content).map_err(|e| CoreError::Serialization(format!("json parse failed: {}", e)))?;
        let now=chrono::Utc::now().naive_utc();
        let mut cards=Vec::with_capacity(entries.len());
        for (i, entry) in entries.into_iter().enumerate(){
            let spelling=entry.spelling.trim().to_string();
            if spelling.is_empty(){
                continue;
            }
            let pos_entries=if entry.definitions.is_empty(){
                vec![]
            }
            else{
                vec![PosEntry{
                    pos: PartOfSpeech::Other("unknown".to_string()),
                    definitions: entry.definitions.into_iter().map(|t| Definition{
                        text: t,
                        example: None,
                        synonyms: vec![],
                        source: Some("json-import".to_string()),
                    }).collect(),
                }]
            };
            let examples: Vec<ExampleSentence>=entry.examples.into_iter().map(|s| ExampleSentence{
                sentence: s,
                translation: None,
            }).collect();
            let card=Card{
                id: 0,
                deck_id: 0,
                spelling: spelling.clone(),
                data: WordEntry{
                    spelling,
                    pronunciation: None,
                    pos_entries,
                    examples,
                    synonyms: vec![],
                    antonyms: vec![],
                    frequency: None,
                    etymology: None,
                    morphology: None,
                    tags: entry.tags,
                    extensions: BTreeMap::new(),
                },
                audio_urls: vec![],
                image_urls: vec![],
                uuid: Uuid::new_v4().to_string(),
                created_at: now,
                updated_at: now,
            };
            cards.push(ImportedCard{
                card,
                source_line: Some(i+1),
                warnings: vec![],
            });
        }
        Ok(cards)
    }
}
/// JSON wordlist exporter.
///
/// Construct via [`JsonWordlistExportFormat::new`] or [`Default`]. The format
/// id is `"json_wordlist"` and the only supported extension is `"json"`.
pub struct JsonWordlistExportFormat;
impl JsonWordlistExportFormat{
    /// Create a new JSON wordlist exporter.
    pub fn new() -> Self{
        JsonWordlistExportFormat
    }
}
impl Default for JsonWordlistExportFormat{
    fn default() -> Self{
        Self::new()
    }
}
impl ExportFormat for JsonWordlistExportFormat{
    fn id(&self) -> &str{
        "json_wordlist"
    }
    fn supported_extensions(&self) -> Vec<String>{
        vec!["json".to_string()]
    }
    fn export(&self, cards: &[Card], _deck: &Deck, options: &ExportOptions) -> Result<std::path::PathBuf, CoreError>{
        let entries: Vec<JsonEntry>=cards.iter().map(|card|{
            let definitions: Vec<String>=card.data.pos_entries.iter().flat_map(|pe| pe.definitions.iter()).map(|d| d.text.clone()).collect();
            let examples: Vec<String>=card.data.examples.iter().map(|e| e.sentence.clone()).collect();
            JsonEntry{
                spelling: card.spelling.clone(),
                definitions,
                examples,
                tags: card.data.tags.clone(),
            }
        }).collect();
        let json=serde_json::to_string_pretty(&entries).map_err(|e| CoreError::Serialization(format!("json serialize failed: {}", e)))?;
        std::fs::write(&options.destination_path, json)?;
        Ok(options.destination_path.clone())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::path::PathBuf;
    use tempfile::NamedTempFile;
    fn write_temp(content: &str) -> (NamedTempFile, PathBuf){
        let file=NamedTempFile::new().expect("create temp file");
        let path=file.path().to_path_buf();
        std::fs::write(&path, content).expect("write temp file");
        (file, path)
    }
    fn import_options(path: PathBuf) -> ImportOptions{
        ImportOptions{
            source_path: path,
            target_deck_id: "deck-1".to_string(),
            allow_duplicates: false,
            tag_prefix: None,
        }
    }
    fn export_options(path: PathBuf) -> ExportOptions{
        ExportOptions{
            destination_path: path,
            include_audio: false,
            include_images: false,
            deck_ids: vec!["deck-1".to_string()],
        }
    }
    fn sample_deck() -> Deck{
        Deck{
            id: 1,
            profile_id: 1,
            name: "Test".to_string(),
            description: None,
            uuid: "660e8400-e29b-41d4-a716-446655440000".to_string(),
            is_public: false,
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
        }
    }
    fn card_with(id: i64, spelling: &str, definitions: Vec<&str>, examples: Vec<&str>, tags: Vec<&str>) -> Card{
        let pos_entries=if definitions.is_empty(){
            vec![]
        }
        else{
            vec![PosEntry{
                pos: PartOfSpeech::Noun,
                definitions: definitions.into_iter().map(|t| Definition{
                    text: t.to_string(),
                    example: None,
                    synonyms: vec![],
                    source: None,
                }).collect(),
            }]
        };
        let ex=examples.into_iter().map(|s| ExampleSentence{
            sentence: s.to_string(),
            translation: None,
        }).collect();
        Card{
            id,
            deck_id: 1,
            spelling: spelling.to_string(),
            data: WordEntry{
                spelling: spelling.to_string(),
                pronunciation: None,
                pos_entries,
                examples: ex,
                synonyms: vec![],
                antonyms: vec![],
                frequency: None,
                etymology: None,
                morphology: None,
                tags: tags.into_iter().map(|s| s.to_string()).collect(),
                extensions: BTreeMap::new(),
            },
            audio_urls: vec![],
            image_urls: vec![],
            uuid: format!("{}-uuid", id),
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
        }
    }
    #[test]
    fn import_id_and_extensions(){
        let fmt=JsonWordlistImportFormat::new();
        assert_eq!(fmt.id(), "json_wordlist");
        assert_eq!(fmt.supported_extensions(), vec!["json".to_string()]);
    }
    #[test]
    fn export_id_and_extensions(){
        let fmt=JsonWordlistExportFormat::new();
        assert_eq!(fmt.id(), "json_wordlist");
        assert_eq!(fmt.supported_extensions(), vec!["json".to_string()]);
    }
    #[expect(clippy::default_constructed_unit_structs, reason="exercising the Default impl required by the DI contract")]
    #[test]
    fn import_default_matches_new(){
        let a=JsonWordlistImportFormat::new();
        let b=JsonWordlistImportFormat::default();
        assert_eq!(a.id(), b.id());
    }
    #[expect(clippy::default_constructed_unit_structs, reason="exercising the Default impl required by the DI contract")]
    #[test]
    fn export_default_matches_new(){
        let a=JsonWordlistExportFormat::new();
        let b=JsonWordlistExportFormat::default();
        assert_eq!(a.id(), b.id());
    }
    #[test]
    fn import_valid_json(){
        let json=r#"[
            {"spelling":"apple","definitions":["a fruit"],"examples":["I like apples."],"tags":["fruit","food"]},
            {"spelling":"banana","definitions":["a yellow fruit"],"examples":[],"tags":["fruit"]}
        ]"#;
        let (_file, path)=write_temp(json);
        let cards=JsonWordlistImportFormat::new().import(&import_options(path)).expect("import ok");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].card.spelling, "apple");
        assert_eq!(cards[0].card.data.spelling, "apple");
        assert_eq!(cards[0].source_line, Some(1));
        assert_eq!(cards[0].card.data.pos_entries.len(), 1);
        assert_eq!(cards[0].card.data.pos_entries[0].definitions.len(), 1);
        assert_eq!(cards[0].card.data.pos_entries[0].definitions[0].text, "a fruit");
        assert_eq!(cards[0].card.data.examples.len(), 1);
        assert_eq!(cards[0].card.data.examples[0].sentence, "I like apples.");
        assert_eq!(cards[0].card.data.tags, vec!["fruit".to_string(), "food".to_string()]);
        assert_eq!(cards[1].card.spelling, "banana");
        assert!(cards[1].card.data.examples.is_empty());
        assert_eq!(cards[1].card.data.tags, vec!["fruit".to_string()]);
    }
    #[test]
    fn import_with_missing_optional_fields(){
        let json=r#"[{"spelling":"apple"}]"#;
        let (_file, path)=write_temp(json);
        let cards=JsonWordlistImportFormat::new().import(&import_options(path)).expect("import ok");
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].card.spelling, "apple");
        assert!(cards[0].card.data.pos_entries.is_empty());
        assert!(cards[0].card.data.examples.is_empty());
        assert!(cards[0].card.data.tags.is_empty());
    }
    #[test]
    fn import_multiple_definitions_and_examples(){
        let json=r#"[{"spelling":"run","definitions":["to move quickly","to operate"],"examples":["She runs daily.","The engine runs."],"tags":["verb","motion"]}]"#;
        let (_file, path)=write_temp(json);
        let cards=JsonWordlistImportFormat::new().import(&import_options(path)).expect("import ok");
        assert_eq!(cards.len(), 1);
        let pos=&cards[0].card.data.pos_entries[0];
        assert_eq!(pos.definitions.len(), 2);
        assert_eq!(pos.definitions[0].text, "to move quickly");
        assert_eq!(pos.definitions[1].text, "to operate");
        assert_eq!(cards[0].card.data.examples.len(), 2);
        assert_eq!(cards[0].card.data.examples[0].sentence, "She runs daily.");
        assert_eq!(cards[0].card.data.examples[1].sentence, "The engine runs.");
    }
    #[test]
    fn import_skips_empty_spelling(){
        let json=r#"[{"spelling":"apple"},{"spelling":"  "},{"spelling":"banana"}]"#;
        let (_file, path)=write_temp(json);
        let cards=JsonWordlistImportFormat::new().import(&import_options(path)).expect("import ok");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].card.spelling, "apple");
        assert_eq!(cards[1].card.spelling, "banana");
    }
    #[test]
    fn import_empty_array_returns_empty(){
        let (_file, path)=write_temp("[]");
        let cards=JsonWordlistImportFormat::new().import(&import_options(path)).expect("import ok");
        assert!(cards.is_empty());
    }
    #[test]
    fn import_malformed_json_returns_error(){
        let (_file, path)=write_temp(r#"{"spelling":"apple""#);
        let err=JsonWordlistImportFormat::new().import(&import_options(path));
        assert!(err.is_err());
        match err{
            Err(CoreError::Serialization(msg))=>{
                assert!(msg.contains("json parse failed"), "msg={}", msg);
            }
            Err(other)=>panic!("expected Serialization, got {:?}", other),
            Ok(_)=>panic!("expected error"),
        }
    }
    #[test]
    fn import_non_array_json_returns_error(){
        let (_file, path)=write_temp(r#""not an array""#);
        let err=JsonWordlistImportFormat::new().import(&import_options(path));
        assert!(err.is_err());
    }
    #[test]
    fn import_missing_file_returns_io_error(){
        let opts=ImportOptions{
            source_path: PathBuf::from("/nonexistent/path/no-such.json"),
            target_deck_id: "deck-1".to_string(),
            allow_duplicates: false,
            tag_prefix: None,
        };
        let err=JsonWordlistImportFormat::new().import(&opts);
        assert!(err.is_err());
        match err{
            Err(CoreError::Io(_))=>{}
            Err(other)=>panic!("expected Io, got {:?}", other),
            Ok(_)=>panic!("expected error"),
        }
    }
    #[test]
    fn export_writes_array_of_entries(){
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        let cards=vec![
            card_with(1, "apple", vec!["a fruit"], vec!["I like apples."], vec!["fruit", "food"]),
            card_with(2, "banana", vec!["a yellow fruit"], vec![], vec!["fruit"]),
        ];
        let out=JsonWordlistExportFormat::new().export(&cards, &sample_deck(), &export_options(path.clone())).expect("export ok");
        assert_eq!(out, path);
        let written=std::fs::read_to_string(&path).expect("read back");
        let parsed: Vec<JsonEntry>=serde_json::from_str(&written).expect("parse round-trip");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].spelling, "apple");
        assert_eq!(parsed[0].definitions, vec!["a fruit".to_string()]);
        assert_eq!(parsed[0].examples, vec!["I like apples.".to_string()]);
        assert_eq!(parsed[0].tags, vec!["fruit".to_string(), "food".to_string()]);
        assert_eq!(parsed[1].spelling, "banana");
        assert!(parsed[1].examples.is_empty());
    }
    #[test]
    fn export_round_trips_through_import(){
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        let cards=vec![
            card_with(1, "apple", vec!["a fruit", "a tree"], vec!["I like apples."], vec!["fruit", "food"]),
            card_with(2, "run", vec!["to move quickly"], vec!["She runs daily."], vec!["verb"]),
            card_with(3, "cherry", vec![], vec![], vec![]),
        ];
        JsonWordlistExportFormat::new().export(&cards, &sample_deck(), &export_options(path.clone())).expect("export ok");
        let imported=JsonWordlistImportFormat::new().import(&import_options(path)).expect("import ok");
        assert_eq!(imported.len(), 3);
        assert_eq!(imported[0].card.spelling, "apple");
        assert_eq!(imported[0].card.data.pos_entries[0].definitions.len(), 2);
        assert_eq!(imported[0].card.data.pos_entries[0].definitions[0].text, "a fruit");
        assert_eq!(imported[0].card.data.pos_entries[0].definitions[1].text, "a tree");
        assert_eq!(imported[0].card.data.examples.len(), 1);
        assert_eq!(imported[0].card.data.tags, vec!["fruit".to_string(), "food".to_string()]);
        assert_eq!(imported[1].card.spelling, "run");
        assert_eq!(imported[1].card.data.pos_entries[0].definitions[0].text, "to move quickly");
        assert_eq!(imported[1].card.data.examples[0].sentence, "She runs daily.");
        assert_eq!(imported[2].card.spelling, "cherry");
        assert!(imported[2].card.data.pos_entries.is_empty());
        assert!(imported[2].card.data.examples.is_empty());
        assert!(imported[2].card.data.tags.is_empty());
    }
    #[test]
    fn export_empty_card_list_writes_empty_array(){
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        JsonWordlistExportFormat::new().export(&[], &sample_deck(), &export_options(path.clone())).expect("export ok");
        let written=std::fs::read_to_string(&path).expect("read back");
        assert_eq!(written, "[]");
    }
    #[test]
    fn import_is_object_safe(){
        let fmt: Box<dyn ImportFormat>=Box::new(JsonWordlistImportFormat::new());
        assert_eq!(fmt.id(), "json_wordlist");
        assert_eq!(fmt.supported_extensions(), vec!["json".to_string()]);
    }
    #[test]
    fn export_is_object_safe(){
        let fmt: Box<dyn ExportFormat>=Box::new(JsonWordlistExportFormat::new());
        assert_eq!(fmt.id(), "json_wordlist");
        assert_eq!(fmt.supported_extensions(), vec!["json".to_string()]);
    }
}
