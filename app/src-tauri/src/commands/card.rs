//! Card-related Tauri commands (PLAN.md §5.2).
//!
//! Each command delegates to [`DatabaseRepository`]. The `data`, `audio_urls`,
//! and `image_urls` parameters are JSON strings; the repository stores them
//! verbatim in the corresponding TEXT columns.
use crate::db::DatabaseRepository;
use word_memorizer_core::models::card::Card;
/// Create a new card under `deck_id`.
///
/// `data` is a JSON-serialized [`WordEntry`]; `audio_urls` and `image_urls`
/// are JSON arrays of strings (e.g. `["https://...", "https://..."]`).
#[tauri::command]
pub async fn create_card(
    deck_id: String,
    spelling: String,
    data: String,
    audio_urls: String,
    image_urls: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<Card, String>{
    state.create_card(&deck_id, &spelling, &data, &audio_urls, &image_urls)
        .await
        .map_err(|e| e.to_string())
}
/// List all cards in `deck_id`.
#[tauri::command]
pub async fn list_cards(
    deck_id: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<Vec<Card>, String>{
    state.list_cards(&deck_id)
        .await
        .map_err(|e| e.to_string())
}
/// Fetch a single card by its domain ID.
#[tauri::command]
pub async fn get_card(
    id: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<Option<Card>, String>{
    state.get_card(&id)
        .await
        .map_err(|e| e.to_string())
}
/// Update a card's spelling and JSON data.
#[tauri::command]
pub async fn update_card(
    id: String,
    spelling: String,
    data: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<(), String>{
    state.update_card(&id, &spelling, &data)
        .await
        .map_err(|e| e.to_string())
}
/// Delete a card by ID.
#[tauri::command]
pub async fn delete_card(
    id: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<(), String>{
    state.delete_card(&id)
        .await
        .map_err(|e| e.to_string())
}
