//! Quizlet tab-separated export format (PLAN.md §14, AGENTS.md §5.2).
//!
//! [`QuizletExportFormat`] writes one card per line in Quizlet's
//! tab-separated import format: `spelling<TAB>definition`. Only the first
//! definition of each card is emitted (Quizlet's term/definition pair is
//! single-valued); cards without definitions get an empty definition field.
use std::io::Write;
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::card::Card;
use word_memorizer_core::models::deck::Deck;
use word_memorizer_core::traits::import_export::{ExportFormat, ExportOptions};
/// Quizlet tab-separated exporter.
///
/// Construct via [`QuizletExportFormat::new`] or [`Default`]. The format id
/// is `"quizlet"` and the only supported extension is `"txt"`. Each card is
/// written as `spelling\t<first_definition>\n`; cards without definitions
/// emit an empty definition field.
pub struct QuizletExportFormat;
impl QuizletExportFormat{
    /// Create a new Quizlet exporter.
    pub fn new() -> Self{
        QuizletExportFormat
    }
}
impl Default for QuizletExportFormat{
    fn default() -> Self{
        Self::new()
    }
}
fn first_definition(card: &Card) -> Option<&str>{
    card.data.pos_entries.iter().find_map(|pe| pe.definitions.first().map(|d| d.text.as_str()))
}
impl ExportFormat for QuizletExportFormat{
    fn id(&self) -> &str{
        "quizlet"
    }
    fn supported_extensions(&self) -> Vec<String>{
        vec!["txt".to_string()]
    }
    fn export(&self, cards: &[Card], _deck: &Deck, options: &ExportOptions) -> Result<std::path::PathBuf, CoreError>{
        let mut file=std::fs::File::create(&options.destination_path)?;
        for card in cards{
            let definition=first_definition(card).unwrap_or("");
            writeln!(file, "{}\t{}", card.spelling, definition)?;
        }
        file.flush()?;
        Ok(options.destination_path.clone())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use tempfile::NamedTempFile;
    use word_memorizer_core::models::word::{Definition, PartOfSpeech, PosEntry, WordEntry, ExampleSentence};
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
    fn card_with(id: i64, spelling: &str, definitions: Vec<&str>) -> Card{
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
        Card{
            id,
            deck_id: 1,
            spelling: spelling.to_string(),
            data: WordEntry{
                spelling: spelling.to_string(),
                pronunciation: None,
                pos_entries,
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
            uuid: format!("{}-uuid", id),
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
        }
    }
    fn card_with_examples(id: i64, spelling: &str, definition: &str, examples: Vec<&str>) -> Card{
        let mut card=card_with(id, spelling, vec![definition]);
        card.data.examples=examples.into_iter().map(|s| ExampleSentence{
            sentence: s.to_string(),
            translation: None,
        }).collect();
        card
    }
    #[test]
    fn id_and_extensions(){
        let fmt=QuizletExportFormat::new();
        assert_eq!(fmt.id(), "quizlet");
        assert_eq!(fmt.supported_extensions(), vec!["txt".to_string()]);
    }
    #[test]
    fn export_writes_basic_pairs(){
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        let cards=vec![
            card_with(1, "apple", vec!["a fruit"]),
            card_with(2, "banana", vec!["a yellow fruit"]),
        ];
        let out=QuizletExportFormat::new().export(&cards, &sample_deck(), &export_options(path.clone())).expect("export ok");
        assert_eq!(out, path);
        let written=std::fs::read_to_string(&path).expect("read back");
        let lines: Vec<&str>=written.lines().collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], "apple\ta fruit");
        assert_eq!(lines[1], "banana\ta yellow fruit");
    }
    #[test]
    fn export_uses_first_definition_when_multiple(){
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        let cards=vec![card_with(1, "run", vec!["to move quickly", "to operate", "a sequence of events"])];
        QuizletExportFormat::new().export(&cards, &sample_deck(), &export_options(path.clone())).expect("export ok");
        let written=std::fs::read_to_string(&path).expect("read back");
        let lines: Vec<&str>=written.lines().collect();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0], "run\tto move quickly");
    }
    #[test]
    fn export_writes_empty_definition_when_none(){
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        let cards=vec![card_with(1, "cherry", vec![])];
        QuizletExportFormat::new().export(&cards, &sample_deck(), &export_options(path.clone())).expect("export ok");
        let written=std::fs::read_to_string(&path).expect("read back");
        let lines: Vec<&str>=written.lines().collect();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0], "cherry\t");
    }
    #[test]
    fn export_empty_card_list_writes_empty_file(){
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        QuizletExportFormat::new().export(&[], &sample_deck(), &export_options(path.clone())).expect("export ok");
        let written=std::fs::read_to_string(&path).expect("read back");
        assert!(written.is_empty());
    }
    #[test]
    fn export_mixed_cards_with_and_without_definitions(){
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        let cards=vec![
            card_with(1, "apple", vec!["a fruit"]),
            card_with(2, "cherry", vec![]),
            card_with(3, "banana", vec!["a yellow fruit"]),
        ];
        QuizletExportFormat::new().export(&cards, &sample_deck(), &export_options(path.clone())).expect("export ok");
        let written=std::fs::read_to_string(&path).expect("read back");
        let lines: Vec<&str>=written.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "apple\ta fruit");
        assert_eq!(lines[1], "cherry\t");
        assert_eq!(lines[2], "banana\ta yellow fruit");
    }
    #[test]
    fn export_ignores_examples(){
        // Quizlet format only carries definitions, never examples.
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        let cards=vec![card_with_examples(1, "apple", "a fruit", vec!["I like apples.", "Apples are red."])];
        QuizletExportFormat::new().export(&cards, &sample_deck(), &export_options(path.clone())).expect("export ok");
        let written=std::fs::read_to_string(&path).expect("read back");
        assert_eq!(written.trim_end(), "apple\ta fruit");
    }
    #[test]
    fn export_to_invalid_path_returns_io_error(){
        let opts=ExportOptions{
            destination_path: PathBuf::from("/nonexistent/dir/out.txt"),
            include_audio: false,
            include_images: false,
            deck_ids: vec!["deck-1".to_string()],
        };
        let err=QuizletExportFormat::new().export(&[card_with(1, "apple", vec!["a fruit"])], &sample_deck(), &opts);
        assert!(err.is_err());
        match err{
            Err(CoreError::Io(_))=>{}
            Err(other)=>panic!("expected Io, got {:?}", other),
            Ok(_)=>panic!("expected error"),
        }
    }
    #[test]
    fn is_object_safe(){
        let fmt: Box<dyn ExportFormat>=Box::new(QuizletExportFormat::new());
        assert_eq!(fmt.id(), "quizlet");
        assert_eq!(fmt.supported_extensions(), vec!["txt".to_string()]);
    }
}
