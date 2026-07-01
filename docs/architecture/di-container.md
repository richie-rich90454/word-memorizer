# DI Container

`word-memorizer` assembles every core service into a single immutable `ServiceContainer` built at startup via the consuming-builder `ContainerBuilder`. The container is the only application context: it holds `Box<dyn Trait>` objects for each strategy interface plus the shared `EventBus` and `PluginManager`. This realises the strict OOP contract from [AGENTS.md §5](../../AGENTS.md): no global state, dependency injection via constructors, and a Service Locator used only at the top level (Tauri commands, plugin initialisation).

Source: [`core/src/di/container.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/di/container.rs), [`core/src/di/provider.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/di/provider.rs).

## `ServiceContainer`

`ServiceContainer` is constructed exclusively by `ContainerBuilder::build`. Once built it is immutable; services are retrieved through getter methods returning `&dyn Trait` (or `Option<&dyn Trait>` for optional services). All fields are private so callers depend only on trait objects, never concrete types.

```rust
pub struct ServiceContainer{
    srs_engine: Box<dyn SrsEngine>,
    tts_engine: Box<dyn TtsEngine>,
    dictionary_service: Box<dyn DictionaryService>,
    study_mode: Option<Box<dyn StudyMode>>,
    import_format: Option<Box<dyn ImportFormat>>,
    export_format: Option<Box<dyn ExportFormat>>,
    sentence_processor: Option<Box<dyn SentenceProcessor>>,
    gamification_rule: Option<Box<dyn GamificationRule>>,
    card_renderer: Option<Box<dyn CardRenderer>>,
    morphology_analyzer: Option<Box<dyn MorphologyAnalyzer>>,
    plugin_manager: Arc<PluginManager>,
    event_bus: Arc<EventBus>,
}
```

Getters return the trait object behind a reference:

```rust
impl ServiceContainer{
    pub fn srs_engine(&self) -> &dyn SrsEngine{
        &*self.srs_engine
    }
    pub fn tts_engine(&self) -> &dyn TtsEngine{
        &*self.tts_engine
    }
    pub fn dictionary_service(&self) -> &dyn DictionaryService{
        &*self.dictionary_service
    }
    pub fn study_mode(&self) -> Option<&dyn StudyMode>{
        self.study_mode.as_deref()
    }
    pub fn plugin_manager(&self) -> &Arc<PluginManager>{
        &self.plugin_manager
    }
    pub fn event_bus(&self) -> &Arc<EventBus>{
        &self.event_bus
    }
}
```

## `ContainerBuilder`

`ContainerBuilder` is the consuming builder: each setter takes `mut self`, sets one service, and returns `self` so calls chain. `build()` validates the mandatory services and fails with `CoreError::Config` naming the first missing service. Optional services default to `None`.

### Required vs optional services

| Service | Required | Slot |
|---------|----------|------|
| `SrsEngine` | yes | `srs_engine` |
| `TtsEngine` | yes | `tts_engine` |
| `DictionaryService` | yes | `dictionary_service` |
| `EventBus` | yes | `event_bus` |
| `PluginManager` | yes | `plugin_manager` |
| `StudyMode` | no | `study_mode` |
| `ImportFormat` | no | `import_format` |
| `ExportFormat` | no | `export_format` |
| `SentenceProcessor` | no | `sentence_processor` |
| `GamificationRule` | no | `gamification_rule` |
| `CardRenderer` | no | `card_renderer` |
| `MorphologyAnalyzer` | no | `morphology_analyzer` |

Setter example and the validating `build`:

```rust
impl ContainerBuilder{
    pub fn srs_engine(mut self, engine: Box<dyn SrsEngine>) -> Self{
        self.srs_engine=Some(engine);
        self
    }
    pub fn tts_engine(mut self, engine: Box<dyn TtsEngine>) -> Self{
        self.tts_engine=Some(engine);
        self
    }
    pub fn dictionary_service(mut self, service: Box<dyn DictionaryService>) -> Self{
        self.dictionary_service=Some(service);
        self
    }
    pub fn study_mode(mut self, mode: Box<dyn StudyMode>) -> Self{
        self.study_mode=Some(mode);
        self
    }
    pub fn plugin_manager(mut self, plugin_manager: Arc<PluginManager>) -> Self{
        self.plugin_manager=Some(plugin_manager);
        self
    }
    pub fn event_bus(mut self, event_bus: Arc<EventBus>) -> Self{
        self.event_bus=Some(event_bus);
        self
    }
    pub fn build(self) -> Result<ServiceContainer, CoreError>{
        let srs_engine=self.srs_engine.ok_or_else(|| CoreError::Config("srs_engine is required".to_string()))?;
        let tts_engine=self.tts_engine.ok_or_else(|| CoreError::Config("tts_engine is required".to_string()))?;
        let dictionary_service=self.dictionary_service.ok_or_else(|| CoreError::Config("dictionary_service is required".to_string()))?;
        let event_bus=self.event_bus.ok_or_else(|| CoreError::Config("event_bus is required".to_string()))?;
        let plugin_manager=self.plugin_manager.ok_or_else(|| CoreError::Config("plugin_manager is required".to_string()))?;
        Ok(ServiceContainer{
            srs_engine,
            tts_engine,
            dictionary_service,
            study_mode: self.study_mode,
            import_format: self.import_format,
            export_format: self.export_format,
            sentence_processor: self.sentence_processor,
            gamification_rule: self.gamification_rule,
            card_renderer: self.card_renderer,
            morphology_analyzer: self.morphology_analyzer,
            plugin_manager,
            event_bus,
        })
    }
}
```

## `Provider` and `ClosureProvider`

For lazy or parameterised construction, `core::di::provider` defines the `Provider<T>` strategy interface plus a closure-backed implementation. `Provider<T>` is `Send+Sync` so it can live behind `Arc` or `Box<dyn Provider<T>>`.

```rust
pub trait Provider<T>: Send+Sync{
    fn provide(&self) -> Result<T, CoreError>;
}
pub struct ClosureProvider<T, F>
where
    F: Fn() -> Result<T, CoreError>+Send+Sync,
    T: Send+Sync,
{
    closure: F,
    _marker: PhantomData<T>,
}
impl<T, F> Provider<T> for ClosureProvider<T, F>
where
    F: Fn() -> Result<T, CoreError>+Send+Sync,
    T: Send+Sync,
{
    fn provide(&self) -> Result<T, CoreError>{
        (self.closure)()
    }
}
```

`ClosureProvider` lets callers register simple factories without writing a dedicated struct, and it satisfies the `Provider<T>` trait object:

```rust
let provider: Box<dyn Provider<i32>>=Box::new(ClosureProvider::new(|| Ok(7)));
assert_eq!(provider.provide().expect("provide ok"), 7);
```

## Usage in the Tauri app

The real wiring lives in `app/src-tauri/src/lib.rs`. The `build_container` function constructs the `EventBus` and `PluginManager` first (because the manager needs the bus), then chains setters for the mandatory engines and calls `build()`. The resulting container is managed as Tauri state so every `#[tauri::command]` can receive `tauri::State<'_, ServiceContainer>`.

```rust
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
```

Per AGENTS.md §5.1, no service calls `ServiceContainer::get()` internally; each receives its dependencies via constructor injection. The container is only consulted at the top level (Tauri command handlers and plugin initialisation), after which the retrieved trait object is passed downwards. This keeps the architecture free of hidden couplings and makes every service trivially testable with mock trait objects — see the wiring tests in `core/src/di/container.rs` and the end-to-end integration tests in `engine/tests/srs_tests.rs`.

## Cross-links

- [Architecture Overview](./overview.md) — workspace layout and dependency flow.
- [Plugin System](./plugin-system.md) — `PluginManager` and `Plugin` trait.
- [SM-2 SRS Engine](../backend/srs-engine.md) — the canonical `SrsEngine` implementation.
- [Testing Strategy](../testing/strategy.md) — DI wiring tests and integration coverage.
