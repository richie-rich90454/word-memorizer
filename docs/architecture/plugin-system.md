# Plugin System

`word-memorizer` is extensible via dynamic plugins (`.so`/`.dll`/`.dylib`) that implement the `Plugin` trait defined in `core`. Every external extension — a new study mode, dictionary engine, TTS engine, or gamification rule — is a trait implementation exposed through `Plugin`, registered with the `PluginManager`, and given a `PluginContext` for event publication and persistent state. This realises the modding API described in [AGENTS.md §10](../../AGENTS.md) (Minecraft-style modding): plugin authors program only against the stable ABI in `core`, never against `engine` or the app.

Source: [`core/src/plugin/api.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/plugin/api.rs), [`core/src/plugin/context.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/plugin/context.rs), [`core/src/plugin/manager.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/plugin/manager.rs).

## `Plugin` trait

`Plugin` is the contract every dynamic extension implements. It is `Send+Sync` so plugin instances can live behind `Box<dyn Plugin>` inside the shared `PluginManager`.

```rust
pub trait Plugin: Send+Sync{
    fn meta(&self) -> PluginMeta;
    fn on_load(&self) -> Result<(), CoreError>;
    fn on_unload(&self) -> Result<(), CoreError>;
    fn extensions(&self) -> Vec<String>;
}
```

- `meta()` — returns this plugin's static `PluginMeta`.
- `on_load()` — called once when the plugin is loaded by the `PluginManager`.
- `on_unload()` — called once when the plugin is unloaded (shutdown or disable).
- `extensions()` — identifiers of extension points this plugin provides (e.g. `["study_mode:tone_drill"]`), used by the manager to route registration.

## `PluginMeta`

Static metadata describing a plugin. All fields are plain `String`/`Option<String>` so the struct is `Debug + Clone + Default`.

```rust
#[derive(Debug, Clone, Default)]
pub struct PluginMeta{
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub homepage: Option<String>,
    pub license: Option<String>,
}
```

## `PluginContext`

A fresh `PluginContext` is built by the `PluginManager` for each plugin and handed to `Plugin::on_load`. It exposes the shared `EventBus`, the plugin's data directory, and plugin-specific configuration loaded from app settings. Plugins emit domain events through `PluginContext::emit`, which forwards to the shared bus.

```rust
pub struct PluginContext{
    pub event_bus: Arc<EventBus>,
    pub data_dir: PathBuf,
    pub config: serde_json::Value,
}
impl PluginContext{
    pub fn new(event_bus: Arc<EventBus>, data_dir: PathBuf, config: serde_json::Value) -> Self{
        PluginContext{ event_bus, data_dir, config }
    }
    pub fn emit(&self, event: Event){
        self.event_bus.publish(event);
    }
}
```

Because `emit` goes through the central `EventBus`, plugins and core services remain decoupled — a plugin can react to `ReviewCompleted` or publish `Custom` events without importing engine internals.

## `PluginManager`

`PluginManager` is the in-process registry and lifecycle manager. It scans `mods_dir` for candidate dynamic-library files, tracks already-registered `Box<dyn Plugin>` instances behind a `RwLock`, and emits `Event::PluginLoaded` whenever a plugin is registered.

```rust
pub struct PluginManager{
    mods_dir: PathBuf,
    event_bus: Arc<EventBus>,
    loaded: std::sync::RwLock<Vec<Box<dyn Plugin>>>,
}
impl PluginManager{
    pub fn new(mods_dir: PathBuf, event_bus: Arc<EventBus>) -> Self{
        PluginManager{ mods_dir, event_bus, loaded: std::sync::RwLock::new(Vec::new()) }
    }
    pub fn mods_dir(&self) -> &Path{
        &self.mods_dir
    }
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
    pub fn register(&self, plugin: Box<dyn Plugin>) -> Result<(), CoreError>{
        let plugin_id=plugin.meta().id;
        plugin.on_load()?;
        let mut guard=self.loaded.write().unwrap_or_else(|e| e.into_inner());
        guard.push(plugin);
        drop(guard);
        self.event_bus.publish(Event::PluginLoaded{ plugin_id });
        Ok(())
    }
    pub fn loaded_count(&self) -> usize{
        self.loaded.read().map(|g| g.len()).unwrap_or(0)
    }
    pub fn list_loaded(&self) -> Vec<PluginMeta>{
        let guard=self.loaded.read().unwrap_or_else(|e| e.into_inner());
        guard.iter().map(|p| p.meta()).collect()
    }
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
fn is_dynamic_lib_extension(ext: &str) -> bool{
    ext=="so" || ext=="dll" || ext=="dylib"
}
```

`list_candidate_files` recognises all three dynamic-library suffixes (`.so`, `.dll`, `.dylib`) on every platform, so tests and cross-platform scanning behave identically. `register` calls `on_load` first and returns the load error without storing the plugin if it fails. `unload_all` drains the registry, calls `on_unload` on each plugin, collects per-plugin errors, and joins them into a single `CoreError::Plugin` if any occurred — the registry is always emptied regardless of unload failures.

## Usage example

A minimal plugin registers itself with the manager, and the manager emits the lifecycle event:

```rust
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
let bus=Arc::new(EventBus::new());
let manager=PluginManager::new(PathBuf::from("mods"), bus);
manager.register(Box::new(DummyPlugin)).expect("register");
assert_eq!(manager.loaded_count(), 1);
manager.unload_all().expect("unload_all");
assert_eq!(manager.loaded_count(), 0);
```

## `abi_stable` integration (future)

Phase 0 ships `Plugin` as a plain `Send+Sync` trait so the DI container and `PluginManager` can hold `Box<dyn Plugin>` and the rest of the DI pipeline can be wired and tested in-process. The `#[abi_stable::sabi_trait]` decoration that enables loading `.so`/`.dll`/`.dylib` plugins across compiler versions is deferred to the plugin-system phase because `CoreError` and `PluginMeta` currently use `String` (not ABI-stable `RString`). The source already carries the marker comment:

```rust
// TODO(plugin-system): re-decorate with #[abi_stable::sabi_trait] for dynamic loading
pub trait Plugin: Send+Sync{
    // ...
}
```

When that phase lands, plugins compiled against `core`'s plugin ABI will load into any app version with a matching ABI, satisfying the binary-compatibility guarantee from the [architecture overview](./overview.md).

## Cross-links

- [Architecture Overview](./overview.md) — workspace layout and the plugin dependency flow (`plugins/*` depend only on `core`).
- [DI Container](./di-container.md) — how `PluginManager` is wired into `ServiceContainer` as a mandatory `Arc<PluginManager>` field.
- [AGENTS.md §10](../../AGENTS.md) — the plugin / modding system rules.
