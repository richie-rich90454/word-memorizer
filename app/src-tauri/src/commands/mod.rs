//! Tauri command modules (PLAN.md §5.2).
//!
//! Every command is an `async fn` decorated with `#[tauri::command]` that
//! receives a [`tauri::State`] of either [`DatabaseRepository`] or
//! [`ServiceContainer`] and returns `Result<T, String>`. Errors are stringified
//! so they cross IPC cleanly. Each submodule groups commands by domain.
pub mod profile;
pub mod deck;
pub mod card;
pub mod review;
pub mod stats;
pub mod import_export;
pub mod tts;
pub mod plugin;
pub mod backup;
pub mod i18n;
