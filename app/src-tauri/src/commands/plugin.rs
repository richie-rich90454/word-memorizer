//! Plugin management Tauri commands (PLAN.md §5.2, §7).
//!
//! Lists loaded plugins from the [`PluginManager`] and exposes
//! enable/disable/reload stubs. Individual plugin lifecycle operations are
//! not yet implemented in the [`PluginManager`] stub; these commands return
//! a descriptive error until the plugin system phase adds the capability.
use word_memorizer_core::di::ServiceContainer;
/// Serializable plugin metadata for the frontend plugin list.
#[derive(serde::Serialize)]
pub struct PluginInfo{
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub is_loaded: bool,
}
/// List all loaded plugins from the [`PluginManager`].
#[tauri::command]
pub async fn list_plugins(
    container: tauri::State<'_, ServiceContainer>,
) -> Result<Vec<PluginInfo>, String>{
    let metas=container.plugin_manager().list_loaded();
    let out=metas.into_iter().map(|m| PluginInfo{
        id: m.id,
        name: m.name,
        version: m.version,
        author: m.author,
        description: m.description,
        is_loaded: true,
    }).collect();
    Ok(out)
}
/// Enable a plugin by ID (not yet implemented in the plugin manager stub).
#[tauri::command]
pub async fn enable_plugin(
    id: String,
    _container: tauri::State<'_, ServiceContainer>,
) -> Result<(), String>{
    Err(format!("enable_plugin('{}') is not implemented in this phase", id))
}
/// Disable a plugin by ID (not yet implemented in the plugin manager stub).
#[tauri::command]
pub async fn disable_plugin(
    id: String,
    _container: tauri::State<'_, ServiceContainer>,
) -> Result<(), String>{
    Err(format!("disable_plugin('{}') is not implemented in this phase", id))
}
/// Reload a plugin by ID (not yet implemented in the plugin manager stub).
#[tauri::command]
pub async fn reload_plugin(
    id: String,
    _container: tauri::State<'_, ServiceContainer>,
) -> Result<(), String>{
    Err(format!("reload_plugin('{}') is not implemented in this phase", id))
}
