//! Import / export Tauri commands (PLAN.md §5.2, §14).
//!
//! Bridges the registered [`ImportFormat`] / [`ExportFormat`] strategies in
//! the [`ServiceContainer`] with the database. Imported cards are persisted
//! to the target deck; exported cards are written to the destination path.
use std::path::PathBuf;
use word_memorizer_core::di::ServiceContainer;
use word_memorizer_core::models::card::Card;
use word_memorizer_core::traits::{ExportOptions, ImportOptions};
use crate::db::DatabaseRepository;
/// Serializable view of an imported card with provenance metadata.
#[derive(serde::Serialize)]
pub struct ImportedCardDto{
    pub card: Card,
    pub source_line: Option<usize>,
    pub warnings: Vec<String>,
}
/// Import cards from `file_path` into `deck_id` using the registered
/// import format. Returns the parsed cards (also persisted to the DB).
#[tauri::command]
pub async fn import_cards(
    deck_id: String,
    file_path: String,
    _format_id: String,
    allow_duplicates: bool,
    container: tauri::State<'_, ServiceContainer>,
    db: tauri::State<'_, DatabaseRepository>,
) -> Result<Vec<ImportedCardDto>, String>{
    let import_format=container.import_format()
        .ok_or_else(|| "no import format registered".to_string())?;
    let options=ImportOptions{
        source_path: PathBuf::from(&file_path),
        target_deck_id: deck_id.clone(),
        allow_duplicates,
        tag_prefix: None,
    };
    let imported=import_format.import(&options).map_err(|e| e.to_string())?;
    let mut out=Vec::with_capacity(imported.len());
    for item in imported{
        let data_json=serde_json::to_string(&item.card.data).map_err(|e| e.to_string())?;
        let audio_json=serde_json::to_string(&item.card.audio_urls).map_err(|e| e.to_string())?;
        let image_json=serde_json::to_string(&item.card.image_urls).map_err(|e| e.to_string())?;
        db.create_card(&deck_id, &item.card.spelling, &data_json, &audio_json, &image_json)
            .await
            .map_err(|e| e.to_string())?;
        out.push(ImportedCardDto{
            card: item.card,
            source_line: item.source_line,
            warnings: item.warnings,
        });
    }
    Ok(out)
}
/// Export all cards from `deck_ids` to `destination_path` using the
/// registered export format. Returns the path written.
#[tauri::command]
pub async fn export_cards(
    deck_ids: Vec<String>,
    destination_path: String,
    _format_id: String,
    container: tauri::State<'_, ServiceContainer>,
    db: tauri::State<'_, DatabaseRepository>,
) -> Result<String, String>{
    let export_format=container.export_format()
        .ok_or_else(|| "no export format registered".to_string())?;
    let mut all_cards=Vec::new();
    let mut first_deck=None;
    for deck_id in &deck_ids{
        let deck=db.get_deck(deck_id).await
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("deck not found: {}", deck_id))?;
        if first_deck.is_none(){
            first_deck=Some(deck);
        }
        let cards=db.list_cards(deck_id).await.map_err(|e| e.to_string())?;
        all_cards.extend(cards);
    }
    let deck=first_deck.ok_or_else(|| "no decks found".to_string())?;
    let options=ExportOptions{
        destination_path: PathBuf::from(&destination_path),
        include_audio: false,
        include_images: false,
        deck_ids: deck_ids.clone(),
    };
    let path=export_format.export(&all_cards, &deck, &options).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}
