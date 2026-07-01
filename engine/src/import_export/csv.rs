//! CSV import / export formats (PLAN.md §14, AGENTS.md §5.2).
//!
//! [`CsvImportFormat`] reads a headered CSV file whose columns are
//! `spelling` (required), `definition` (optional), `example` (optional) and
//! `tags` (optional, semicolon-separated). Each surviving row becomes an
//! [`ImportedCard`] whose [`WordEntry`] is populated with the definition as
//! the first [`PosEntry`] (using [`PartOfSpeech::Other`] when no POS can be
//! inferred), the example as the first [`ExampleSentence`], and the split
//! tags list.
//!
//! [`CsvExportFormat`] writes the inverse layout: one row per card, with
//! `definitions`, `examples`, and `tags` columns joined by `;`. The two
//! formats round-trip: importing an exported file reproduces the original
//! cards (modulo fields outside the CSV schema, such as audio URLs).
use std::collections::BTreeMap;
use csv::{ReaderBuilder, WriterBuilder};
use serde::Deserialize;
use uuid::Uuid;
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::card::Card;
use word_memorizer_core::models::deck::Deck;
use word_memorizer_core::models::word::{Definition, ExampleSentence, PartOfSpeech, PosEntry, WordEntry};
use word_memorizer_core::traits::import_export::{ExportFormat, ExportOptions, ImportFormat, ImportOptions, ImportedCard};
const HEADER_SPELLING: &str="spelling";
const EXPORT_HEADERS: [&str; 4]=["spelling", "definitions", "examples", "tags"];
const JOIN_SEPARATOR: &str=";";
/// Row schema used by the [`csv`] crate to deserialize CSV rows.
///
/// `spelling` is required; the other fields default to [`None`] when the
/// column is missing from the header or empty in the row. Both singular
/// (`definition`, `example`) and plural (`definitions`, `examples`) header
/// names are accepted via `serde(alias)` so files exported by
/// [`CsvExportFormat`] round-trip cleanly.
#[derive(Debug, Deserialize)]
struct CsvRow{
    spelling: String,
    #[serde(default, alias = "definitions")]
    definition: Option<String>,
    #[serde(default, alias = "examples")]
    example: Option<String>,
    #[serde(default)]
    tags: Option<String>,
}
fn split_semicolon(value: &Option<String>) -> Vec<String>{
    match value{
        Some(v) if !v.trim().is_empty()=>{
            v.split(JOIN_SEPARATOR).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
        }
        _=>vec![],
    }
}
fn join_semicolon(items: &[String]) -> String{
    items.join(JOIN_SEPARATOR)
}
/// CSV importer: headered CSV with `spelling` column required.
///
/// Construct via [`CsvImportFormat::new`] or [`Default`]. The format id is
/// `"csv"` and the only supported extension is `"csv"`.
pub struct CsvImportFormat;
impl CsvImportFormat{
    /// Create a new CSV importer.
    pub fn new() -> Self{
        CsvImportFormat
    }
}
impl Default for CsvImportFormat{
    fn default() -> Self{
        Self::new()
    }
}
impl ImportFormat for CsvImportFormat{
    fn id(&self) -> &str{
        "csv"
    }
    fn supported_extensions(&self) -> Vec<String>{
        vec!["csv".to_string()]
    }
    fn import(&self, options: &ImportOptions) -> Result<Vec<ImportedCard>, CoreError>{
        let file=std::fs::File::open(&options.source_path)?;
        let mut reader=ReaderBuilder::new().has_headers(true).from_reader(file);
        let headers=reader.headers().map_err(|e| CoreError::Serialization(format!("csv header read failed: {}", e)))?;
        let header_names: Vec<String>=headers.iter().map(|h| h.to_string()).collect();
        if !header_names.iter().any(|h| h==HEADER_SPELLING){
            return Err(CoreError::InvalidInput(format!("csv header must contain a `{}` column", HEADER_SPELLING)));
        }
        let now=chrono::Utc::now().naive_utc();
        let mut cards=Vec::new();
        let mut row_index=0usize;
        for result in reader.deserialize::<CsvRow>(){
            row_index+=1;
            let row=result.map_err(|e| CoreError::Serialization(format!("csv row {} parse failed: {}", row_index, e)))?;
            let spelling=row.spelling.trim().to_string();
            if spelling.is_empty(){
                continue;
            }
            let mut pos_entries=vec![];
            if let Some(def_text)=row.definition.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()){
                pos_entries.push(PosEntry{
                    pos: PartOfSpeech::Other("unknown".to_string()),
                    definitions: vec![Definition{
                        text: def_text.to_string(),
                        example: None,
                        synonyms: vec![],
                        source: Some("csv-import".to_string()),
                    }],
                });
            }
            let mut examples=vec![];
            if let Some(ex_text)=row.example.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty()){
                examples.push(ExampleSentence{
                    sentence: ex_text.to_string(),
                    translation: None,
                });
            }
            let tags=split_semicolon(&row.tags);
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
                    tags,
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
                source_line: Some(row_index+1),
                warnings: vec![],
            });
        }
        Ok(cards)
    }
}
/// CSV exporter: writes one row per card with joined multi-value columns.
///
/// Construct via [`CsvExportFormat::new`] or [`Default`]. The format id is
/// `"csv"` and the only supported extension is `"csv"`. The output columns
/// are `spelling`, `definitions`, `examples`, `tags`.
pub struct CsvExportFormat;
impl CsvExportFormat{
    /// Create a new CSV exporter.
    pub fn new() -> Self{
        CsvExportFormat
    }
}
impl Default for CsvExportFormat{
    fn default() -> Self{
        Self::new()
    }
}
impl ExportFormat for CsvExportFormat{
    fn id(&self) -> &str{
        "csv"
    }
    fn supported_extensions(&self) -> Vec<String>{
        vec!["csv".to_string()]
    }
    fn export(&self, cards: &[Card], _deck: &Deck, options: &ExportOptions) -> Result<std::path::PathBuf, CoreError>{
        let mut writer=WriterBuilder::new().has_headers(true).from_path(&options.destination_path).map_err(|e| CoreError::Serialization(format!("csv writer open failed: {}", e)))?;
        writer.write_record(EXPORT_HEADERS).map_err(|e| CoreError::Serialization(format!("csv header write failed: {}", e)))?;
        for card in cards{
            let definitions: Vec<String>=card.data.pos_entries.iter().flat_map(|pe| pe.definitions.iter()).map(|d| d.text.clone()).collect();
            let examples: Vec<String>=card.data.examples.iter().map(|e| e.sentence.clone()).collect();
            let tags: Vec<String>=card.data.tags.clone();
            writer.write_record([
                card.spelling.as_str(),
                join_semicolon(&definitions).as_str(),
                join_semicolon(&examples).as_str(),
                join_semicolon(&tags).as_str(),
            ]).map_err(|e| CoreError::Serialization(format!("csv row write failed: {}", e)))?;
        }
        writer.flush().map_err(|e| CoreError::Serialization(format!("csv flush failed: {}", e)))?;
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
        let fmt=CsvImportFormat::new();
        assert_eq!(fmt.id(), "csv");
        assert_eq!(fmt.supported_extensions(), vec!["csv".to_string()]);
    }
    #[expect(clippy::default_constructed_unit_structs, reason="exercising the Default impl required by the DI contract")]
    #[test]
    fn import_default_matches_new(){
        let a=CsvImportFormat::new();
        let b=CsvImportFormat::default();
        assert_eq!(a.id(), b.id());
        assert_eq!(a.supported_extensions(), b.supported_extensions());
    }
    #[test]
    fn import_with_full_headers(){
        let csv="spelling,definition,example,tags\napple,a fruit,I like apples.,fruit;food\nbanana,a yellow fruit,She has a banana.,fruit\n";
        let (_file, path)=write_temp(csv);
        let cards=CsvImportFormat::new().import(&import_options(path)).expect("import ok");
        assert_eq!(cards.len(), 2);
        let first=&cards[0];
        assert_eq!(first.card.spelling, "apple");
        assert_eq!(first.card.data.spelling, "apple");
        assert_eq!(first.source_line, Some(2));
        assert_eq!(first.card.data.pos_entries.len(), 1);
        assert_eq!(first.card.data.pos_entries[0].definitions[0].text, "a fruit");
        assert_eq!(first.card.data.examples.len(), 1);
        assert_eq!(first.card.data.examples[0].sentence, "I like apples.");
        assert_eq!(first.card.data.tags, vec!["fruit".to_string(), "food".to_string()]);
        let second=&cards[1];
        assert_eq!(second.card.spelling, "banana");
        assert_eq!(second.card.data.tags, vec!["fruit".to_string()]);
    }
    #[test]
    fn import_with_missing_optional_columns(){
        let csv="spelling\napple\nbanana\n";
        let (_file, path)=write_temp(csv);
        let cards=CsvImportFormat::new().import(&import_options(path)).expect("import ok");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].card.spelling, "apple");
        assert!(cards[0].card.data.pos_entries.is_empty());
        assert!(cards[0].card.data.examples.is_empty());
        assert!(cards[0].card.data.tags.is_empty());
    }
    #[test]
    fn import_with_partial_columns(){
        let csv="spelling,definition\napple,a fruit\nbanana,\n";
        let (_file, path)=write_temp(csv);
        let cards=CsvImportFormat::new().import(&import_options(path)).expect("import ok");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].card.data.pos_entries.len(), 1);
        assert_eq!(cards[0].card.data.pos_entries[0].definitions[0].text, "a fruit");
        assert!(cards[1].card.data.pos_entries.is_empty());
    }
    #[test]
    fn import_skips_empty_spelling_rows(){
        let csv="spelling,definition\napple,a fruit\n,orphan definition\nbanana,a fruit\n";
        let (_file, path)=write_temp(csv);
        let cards=CsvImportFormat::new().import(&import_options(path)).expect("import ok");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].card.spelling, "apple");
        assert_eq!(cards[1].card.spelling, "banana");
    }
    #[test]
    fn import_empty_file_returns_empty(){
        let csv="spelling,definition,example,tags\n";
        let (_file, path)=write_temp(csv);
        let cards=CsvImportFormat::new().import(&import_options(path)).expect("import ok");
        assert!(cards.is_empty());
    }
    #[test]
    fn import_missing_spelling_header_returns_error(){
        let csv="word,definition\napple,a fruit\n";
        let (_file, path)=write_temp(csv);
        let err=CsvImportFormat::new().import(&import_options(path));
        assert!(err.is_err());
        match err{
            Err(CoreError::InvalidInput(msg))=>{
                assert!(msg.contains("spelling"), "msg={}", msg);
            }
            Err(other)=>panic!("expected InvalidInput, got {:?}", other),
            Ok(_)=>panic!("expected error"),
        }
    }
    #[test]
    fn import_malformed_csv_returns_error(){
        // quoted field with unterminated quote – csv crate flags this.
        let csv="spelling,definition\n\"apple,a fruit\n";
        let (_file, path)=write_temp(csv);
        let err=CsvImportFormat::new().import(&import_options(path));
        assert!(err.is_err());
    }
    #[test]
    fn import_missing_file_returns_io_error(){
        let opts=ImportOptions{
            source_path: PathBuf::from("/nonexistent/path/no-such.csv"),
            target_deck_id: "deck-1".to_string(),
            allow_duplicates: false,
            tag_prefix: None,
        };
        let err=CsvImportFormat::new().import(&opts);
        assert!(err.is_err());
        match err{
            Err(CoreError::Io(_))=>{}
            Err(other)=>panic!("expected Io, got {:?}", other),
            Ok(_)=>panic!("expected error"),
        }
    }
    #[test]
    fn export_id_and_extensions(){
        let fmt=CsvExportFormat::new();
        assert_eq!(fmt.id(), "csv");
        assert_eq!(fmt.supported_extensions(), vec!["csv".to_string()]);
    }
    #[expect(clippy::default_constructed_unit_structs, reason="exercising the Default impl required by the DI contract")]
    #[test]
    fn export_default_matches_new(){
        let a=CsvExportFormat::new();
        let b=CsvExportFormat::default();
        assert_eq!(a.id(), b.id());
        assert_eq!(a.supported_extensions(), b.supported_extensions());
    }
    #[test]
    fn export_writes_headers_and_rows(){
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        let cards=vec![
            card_with(1, "apple", vec!["a fruit"], vec!["I like apples."], vec!["fruit", "food"]),
            card_with(2, "banana", vec!["a yellow fruit"], vec![], vec!["fruit"]),
        ];
        let out=CsvExportFormat::new().export(&cards, &sample_deck(), &export_options(path.clone())).expect("export ok");
        assert_eq!(out, path);
        let written=std::fs::read_to_string(&path).expect("read back");
        let lines: Vec<&str>=written.trim_end().split('\n').collect();
        assert_eq!(lines[0], "spelling,definitions,examples,tags");
        assert!(lines[1].contains("apple"));
        assert!(lines[1].contains("a fruit"));
        assert!(lines[1].contains("I like apples."));
        assert!(lines[1].contains("fruit;food"));
        assert!(lines[2].contains("banana"));
        assert!(lines[2].contains("a yellow fruit"));
        assert!(lines[2].contains("fruit"));
    }
    #[test]
    fn export_round_trips_through_import(){
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        let cards=vec![
            card_with(1, "apple", vec!["a fruit"], vec!["I like apples."], vec!["fruit", "food"]),
            card_with(2, "banana", vec!["a yellow fruit"], vec![], vec!["fruit"]),
            card_with(3, "cherry", vec![], vec![], vec![]),
        ];
        CsvExportFormat::new().export(&cards, &sample_deck(), &export_options(path.clone())).expect("export ok");
        let imported=CsvImportFormat::new().import(&import_options(path)).expect("import ok");
        assert_eq!(imported.len(), 3);
        assert_eq!(imported[0].card.spelling, "apple");
        assert_eq!(imported[0].card.data.pos_entries[0].definitions[0].text, "a fruit");
        assert_eq!(imported[0].card.data.examples[0].sentence, "I like apples.");
        assert_eq!(imported[0].card.data.tags, vec!["fruit".to_string(), "food".to_string()]);
        assert_eq!(imported[1].card.spelling, "banana");
        assert_eq!(imported[1].card.data.pos_entries[0].definitions[0].text, "a yellow fruit");
        assert!(imported[1].card.data.examples.is_empty());
        assert_eq!(imported[1].card.data.tags, vec!["fruit".to_string()]);
        assert_eq!(imported[2].card.spelling, "cherry");
        assert!(imported[2].card.data.pos_entries.is_empty());
        assert!(imported[2].card.data.examples.is_empty());
        assert!(imported[2].card.data.tags.is_empty());
    }
    #[test]
    fn export_empty_card_list_writes_only_header(){
        let temp=NamedTempFile::new().expect("create temp file");
        let path=temp.path().to_path_buf();
        CsvExportFormat::new().export(&[], &sample_deck(), &export_options(path.clone())).expect("export ok");
        let written=std::fs::read_to_string(&path).expect("read back");
        assert_eq!(written.trim_end(), "spelling,definitions,examples,tags");
    }
    #[test]
    fn import_is_object_safe(){
        let fmt: Box<dyn ImportFormat>=Box::new(CsvImportFormat::new());
        assert_eq!(fmt.id(), "csv");
        assert_eq!(fmt.supported_extensions(), vec!["csv".to_string()]);
    }
    #[test]
    fn export_is_object_safe(){
        let fmt: Box<dyn ExportFormat>=Box::new(CsvExportFormat::new());
        assert_eq!(fmt.id(), "csv");
        assert_eq!(fmt.supported_extensions(), vec!["csv".to_string()]);
    }
}
