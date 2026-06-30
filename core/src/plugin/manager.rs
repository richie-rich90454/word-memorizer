//! `PluginManager` stub (PLAN.md §7.2, AGENTS.md §5).
//!
//! Phase 0 ships a manager that scans the `mods/` directory for candidate
//! dynamic-library files and tracks already-registered `Box<dyn Plugin>`
//! instances. Actual `.so`/`.dll`/`.dylib` loading via `libloading` is
//! deferred to the plugin-system phase; for now plugins are registered
//! in-process so the rest of the DI pipeline can be wired and tested.
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use crate::error::CoreError;
use crate::events::Event;
use crate::events::EventBus;
use crate::plugin::Plugin;
use crate::plugin::PluginMeta;
/// In-process registry and lifecycle manager for plugins.
///
/// Holds the shared [`EventBus`] so it can emit [`Event::PluginLoaded`] when a
/// plugin is registered, and a `mods_dir` it scans for candidate library files.
/// The loaded plugins are stored behind a [`std::sync::RwLock`] so multiple
/// readers can enumerate them via [`PluginManager::list_loaded`].
pub struct PluginManager{
    mods_dir: PathBuf,
    event_bus: Arc<EventBus>,
    loaded: std::sync::RwLock<Vec<Box<dyn Plugin>>>,
}
impl PluginManager{
    /// Construct a new manager pointing at `mods_dir` and publishing lifecycle
    /// events to `event_bus`.
    pub fn new(mods_dir: PathBuf, event_bus: Arc<EventBus>) -> Self{
        PluginManager{ mods_dir, event_bus, loaded: std::sync::RwLock::new(Vec::new()) }
    }
    /// Directory this manager scans for candidate plugin files.
    pub fn mods_dir(&self) -> &Path{
        &self.mods_dir
    }
    /// Scan [`PluginManager::mods_dir`] for files whose extension matches a
    /// dynamic-library suffix (`.so`, `.dll`, `.dylib`).
    ///
    /// Returns an empty `Vec` if the directory does not exist. All three
    /// extensions are recognised on every platform so that tests and cross-
    /// platform scanning behave identically.
    pub fn list_candidate_files(&self) -> Result<Vec<PathBuf>, CoreError>{
        if !self.mods_dir.exists(){
            return Ok(Vec::new());
        }
        let mut files=Vec::new();
        for entry in std::fs::read_dir(&self.mods_dir)?{
            let entry=entry?;
            let path=entry.path();
            if let Some(ext)=path.extension().and_then(|e| e.to_str()){
                if is_dynamic_lib_extension(ext){
                    files.push(path);
                }
            }
        }
        Ok(files)
    }
    /// Register `plugin`: call its `on_load`, store it, and emit
    /// [`Event::PluginLoaded`]. Returns the load error without storing the
    /// plugin if `on_load` fails.
    pub fn register(&self, plugin: Box<dyn Plugin>) -> Result<(), CoreError>{
        let plugin_id=plugin.meta().id;
        plugin.on_load()?;
        let mut guard=self.loaded.write().unwrap_or_else(|e| e.into_inner());
        guard.push(plugin);
        drop(guard);
        self.event_bus.publish(Event::PluginLoaded{ plugin_id });
        Ok(())
    }
    /// Number of currently loaded plugins.
    pub fn loaded_count(&self) -> usize{
        self.loaded.read().map(|g| g.len()).unwrap_or(0)
    }
    /// Metadata of every currently loaded plugin.
    pub fn list_loaded(&self) -> Vec<PluginMeta>{
        let guard=self.loaded.read().unwrap_or_else(|e| e.into_inner());
        guard.iter().map(|p| p.meta()).collect()
    }
    /// Call `on_unload` on every loaded plugin and clear the registry.
    ///
    /// Errors from individual plugins are collected and, if any occurred,
    /// returned as a single [`CoreError::Plugin`] joining their messages. The
    /// registry is always emptied regardless of unload failures.
    pub fn unload_all(&self) -> Result<(), CoreError>{
        let drained: Vec<Box<dyn Plugin>>={
            let mut guard=self.loaded.write().unwrap_or_else(|e| e.into_inner());
            guard.drain(..).collect()
        };
        let mut errors: Vec<String>=Vec::new();
        for plugin in drained{
            if let Err(e)=plugin.on_unload(){
                errors.push(e.to_string());
            }
        }
        if errors.is_empty(){
            Ok(())
        }
        else{
            Err(CoreError::Plugin(errors.join("; ")))
        }
    }
}
/// Whether `ext` (without the leading dot) is a recognised dynamic-library
/// suffix on any supported platform.
fn is_dynamic_lib_extension(ext: &str) -> bool{
    ext=="so" || ext=="dll" || ext=="dylib"
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::events::EventHandler;
    use std::sync::Mutex;
    struct DummyPlugin;
    impl Plugin for DummyPlugin{
        fn meta(&self) -> PluginMeta{
            PluginMeta{ id: "dummy_plugin".to_string(), name: "Dummy".to_string(), ..Default::default() }
        }
        fn on_load(&self) -> Result<(), CoreError>{
            Ok(())
        }
        fn on_unload(&self) -> Result<(), CoreError>{
            Ok(())
        }
        fn extensions(&self) -> Vec<String>{
            Vec::new()
        }
    }
    struct FailingUnloadPlugin;
    impl Plugin for FailingUnloadPlugin{
        fn meta(&self) -> PluginMeta{
            PluginMeta{ id: "failing".to_string(), ..Default::default() }
        }
        fn on_load(&self) -> Result<(), CoreError>{
            Ok(())
        }
        fn on_unload(&self) -> Result<(), CoreError>{
            Err(CoreError::Plugin("boom".to_string()))
        }
        fn extensions(&self) -> Vec<String>{
            Vec::new()
        }
    }
    #[test]
    fn list_candidate_files_finds_dynamic_lib(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mods_dir=dir.path().to_path_buf();
        std::fs::write(mods_dir.join("fake.so"), b"").expect("write");
        std::fs::write(mods_dir.join("readme.txt"), b"").expect("write");
        let manager=PluginManager::new(mods_dir, Arc::new(EventBus::new()));
        let files=manager.list_candidate_files().expect("list");
        assert_eq!(files.len(), 1);
        assert!(files[0].to_string_lossy().ends_with("fake.so"));
    }
    #[test]
    fn list_candidate_files_recognises_all_platform_extensions(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mods_dir=dir.path().to_path_buf();
        std::fs::write(mods_dir.join("a.so"), b"").expect("write");
        std::fs::write(mods_dir.join("b.dll"), b"").expect("write");
        std::fs::write(mods_dir.join("c.dylib"), b"").expect("write");
        let manager=PluginManager::new(mods_dir, Arc::new(EventBus::new()));
        let files=manager.list_candidate_files().expect("list");
        assert_eq!(files.len(), 3);
    }
    #[test]
    fn list_candidate_files_empty_dir_returns_empty(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mods_dir=dir.path().to_path_buf();
        let manager=PluginManager::new(mods_dir, Arc::new(EventBus::new()));
        let files=manager.list_candidate_files().expect("list");
        assert!(files.is_empty());
    }
    #[test]
    fn list_candidate_files_nonexistent_dir_returns_empty(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mods_dir=dir.path().join("does_not_exist");
        let manager=PluginManager::new(mods_dir, Arc::new(EventBus::new()));
        let files=manager.list_candidate_files().expect("list");
        assert!(files.is_empty());
    }
    #[test]
    fn register_loads_plugin_and_emits_event(){
        let bus=Arc::new(EventBus::new());
        let captured=Arc::new(Mutex::new(Vec::new()));
        let captured_clone=captured.clone();
        let handler: EventHandler=Arc::new(move |event|{
            captured_clone.lock().expect("lock").push(event);
        });
        bus.subscribe(handler);
        let manager=PluginManager::new(PathBuf::from("mods"), bus);
        assert_eq!(manager.loaded_count(), 0);
        manager.register(Box::new(DummyPlugin)).expect("register");
        assert_eq!(manager.loaded_count(), 1);
        let received=captured.lock().expect("lock");
        assert_eq!(received.len(), 1);
        match &received[0]{
            Event::PluginLoaded{ plugin_id }=>{
                assert_eq!(plugin_id, "dummy_plugin");
            }
            _=>{
                panic!("expected PluginLoaded event");
            }
        }
    }
    #[test]
    fn list_loaded_returns_plugin_metas(){
        let manager=PluginManager::new(PathBuf::from("mods"), Arc::new(EventBus::new()));
        manager.register(Box::new(DummyPlugin)).expect("register");
        let metas=manager.list_loaded();
        assert_eq!(metas.len(), 1);
        assert_eq!(metas[0].id, "dummy_plugin");
    }
    #[test]
    fn unload_all_unloads_plugins_and_clears_registry(){
        let manager=PluginManager::new(PathBuf::from("mods"), Arc::new(EventBus::new()));
        manager.register(Box::new(DummyPlugin)).expect("register");
        assert_eq!(manager.loaded_count(), 1);
        manager.unload_all().expect("unload_all");
        assert_eq!(manager.loaded_count(), 0);
    }
    #[test]
    fn unload_all_returns_err_when_on_unload_fails(){
        let manager=PluginManager::new(PathBuf::from("mods"), Arc::new(EventBus::new()));
        manager.register(Box::new(FailingUnloadPlugin)).expect("register");
        let result=manager.unload_all();
        assert!(result.is_err());
        assert_eq!(manager.loaded_count(), 0);
    }
    #[test]
    fn mods_dir_accessor_returns_configured_path(){
        let manager=PluginManager::new(PathBuf::from("custom_mods"), Arc::new(EventBus::new()));
        assert_eq!(manager.mods_dir(), Path::new("custom_mods"));
    }
}
