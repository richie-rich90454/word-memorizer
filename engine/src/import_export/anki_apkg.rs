//! Anki `.apkg` import stub (PLAN.md §14, AGENTS.md §5.2).
//!
//! [`AnkiApkgImportFormat`] is a placeholder strategy. The full
//! implementation requires unzipping the `.apkg` archive and parsing the
//! embedded SQLite `collection.anki2` database; that work is deferred to a
//! future phase. Until then, callers receive a [`CoreError::InvalidInput`]
//! pointing them at the CSV or JSON wordlist formats.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::traits::import_export::{ImportFormat, ImportOptions, ImportedCard};
/// Anki `.apkg` importer stub.
///
/// Construct via [`AnkiApkgImportFormat::new`] or [`Default`]. The format id
/// is `"anki_apkg"` and the only supported extension is `"apkg"`. Calling
/// [`AnkiApkgImportFormat::import`] always returns
/// [`CoreError::InvalidInput`] advising callers to use CSV or JSON instead;
/// the real implementation (SQLite + zip extraction) is tracked under a
/// future phase.
pub struct AnkiApkgImportFormat;
impl AnkiApkgImportFormat{
    /// Create a new Anki `.apkg` importer stub.
    pub fn new() -> Self{
        AnkiApkgImportFormat
    }
}
impl Default for AnkiApkgImportFormat{
    fn default() -> Self{
        Self::new()
    }
}
impl ImportFormat for AnkiApkgImportFormat{
    fn id(&self) -> &str{
        "anki_apkg"
    }
    fn supported_extensions(&self) -> Vec<String>{
        vec!["apkg".to_string()]
    }
    fn import(&self, _options: &ImportOptions) -> Result<Vec<ImportedCard>, CoreError>{
        Err(CoreError::InvalidInput("Anki .apkg import not yet implemented. Use CSV or JSON format.".to_string()))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::path::PathBuf;
    fn options() -> ImportOptions{
        ImportOptions{
            source_path: PathBuf::from("deck.apkg"),
            target_deck_id: "deck-1".to_string(),
            allow_duplicates: false,
            tag_prefix: None,
        }
    }
    #[test]
    fn id_and_extensions(){
        let fmt=AnkiApkgImportFormat::new();
        assert_eq!(fmt.id(), "anki_apkg");
        assert_eq!(fmt.supported_extensions(), vec!["apkg".to_string()]);
    }
    #[test]
    fn import_returns_invalid_input_error(){
        let fmt=AnkiApkgImportFormat::new();
        let err=fmt.import(&options());
        assert!(err.is_err());
        match err{
            Err(CoreError::InvalidInput(msg))=>{
                assert!(msg.contains("Anki .apkg"), "msg={}", msg);
                assert!(msg.contains("CSV") || msg.contains("JSON"), "msg={}", msg);
            }
            Err(other)=>panic!("expected InvalidInput, got {:?}", other),
            Ok(_)=>panic!("expected error"),
        }
    }
    #[test]
    fn import_does_not_touch_filesystem(){
        // Even with a missing source path, the stub returns InvalidInput
        // rather than an Io error, proving it short-circuits.
        let opts=ImportOptions{
            source_path: PathBuf::from("/nonexistent/deck.apkg"),
            target_deck_id: "deck-1".to_string(),
            allow_duplicates: false,
            tag_prefix: None,
        };
        let err=AnkiApkgImportFormat::new().import(&opts);
        assert!(matches!(err, Err(CoreError::InvalidInput(_))));
    }
    #[test]
    fn is_object_safe(){
        let fmt: Box<dyn ImportFormat>=Box::new(AnkiApkgImportFormat::new());
        assert_eq!(fmt.id(), "anki_apkg");
        assert_eq!(fmt.supported_extensions(), vec!["apkg".to_string()]);
        assert!(fmt.import(&options()).is_err());
    }
}
