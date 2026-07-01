//! Import / export strategy interfaces (PLAN.md §14.1, AGENTS.md §5.2).
//!
//! [`ImportFormat`] and [`ExportFormat`] are the strategy interfaces for
//! reading cards into and writing cards out of a deck. Implementations
//! (Anki `.apkg`, CSV, JSON wordlist, Quizlet, plain text) live in the
//! `engine` crate; plugins can add new formats via `Box<dyn ImportFormat>`.
//! The DI container holds `Vec<Box<dyn ImportFormat>>` and
//! `Vec<Box<dyn ExportFormat>>` registries.
use std::path::PathBuf;
use crate::error::CoreError;
use crate::models::card::Card;
use crate::models::deck::Deck;
/// Caller-supplied options driving one import job.
#[derive(Debug, Clone)]
pub struct ImportOptions{
    /// File system path of the source to read.
    pub source_path: PathBuf,
    /// Identifier of the deck that imported cards will be attached to.
    pub target_deck_id: String,
    /// Whether to permit duplicate spellings during import.
    pub allow_duplicates: bool,
    /// Optional prefix applied to every imported card's tags.
    pub tag_prefix: Option<String>,
}
/// Caller-supplied options driving one export job.
#[derive(Debug, Clone)]
pub struct ExportOptions{
    /// Destination file path the exporter should write to.
    pub destination_path: PathBuf,
    /// Whether to bundle referenced audio assets.
    pub include_audio: bool,
    /// Whether to bundle referenced image assets.
    pub include_images: bool,
    /// Deck identifiers whose cards should be exported.
    pub deck_ids: Vec<String>,
}
/// One card produced by an importer, plus provenance metadata.
#[derive(Debug, Clone)]
pub struct ImportedCard{
    /// The constructed card.
    pub card: Card,
    /// 1-based source line number, if line-oriented format.
    pub source_line: Option<usize>,
    /// Non-fatal issues encountered while parsing this card.
    pub warnings: Vec<String>,
}
/// Strategy interface for reading cards from an external source.
pub trait ImportFormat: Send+Sync{
    /// Stable format identifier (e.g. `"csv"`, `"anki_apkg"`).
    fn id(&self) -> &str;
    /// File extensions (without leading dot) this importer handles.
    fn supported_extensions(&self) -> Vec<String>;
    /// Read `options.source_path` and return parsed cards.
    fn import(&self, options: &ImportOptions) -> Result<Vec<ImportedCard>, CoreError>;
}
/// Strategy interface for writing cards to an external destination.
pub trait ExportFormat: Send+Sync{
    /// Stable format identifier (e.g. `"json"`, `"quizlet"`).
    fn id(&self) -> &str;
    /// File extensions (without leading dot) this exporter handles.
    fn supported_extensions(&self) -> Vec<String>;
    /// Write `cards` of `deck` to `options.destination_path`.
    fn export(&self, cards: &[Card], deck: &Deck, options: &ExportOptions) -> Result<PathBuf, CoreError>;
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::collections::BTreeMap;
    use crate::models::word::WordEntry;
    fn sample_card() -> Card{
        Card{
            id: 1,
            deck_id: 1,
            spelling: "apple".to_string(),
            data: WordEntry{
                spelling: "apple".to_string(),
                pronunciation: None,
                pos_entries: vec![],
                examples: vec![],
                synonyms: vec![],
                antonyms: vec![],
                frequency: None,
                etymology: None,
                morphology: None,
                tags: vec![],
                extensions: BTreeMap::new(),
            },
            audio_urls: vec![],
            image_urls: vec![],
            uuid: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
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
    struct DummyImportFormat;
    impl ImportFormat for DummyImportFormat{
        fn id(&self) -> &str{
            "dummy_import"
        }
        fn supported_extensions(&self) -> Vec<String>{
            vec!["txt".to_string()]
        }
        fn import(&self, _options: &ImportOptions) -> Result<Vec<ImportedCard>, CoreError>{
            Ok(vec![])
        }
    }
    struct DummyExportFormat;
    impl ExportFormat for DummyExportFormat{
        fn id(&self) -> &str{
            "dummy_export"
        }
        fn supported_extensions(&self) -> Vec<String>{
            vec!["json".to_string()]
        }
        fn export(&self, _cards: &[Card], _deck: &Deck, options: &ExportOptions) -> Result<PathBuf, CoreError>{
            Ok(options.destination_path.clone())
        }
    }
    fn _assert_import_object_safe(_: Box<dyn ImportFormat>){}
    fn _assert_export_object_safe(_: Box<dyn ExportFormat>){}
    #[test]
    fn dummy_import_format_returns_empty_list(){
        let importer=DummyImportFormat;
        let opts=ImportOptions{
            source_path: PathBuf::from("input.txt"),
            target_deck_id: "deck-1".to_string(),
            allow_duplicates: false,
            tag_prefix: None,
        };
        let cards=importer.import(&opts).expect("import ok");
        assert!(cards.is_empty());
        assert_eq!(importer.supported_extensions(), vec!["txt".to_string()]);
    }
    #[test]
    fn dummy_export_format_echoes_destination(){
        let exporter=DummyExportFormat;
        let opts=ExportOptions{
            destination_path: PathBuf::from("out.json"),
            include_audio: false,
            include_images: false,
            deck_ids: vec!["deck-1".to_string()],
        };
        let path=exporter.export(&[sample_card()], &sample_deck(), &opts).expect("export ok");
        assert_eq!(path, PathBuf::from("out.json"));
    }
}
