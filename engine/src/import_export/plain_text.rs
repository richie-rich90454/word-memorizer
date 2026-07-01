//! Plain-text import format (PLAN.md §14, AGENTS.md §5.2).
//!
//! [`PlainTextImportFormat`] reads one spelling per line. Empty lines and
//! lines starting with `#` are skipped, allowing lightweight wordlists such as
//! ```text
//! # GRE core
//! ephemeral
//! # adjectives next
//! ubiquitous
//! ```
//! Each surviving line becomes an [`ImportedCard`] whose [`Card`] carries an
//! empty [`WordEntry`] (only the spelling is populated); the caller is
//! expected to enrich the entry via the dictionary service before review.
use std::collections::BTreeMap;
use uuid::Uuid;
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::card::Card;
use word_memorizer_core::models::word::WordEntry;
use word_memorizer_core::traits::import_export::{ImportFormat, ImportOptions, ImportedCard};
/// Plain-text importer: one spelling per line, `#` lines are comments.
///
/// Construct via [`PlainTextImportFormat::new`] or [`Default`]. The format
/// identifier is `"plain_text"` and the only supported extension is `"txt"`.
pub struct PlainTextImportFormat;
impl PlainTextImportFormat{
    /// Create a new plain-text importer.
    pub fn new() -> Self{
        PlainTextImportFormat
    }
}
impl Default for PlainTextImportFormat{
    fn default() -> Self{
        Self::new()
    }
}
impl ImportFormat for PlainTextImportFormat{
    fn id(&self) -> &str{
        "plain_text"
    }
    fn supported_extensions(&self) -> Vec<String>{
        vec!["txt".to_string()]
    }
    fn import(&self, options: &ImportOptions) -> Result<Vec<ImportedCard>, CoreError>{
        let content=std::fs::read_to_string(&options.source_path)?;
        let now=chrono::Utc::now().naive_utc();
        let mut cards=Vec::new();
        for (i, line) in content.lines().enumerate(){
            let trimmed=line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#'){
                continue;
            }
            let card=Card{
                id: 0,
                deck_id: 0,
                spelling: trimmed.to_string(),
                data: WordEntry{
                    spelling: trimmed.to_string(),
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
    fn options(path: PathBuf) -> ImportOptions{
        ImportOptions{
            source_path: path,
            target_deck_id: "deck-1".to_string(),
            allow_duplicates: false,
            tag_prefix: None,
        }
    }
    #[test]
    fn id_and_extensions(){
        let fmt=PlainTextImportFormat::new();
        assert_eq!(fmt.id(), "plain_text");
        assert_eq!(fmt.supported_extensions(), vec!["txt".to_string()]);
    }
    #[expect(clippy::default_constructed_unit_structs, reason="exercising the Default impl required by the DI contract")]
    #[test]
    fn default_matches_new(){
        let a=PlainTextImportFormat::new();
        let b=PlainTextImportFormat::default();
        assert_eq!(a.id(), b.id());
        assert_eq!(a.supported_extensions(), b.supported_extensions());
    }
    #[test]
    fn imports_basic_wordlist(){
        let (_file, path)=write_temp("apple\nbanana\ncherry\n");
        let fmt=PlainTextImportFormat::new();
        let cards=fmt.import(&options(path)).expect("import ok");
        assert_eq!(cards.len(), 3);
        assert_eq!(cards[0].card.spelling, "apple");
        assert_eq!(cards[0].card.data.spelling, "apple");
        assert_eq!(cards[0].source_line, Some(1));
        assert_eq!(cards[1].card.spelling, "banana");
        assert_eq!(cards[1].source_line, Some(2));
        assert_eq!(cards[2].card.spelling, "cherry");
        assert_eq!(cards[2].source_line, Some(3));
        // Empty WordEntry beyond spelling.
        assert!(cards[0].card.data.pos_entries.is_empty());
        assert!(cards[0].card.data.examples.is_empty());
        // UUID is a valid v4 string.
        assert!(!cards[0].card.uuid.is_empty());
        // Card id is zero (DB will assign).
        assert_eq!(cards[0].card.id, 0);
        assert_eq!(cards[0].card.deck_id, 0);
    }
    #[test]
    fn skips_comment_lines(){
        let (_file, path)=write_temp("# header comment\napple\n# another\nbanana\n");
        let fmt=PlainTextImportFormat::new();
        let cards=fmt.import(&options(path)).expect("import ok");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].card.spelling, "apple");
        assert_eq!(cards[0].source_line, Some(2));
        assert_eq!(cards[1].card.spelling, "banana");
        assert_eq!(cards[1].source_line, Some(4));
    }
    #[test]
    fn skips_empty_lines(){
        let (_file, path)=write_temp("\napple\n\n   \nbanana\n");
        let fmt=PlainTextImportFormat::new();
        let cards=fmt.import(&options(path)).expect("import ok");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].card.spelling, "apple");
        assert_eq!(cards[1].card.spelling, "banana");
    }
    #[test]
    fn trims_whitespace_around_spelling(){
        let (_file, path)=write_temp("   apple   \n\tbanana\t\n");
        let fmt=PlainTextImportFormat::new();
        let cards=fmt.import(&options(path)).expect("import ok");
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].card.spelling, "apple");
        assert_eq!(cards[1].card.spelling, "banana");
    }
    #[test]
    fn empty_file_returns_empty_list(){
        let (_file, path)=write_temp("");
        let fmt=PlainTextImportFormat::new();
        let cards=fmt.import(&options(path)).expect("import ok");
        assert!(cards.is_empty());
    }
    #[test]
    fn only_comments_returns_empty_list(){
        let (_file, path)=write_temp("# only comments\n# here\n");
        let fmt=PlainTextImportFormat::new();
        let cards=fmt.import(&options(path)).expect("import ok");
        assert!(cards.is_empty());
    }
    #[test]
    fn missing_file_returns_io_error(){
        let fmt=PlainTextImportFormat::new();
        let opts=ImportOptions{
            source_path: PathBuf::from("/nonexistent/path/does-not-exist.txt"),
            target_deck_id: "deck-1".to_string(),
            allow_duplicates: false,
            tag_prefix: None,
        };
        let err=fmt.import(&opts);
        assert!(err.is_err());
        match err{
            Err(CoreError::Io(_))=>{},
            Err(other)=>panic!("expected Io error, got {:?}", other),
            Ok(_)=>panic!("expected error, got Ok"),
        }
    }
    #[test]
    fn is_object_safe(){
        let fmt: Box<dyn ImportFormat>=Box::new(PlainTextImportFormat::new());
        assert_eq!(fmt.id(), "plain_text");
        assert_eq!(fmt.supported_extensions(), vec!["txt".to_string()]);
    }
}
