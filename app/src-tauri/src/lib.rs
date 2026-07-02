//! Tauri backend bootstrap (PLAN.md §5.1, §5.2; AGENTS.md §5).
//!
//! This crate wires every core/engine service into the [`ServiceContainer`],
//! then registers the [`DatabaseRepository`], [`SessionRegistry`],
//! [`BackupManager`], and [`TtsDaemonManager`] as Tauri state alongside it.
//! Every `#[tauri::command]` in [`crate::commands`] is mounted in the
//! `invoke_handler` so the React frontend can call them via `invoke`.
//!
//! Startup order: `run()` builds the container → opens the SQLite pool →
//! migrates → manages all state on the Tauri app handle → mounts the
//! `invoke_handler`. Errors propagate to `main.rs` (no `expect()`).
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;
use word_memorizer_core::di::{ContainerBuilder, ServiceContainer};
use word_memorizer_core::error::CoreError;
use word_memorizer_core::events::EventBus;
use word_memorizer_core::models::word::WordEntry;
use word_memorizer_core::plugin::PluginManager;
use word_memorizer_core::traits::dictionary::{DictionaryService, LookupOptions};
use word_memorizer_engine::srs::Sm2Engine;
use word_memorizer_engine::tts::MockTtsEngine;
use crate::commands::backup::BackupManager;
use crate::commands::review::SessionRegistry;
use crate::db::DatabaseRepository;
use crate::ipc::TtsDaemonManager;
pub mod commands;
pub mod db;
pub mod ipc;
/// File name of the SQLite database inside the app data directory.
const DB_FILE_NAME: &str="word-memorizer.db";
/// Sub-directory under app data for backup snapshots.
const BACKUP_DIR_NAME: &str="backups";
/// Placeholder [`DictionaryService`] returning empty results.
///
/// Real dictionary engines (WordNet, ECDICT, CC-CEDICT) are deferred to a
/// later phase; this stub satisfies the mandatory `dictionary_service` slot
/// in [`ContainerBuilder`] so the container can be assembled at startup.
struct EmptyDictionaryService;
impl DictionaryService for EmptyDictionaryService{
    fn lookup_all(&self, _term: &str, _options: &LookupOptions) -> Result<Vec<WordEntry>, CoreError>{
        Ok(Vec::new())
    }
    fn list_engines(&self) -> Vec<String>{
        Vec::new()
    }
}
/// Assemble the [`ServiceContainer`] with default engines (SM-2 + mock TTS)
/// and an empty dictionary placeholder.
fn build_container(mods_dir: PathBuf) -> Result<ServiceContainer, CoreError>{
    let event_bus=Arc::new(EventBus::new());
    let plugin_manager=Arc::new(PluginManager::new(mods_dir, event_bus.clone()));
    let container=ContainerBuilder::new()
        .srs_engine(Box::new(Sm2Engine::new()))
        .tts_engine(Box::new(MockTtsEngine::new()))
        .dictionary_service(Box::new(EmptyDictionaryService))
        .event_bus(event_bus)
        .plugin_manager(plugin_manager)
        .build()?;
    Ok(container)
}
/// Build a SQLite connection URL for the database file at `db_path`.
fn sqlite_url(db_path: &std::path::Path) -> String{
    format!("sqlite://{}?mode=rwc", db_path.display())
}
/// Bootstrap the Tauri application with a fully-wired [`ServiceContainer`],
/// [`DatabaseRepository`], [`SessionRegistry`], [`BackupManager`], and
/// [`TtsDaemonManager`] managed as Tauri state.
///
/// Returns [`Result`] so startup errors propagate to `main.rs` instead of
/// panicking (AGENTS.md §12: no `expect()` in production code).
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> Result<(), Box<dyn std::error::Error>>{
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app|{
            let app_data_dir=app.path().app_data_dir()?;
            let mods_dir=app_data_dir.join("mods");
            std::fs::create_dir_all(&mods_dir)?;
            let db_path=app_data_dir.join(DB_FILE_NAME);
            let backup_dir=app_data_dir.join(BACKUP_DIR_NAME);
            std::fs::create_dir_all(&backup_dir)?;
            let container=build_container(mods_dir)?;
            let database_url=sqlite_url(&db_path);
            let repository=tauri::async_runtime::block_on(
                DatabaseRepository::new(&database_url)
            )?;
            let sessions=SessionRegistry::new();
            let backups=BackupManager::new(db_path, backup_dir);
            let tts_daemon=TtsDaemonManager::with_app_data_dir(&app_data_dir);
            app.manage(container);
            app.manage(repository);
            app.manage(sessions);
            app.manage(backups);
            app.manage(tts_daemon);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_di_health,
            commands::profile::create_profile,
            commands::profile::list_profiles,
            commands::profile::get_profile,
            commands::profile::update_profile,
            commands::profile::delete_profile,
            commands::deck::create_deck,
            commands::deck::list_decks,
            commands::deck::get_deck,
            commands::deck::update_deck,
            commands::deck::delete_deck,
            commands::card::create_card,
            commands::card::list_cards,
            commands::card::get_card,
            commands::card::update_card,
            commands::card::delete_card,
            commands::review::get_due_cards,
            commands::review::submit_review,
            commands::review::start_study_session,
            commands::review::submit_answer,
            commands::review::advance_session,
            commands::review::get_session_progress,
            commands::stats::get_stats,
            commands::stats::get_review_history,
            commands::stats::get_achievements,
            commands::import_export::import_cards,
            commands::import_export::export_cards,
            commands::tts::list_tts_voices,
            commands::tts::synthesize_speech,
            commands::tts::get_tts_health,
            commands::plugin::list_plugins,
            commands::plugin::enable_plugin,
            commands::plugin::disable_plugin,
            commands::plugin::reload_plugin,
            commands::backup::create_backup,
            commands::backup::list_backups,
            commands::backup::restore_backup,
            commands::i18n::get_all_strings,
            commands::i18n::list_locales
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}
/// Serializable health-check payload returned by [`get_di_health`].
#[derive(serde::Serialize)]
struct DiHealth{
    status: String,
    srs_engine: String,
    tts_engine: String,
}
/// Minimal health-check command verifying the container is wired and
/// accessible from Tauri IPC. Returns a [`DiHealth`] struct describing
/// the wired engines.
#[tauri::command]
fn get_di_health(_state: tauri::State<'_, ServiceContainer>) -> DiHealth{
    DiHealth{
        status: "healthy".to_string(),
        srs_engine: "Sm2Engine".to_string(),
        tts_engine: "MockTtsEngine".to_string(),
    }
}
