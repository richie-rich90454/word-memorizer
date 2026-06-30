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
/// Bootstrap the Tauri application with a fully-wired [`ServiceContainer`].
///
/// The container is built in the `setup` hook and managed as Tauri state so
/// every `#[tauri::command]` can receive `tauri::State<'_, ServiceContainer>`.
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
            let container=build_container(mods_dir)?;
            app.manage(container);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_di_health])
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
