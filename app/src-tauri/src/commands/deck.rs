//! Deck-related Tauri commands (PLAN.md §5.2).
//!
//! Each command delegates to [`DatabaseRepository`] for persistence. Decks
//! are scoped to a profile; the repository handles the foreign key.
use crate::db::DatabaseRepository;
use word_memorizer_core::models::deck::Deck;
/// Create a new deck under `profile_id`.
#[tauri::command]
pub async fn create_deck(
    profile_id: String,
    name: String,
    source_lang: String,
    target_lang: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<Deck, String>{
    state.create_deck(&profile_id, &name, &source_lang, &target_lang)
        .await
        .map_err(|e| e.to_string())
}
/// List all decks owned by `profile_id`.
#[tauri::command]
pub async fn list_decks(
    profile_id: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<Vec<Deck>, String>{
    state.list_decks(&profile_id)
        .await
        .map_err(|e| e.to_string())
}
/// Fetch a single deck by its domain ID.
#[tauri::command]
pub async fn get_deck(
    id: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<Option<Deck>, String>{
    state.get_deck(&id)
        .await
        .map_err(|e| e.to_string())
}
/// Update a deck's name.
#[tauri::command]
pub async fn update_deck(
    id: String,
    name: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<(), String>{
    state.update_deck(&id, &name)
        .await
        .map_err(|e| e.to_string())
}
/// Delete a deck by ID (cascades to cards).
#[tauri::command]
pub async fn delete_deck(
    id: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<(), String>{
    state.delete_deck(&id)
        .await
        .map_err(|e| e.to_string())
}
