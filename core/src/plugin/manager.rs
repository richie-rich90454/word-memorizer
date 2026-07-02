//! `PluginManager` (PLAN.md §7.2, AGENTS.md §5).
//!
//! Manages two kinds of plugins:
//! - **In-process** plugins registered via [`PluginManager::register`]: a
//!   `Box<dyn Plugin>` handed directly to the manager. Used by engine
//!   defaults and tests.
//! - **Dynamic** plugins loaded via [`PluginManager::load_plugin`] (or in
//!   bulk via [`PluginManager::scan_and_load`]): `.so`/`.dll`/`.dylib`
//!   libraries loaded with `libloading` through the C ABI defined in
//!   [`crate::plugin::abi`].
//!
//! Both kinds share the same [`EventBus`]: the manager emits
//! [`Event::PluginLoaded`] whenever a plugin of either kind is loaded.
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use crate::error::CoreError;
use crate::events::Event;
use crate::events::EventBus;
use crate::plugin::LoadedPlugin;
use crate::plugin::Plugin;
use crate::plugin::PluginManifest;
use crate::plugin::PluginMeta;
/// Snapshot of a successfully loaded dynamic plugin, returned by
/// [`PluginManager::scan_and_load`].
#[derive(Debug, Clone)]
pub struct PluginInfo{
    /// Plugin identifier (copied from the manifest).
    pub id: String,
    /// Path to the dynamic library that was loaded.
    pub library_path: PathBuf,
    /// Parsed manifest describing the plugin.
    pub manifest: PluginManifest,
}
/// In-process and dynamic plugin registry and lifecycle manager.
///
/// Holds the shared [`EventBus`] so it can emit [`Event::PluginLoaded`] when a
/// plugin is registered, and a `mods_dir` it scans for candidate library files.
/// Both registries are stored behind [`std::sync::RwLock`] so multiple readers
/// can enumerate them.
pub struct PluginManager{
    mods_dir: PathBuf,
    event_bus: Arc<EventBus>,
    loaded: std::sync::RwLock<Vec<Box<dyn Plugin>>>,
    dynamic: std::sync::RwLock<Vec<DynamicEntry>>,
}
/// Internal record pairing a [`LoadedPlugin`] with the manifest that
/// described it. Stored behind the `dynamic` [`RwLock`](std::sync::RwLock).
struct DynamicEntry{
    manifest: PluginManifest,
    loaded: LoadedPlugin,
}
impl PluginManager{
    /// Construct a new manager pointing at `mods_dir` and publishing lifecycle
    /// events to `event_bus`.
    pub fn new(mods_dir: PathBuf, event_bus: Arc<EventBus>) -> Self{
        PluginManager{
            mods_dir,
            event_bus,
            loaded: std::sync::RwLock::new(Vec::new()),
            dynamic: std::sync::RwLock::new(Vec::new()),
        }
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
    /// Number of currently registered in-process plugins.
    pub fn loaded_count(&self) -> usize{
        self.loaded.read().map(|g| g.len()).unwrap_or(0)
    }
    /// Metadata of every currently registered in-process plugin.
    pub fn list_loaded(&self) -> Vec<PluginMeta>{
        let guard=self.loaded.read().unwrap_or_else(|e| e.into_inner());
        guard.iter().map(|p| p.meta()).collect()
    }
    /// Load the dynamic library at `lib_path` and register it as a dynamic
    /// plugin. The library must export `word_memorizer_plugin_create` per the
    /// C ABI convention. `manifest` is stored alongside the plugin for later
    /// inspection (see [`PluginManager::loaded_plugins`]).
    ///
    /// The plugin's `on_load` is called before the write lock is acquired so
    /// that handlers reacting to the emitted [`Event::PluginLoaded`] can
    /// safely query the manager without dead-locking. The [`Event::PluginLoaded`]
    /// payload uses `manifest.id` so that the externally-visible identity
    /// always matches the manifest.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Config`] if the library or its entry symbol cannot
    /// be loaded. Returns whatever error `on_load` produces without storing
    /// the plugin.
    pub fn load_plugin(&self, lib_path: &Path, manifest: &PluginManifest) -> Result<(), CoreError>{
        let loaded=crate::plugin::abi::load_plugin(lib_path)?;
        let plugin_id=manifest.id.clone();
        loaded.plugin.on_load()?;
        {
            let mut guard=self.dynamic.write().unwrap_or_else(|e| e.into_inner());
            guard.push(DynamicEntry{ manifest: manifest.clone(), loaded });
        }
        self.event_bus.publish(Event::PluginLoaded{ plugin_id });
        Ok(())
    }
    /// Scan [`PluginManager::mods_dir`] for per-plugin subdirectories and load
    /// each one. A valid plugin subdirectory contains:
    /// - a `plugin.json` file (parsed as [`PluginManifest`]), and
    /// - at least one `.so`/`.dll`/`.dylib` file (the first match is loaded).
    ///
    /// Returns the [`PluginInfo`] for every plugin that loaded successfully.
    /// Subdirectories that lack a manifest, lack a library, or whose library
    /// fails to load are silently skipped so a single broken plugin does not
    /// prevent the others from loading. Returns an empty `Vec` if
    /// [`PluginManager::mods_dir`] does not exist.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Io`] only if `mods_dir` exists but cannot be read.
    pub fn scan_and_load(&self) -> Result<Vec<PluginInfo>, CoreError>{
        if !self.mods_dir.exists(){
            return Ok(Vec::new());
        }
        let mut infos=Vec::new();
        for entry in std::fs::read_dir(&self.mods_dir)?{
            let entry=entry?;
            let path=entry.path();
            if !path.is_dir(){
                continue;
            }
            let manifest_path=path.join("plugin.json");
            if !manifest_path.exists(){
                continue;
            }
            let manifest=match PluginManifest::from_json_file(&manifest_path){
                Ok(m)=>m,
                Err(_)=>{
                    continue;
                }
            };
            let lib_path=match find_dynamic_lib_in_dir(&path){
                Some(p)=>p,
                None=>{
                    continue;
                }
            };
            match self.load_plugin(&lib_path, &manifest){
                Ok(())=>{
                    infos.push(PluginInfo{
                        id: manifest.id.clone(),
                        library_path: lib_path,
                        manifest,
                    });
                }
                Err(_)=>{
                    continue;
                }
            }
        }
        Ok(infos)
    }
    /// Identifiers of every currently loaded dynamic plugin (in declaration
    /// order). Returns owned [`String`]s because the IDs live behind the
    /// internal [`RwLock`](std::sync::RwLock) and cannot be borrowed out.
    /// The IDs come from each plugin's [`PluginManifest`], which is the
    /// externally-visible identity declared by the plugin author.
    pub fn loaded_plugins(&self) -> Vec<String>{
        let guard=self.dynamic.read().unwrap_or_else(|e| e.into_inner());
        guard.iter().map(|e| e.manifest.id.clone()).collect()
    }
    /// Number of currently loaded dynamic plugins.
    pub fn plugin_count(&self) -> usize{
        self.dynamic.read().map(|g| g.len()).unwrap_or(0)
    }
    /// Unload the dynamic plugin whose id matches `id`. Calls `on_unload`,
    /// then drops both the plugin trait object and the loaded library (in
    /// that order, per [`LoadedPlugin`]'s field-order drop).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::NotFound`] if no dynamic plugin with `id` is
    /// currently loaded. Returns whatever error `on_unload` produces — the
    /// plugin is still removed from the registry in that case.
    pub fn unload_plugin(&self, id: &str) -> Result<(), CoreError>{
        let entry={
            let mut guard=self.dynamic.write().unwrap_or_else(|e| e.into_inner());
            let idx=guard.iter().position(|e| e.manifest.id==id);
            match idx{
                Some(i)=>{
                    let removed=guard.remove(i);
                    drop(guard);
                    removed
                }
                None=>{
                    return Err(CoreError::NotFound(format!("Plugin '{}' not loaded", id)));
                }
            }
        };
        entry.loaded.plugin.on_unload()?;
        Ok(())
    }
    /// Call `on_unload` on every loaded plugin (both in-process and dynamic)
    /// and clear both registries. Drops the loaded libraries for dynamic
    /// plugins.
    ///
    /// Errors from individual plugins are collected and, if any occurred,
    /// returned as a single [`CoreError::Plugin`] joining their messages. The
    /// registries are always emptied regardless of unload failures.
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
        let dynamic_drained: Vec<DynamicEntry>={
            let mut guard=self.dynamic.write().unwrap_or_else(|e| e.into_inner());
            guard.drain(..).collect()
        };
        for entry in dynamic_drained{
            if let Err(e)=entry.loaded.plugin.on_unload(){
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
/// Return the path of the first `.so`/`.dll`/`.dylib` file directly inside
/// `dir`, or `None` if there is no such file. Subdirectories of `dir` are
/// not descended into.
fn find_dynamic_lib_in_dir(dir: &Path) -> Option<PathBuf>{
    let entries=std::fs::read_dir(dir).ok()?;
    for entry in entries{
        let path=entry.ok()?.path();
        if let Some(ext)=path.extension().and_then(|e| e.to_str()){
            if is_dynamic_lib_extension(ext){
                return Some(path);
            }
        }
    }
    None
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
    #[test]
    fn scan_and_load_nonexistent_dir_returns_empty(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mods_dir=dir.path().join("does_not_exist");
        let manager=PluginManager::new(mods_dir, Arc::new(EventBus::new()));
        let infos=manager.scan_and_load().expect("scan_and_load");
        assert!(infos.is_empty());
        assert_eq!(manager.plugin_count(), 0);
        assert!(manager.loaded_plugins().is_empty());
    }
    #[test]
    fn scan_and_load_empty_dir_returns_empty(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mods_dir=dir.path().to_path_buf();
        let manager=PluginManager::new(mods_dir, Arc::new(EventBus::new()));
        let infos=manager.scan_and_load().expect("scan_and_load");
        assert!(infos.is_empty());
    }
    #[test]
    fn scan_and_load_skips_subdir_without_manifest(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mods_dir=dir.path().to_path_buf();
        let subdir=mods_dir.join("no_manifest");
        std::fs::create_dir(&subdir).expect("create_dir");
        std::fs::write(subdir.join("tone_drill.so"), b"").expect("write");
        let manager=PluginManager::new(mods_dir, Arc::new(EventBus::new()));
        let infos=manager.scan_and_load().expect("scan_and_load");
        assert!(infos.is_empty());
    }
    #[test]
    fn scan_and_load_skips_subdir_without_library(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mods_dir=dir.path().to_path_buf();
        let subdir=mods_dir.join("no_lib");
        std::fs::create_dir(&subdir).expect("create_dir");
        let manifest=r#"{
            "id":"no-lib",
            "name":"No Lib",
            "version":"0.1.0",
            "author":"test",
            "description":"d",
            "entry_point":"word_memorizer_plugin_create",
            "destroy_point":"word_memorizer_plugin_destroy"
        }"#;
        std::fs::write(subdir.join("plugin.json"), manifest).expect("write");
        let manager=PluginManager::new(mods_dir, Arc::new(EventBus::new()));
        let infos=manager.scan_and_load().expect("scan_and_load");
        assert!(infos.is_empty());
    }
    #[test]
    fn scan_and_load_skips_subdir_with_invalid_manifest(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mods_dir=dir.path().to_path_buf();
        let subdir=mods_dir.join("bad_manifest");
        std::fs::create_dir(&subdir).expect("create_dir");
        std::fs::write(subdir.join("plugin.json"), b"{ not valid json").expect("write");
        std::fs::write(subdir.join("tone_drill.so"), b"").expect("write");
        let manager=PluginManager::new(mods_dir, Arc::new(EventBus::new()));
        let infos=manager.scan_and_load().expect("scan_and_load");
        assert!(infos.is_empty());
    }
    #[test]
    fn scan_and_load_skips_subdir_with_unloadable_library(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mods_dir=dir.path().to_path_buf();
        let subdir=mods_dir.join("bad_lib");
        std::fs::create_dir(&subdir).expect("create_dir");
        let manifest=r#"{
            "id":"bad-lib",
            "name":"Bad Lib",
            "version":"0.1.0",
            "author":"test",
            "description":"d",
            "entry_point":"word_memorizer_plugin_create",
            "destroy_point":"word_memorizer_plugin_destroy"
        }"#;
        std::fs::write(subdir.join("plugin.json"), manifest).expect("write");
        // Not a real .so: libloading will fail to load it.
        std::fs::write(subdir.join("bad.so"), b"not a real shared library").expect("write");
        let manager=PluginManager::new(mods_dir, Arc::new(EventBus::new()));
        let infos=manager.scan_and_load().expect("scan_and_load");
        assert!(infos.is_empty());
    }
    #[test]
    fn unload_plugin_returns_not_found_for_unknown_id(){
        let manager=PluginManager::new(PathBuf::from("mods"), Arc::new(EventBus::new()));
        let result=manager.unload_plugin("does-not-exist");
        assert!(result.is_err());
        match result{
            Err(CoreError::NotFound(_))=>{
                // expected
            }
            other=>{
                panic!("expected CoreError::NotFound, got {:?}", other);
            }
        }
    }
    #[test]
    fn plugin_count_starts_at_zero(){
        let manager=PluginManager::new(PathBuf::from("mods"), Arc::new(EventBus::new()));
        assert_eq!(manager.plugin_count(), 0);
        assert!(manager.loaded_plugins().is_empty());
    }
    #[test]
    fn find_dynamic_lib_in_dir_returns_none_for_empty_dir(){
        let dir=tempfile::tempdir().expect("tempdir");
        assert!(find_dynamic_lib_in_dir(dir.path()).is_none());
    }
    #[test]
    fn find_dynamic_lib_in_dir_returns_first_match(){
        let dir=tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("a.so"), b"").expect("write");
        std::fs::write(dir.path().join("b.dll"), b"").expect("write");
        let found=find_dynamic_lib_in_dir(dir.path()).expect("found");
        let name=found.file_name().and_then(|n| n.to_str()).unwrap_or("");
        assert!(name=="a.so" || name=="b.dll", "got {}", name);
    }
}
