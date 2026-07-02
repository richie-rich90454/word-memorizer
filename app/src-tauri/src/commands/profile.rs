//! Profile-related Tauri commands (PLAN.md §5.2).
//!
//! Each command delegates to [`DatabaseRepository`] and returns the result
//! with errors stringified for clean IPC transport. The repository is
//! injected as Tauri state.
use crate::db::DatabaseRepository;
use word_memorizer_core::models::profile::Profile;
/// Create a new profile with `name`, `native_lang`, and `target_lang`.
#[tauri::command]
pub async fn create_profile(
    name: String,
    native_lang: String,
    target_lang: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<Profile, String>{
    state.create_profile(&name, &native_lang, &target_lang)
        .await
        .map_err(|e| e.to_string())
}
/// List every profile in the database.
#[tauri::command]
pub async fn list_profiles(
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<Vec<Profile>, String>{
    state.list_profiles()
        .await
        .map_err(|e| e.to_string())
}
/// Get a single profile by its domain ID.
#[tauri::command]
pub async fn get_profile(
    id: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<Option<Profile>, String>{
    state.get_profile(&id)
        .await
        .map_err(|e| e.to_string())
}
/// Update a profile's display name.
#[tauri::command]
pub async fn update_profile(
    id: String,
    name: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<(), String>{
    state.update_profile(&id, &name)
        .await
        .map_err(|e| e.to_string())
}
/// Delete a profile by ID (cascades to decks, cards, etc.).
#[tauri::command]
pub async fn delete_profile(
    id: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<(), String>{
    state.delete_profile(&id)
        .await
        .map_err(|e| e.to_string())
}
