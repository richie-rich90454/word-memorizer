//! `ServiceContainer` and `ContainerBuilder` (AGENTS.md §5, PLAN.md §3.5).
//!
//! [`ServiceContainer`] is the single application context assembled at startup
//! and shared by reference throughout the app. It holds `Box<dyn Trait>`
//! objects for every core service plus the shared [`EventBus`] and
//! [`PluginManager`]. All fields are private and accessed via getters so
//! callers depend only on trait objects, never on concrete types.
//!
//! [`ContainerBuilder`] is the only way to construct a [`ServiceContainer`]:
//! mandatory services (`SrsEngine`, `TtsEngine`, `DictionaryService`,
//! `EventBus`, `PluginManager`) must be supplied or [`ContainerBuilder::build`]
//! returns a [`CoreError::Config`]; optional services default to `None`.
use std::sync::Arc;
use crate::error::CoreError;
use crate::events::EventBus;
use crate::plugin::PluginManager;
use crate::traits::{CardRenderer, DictionaryService, ExportFormat, GamificationRule, ImportFormat, MorphologyAnalyzer, SentenceProcessor, SrsEngine, StudyMode, TtsEngine};
/// The central dependency-injection container holding every core service.
///
/// Constructed exclusively via [`ContainerBuilder::build`]. Once built, the
/// container is immutable; services are retrieved through the getter methods
/// which return `&dyn Trait` (or `Option<&dyn Trait>` for optional services).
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
impl ServiceContainer{
    /// Spaced-repetition engine (mandatory).
    pub fn srs_engine(&self) -> &dyn SrsEngine{
        &*self.srs_engine
    }
    /// Text-to-speech engine (mandatory).
    pub fn tts_engine(&self) -> &dyn TtsEngine{
        &*self.tts_engine
    }
    /// Composite dictionary service (mandatory).
    pub fn dictionary_service(&self) -> &dyn DictionaryService{
        &*self.dictionary_service
    }
    /// Registered study mode, if any.
    pub fn study_mode(&self) -> Option<&dyn StudyMode>{
        self.study_mode.as_deref()
    }
    /// Registered import format, if any.
    pub fn import_format(&self) -> Option<&dyn ImportFormat>{
        self.import_format.as_deref()
    }
    /// Registered export format, if any.
    pub fn export_format(&self) -> Option<&dyn ExportFormat>{
        self.export_format.as_deref()
    }
    /// Registered sentence-mining processor, if any.
    pub fn sentence_processor(&self) -> Option<&dyn SentenceProcessor>{
        self.sentence_processor.as_deref()
    }
    /// Registered gamification rule, if any.
    pub fn gamification_rule(&self) -> Option<&dyn GamificationRule>{
        self.gamification_rule.as_deref()
    }
    /// Registered card renderer, if any.
    pub fn card_renderer(&self) -> Option<&dyn CardRenderer>{
        self.card_renderer.as_deref()
    }
    /// Registered morphology analyser, if any.
    pub fn morphology_analyzer(&self) -> Option<&dyn MorphologyAnalyzer>{
        self.morphology_analyzer.as_deref()
    }
    /// Shared plugin manager (mandatory).
    pub fn plugin_manager(&self) -> &Arc<PluginManager>{
        &self.plugin_manager
    }
    /// Shared event bus (mandatory).
    pub fn event_bus(&self) -> &Arc<EventBus>{
        &self.event_bus
    }
}
/// Builder for [`ServiceContainer`] using the consuming builder pattern.
///
/// Each setter consumes `self`, sets one service, and returns `self` so calls
/// chain. [`ContainerBuilder::build`] validates the mandatory services and
/// fails with [`CoreError::Config`] if any is missing.
#[derive(Default)]
pub struct ContainerBuilder{
    srs_engine: Option<Box<dyn SrsEngine>>,
    tts_engine: Option<Box<dyn TtsEngine>>,
    dictionary_service: Option<Box<dyn DictionaryService>>,
    study_mode: Option<Box<dyn StudyMode>>,
    import_format: Option<Box<dyn ImportFormat>>,
    export_format: Option<Box<dyn ExportFormat>>,
    sentence_processor: Option<Box<dyn SentenceProcessor>>,
    gamification_rule: Option<Box<dyn GamificationRule>>,
    card_renderer: Option<Box<dyn CardRenderer>>,
    morphology_analyzer: Option<Box<dyn MorphologyAnalyzer>>,
    plugin_manager: Option<Arc<PluginManager>>,
    event_bus: Option<Arc<EventBus>>,
}
impl ContainerBuilder{
    /// Create an empty builder with no services set.
    pub fn new() -> Self{
        Self::default()
    }
    /// Set the mandatory spaced-repetition engine.
    pub fn srs_engine(mut self, engine: Box<dyn SrsEngine>) -> Self{
        self.srs_engine=Some(engine);
        self
    }
    /// Set the mandatory text-to-speech engine.
    pub fn tts_engine(mut self, engine: Box<dyn TtsEngine>) -> Self{
        self.tts_engine=Some(engine);
        self
    }
    /// Set the mandatory composite dictionary service.
    pub fn dictionary_service(mut self, service: Box<dyn DictionaryService>) -> Self{
        self.dictionary_service=Some(service);
        self
    }
    /// Set the optional study mode.
    pub fn study_mode(mut self, mode: Box<dyn StudyMode>) -> Self{
        self.study_mode=Some(mode);
        self
    }
    /// Set the optional import format.
    pub fn import_format(mut self, format: Box<dyn ImportFormat>) -> Self{
        self.import_format=Some(format);
        self
    }
    /// Set the optional export format.
    pub fn export_format(mut self, format: Box<dyn ExportFormat>) -> Self{
        self.export_format=Some(format);
        self
    }
    /// Set the optional sentence-mining processor.
    pub fn sentence_processor(mut self, processor: Box<dyn SentenceProcessor>) -> Self{
        self.sentence_processor=Some(processor);
        self
    }
    /// Set the optional gamification rule.
    pub fn gamification_rule(mut self, rule: Box<dyn GamificationRule>) -> Self{
        self.gamification_rule=Some(rule);
        self
    }
    /// Set the optional card renderer.
    pub fn card_renderer(mut self, renderer: Box<dyn CardRenderer>) -> Self{
        self.card_renderer=Some(renderer);
        self
    }
    /// Set the optional morphology analyser.
    pub fn morphology_analyzer(mut self, analyzer: Box<dyn MorphologyAnalyzer>) -> Self{
        self.morphology_analyzer=Some(analyzer);
        self
    }
    /// Set the mandatory shared plugin manager.
    pub fn plugin_manager(mut self, plugin_manager: Arc<PluginManager>) -> Self{
        self.plugin_manager=Some(plugin_manager);
        self
    }
    /// Set the mandatory shared event bus.
    pub fn event_bus(mut self, event_bus: Arc<EventBus>) -> Self{
        self.event_bus=Some(event_bus);
        self
    }
    /// Assemble a [`ServiceContainer`], validating mandatory services.
    ///
    /// Returns [`CoreError::Config`] naming the first missing mandatory
    /// service. Optional services default to `None`.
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
#[cfg(test)]
mod tests{
    //! Wiring tests using local `Dummy*` implementations of the core traits.
    //!
    //! The real end-to-end wiring test (using `Sm2Engine` + `MockTtsEngine`
    //! from the `engine` crate) lives in `engine/tests/srs_tests.rs`
    //! (Group F, Task 37).
    use super::*;
    use std::path::PathBuf;
    use crate::models::progress::SkillProgress;
    use crate::models::word::WordEntry;
    use crate::traits::Grade;
    use crate::traits::ReviewContext;
    use crate::traits::VoiceInfo;
    use crate::traits::SynthesisRequest;
    use crate::traits::SynthesisResult;
    use crate::traits::LookupOptions;
    struct DummySrsEngine;
    impl SrsEngine for DummySrsEngine{
        fn review(&self, progress: &SkillProgress, _grade: Grade, _context: &ReviewContext) -> Result<SkillProgress, CoreError>{
            Ok(progress.clone())
        }
        fn initial_interval(&self) -> chrono::Duration{
            chrono::Duration::days(1)
        }
    }
    struct DummyTtsEngine;
    impl TtsEngine for DummyTtsEngine{
        fn id(&self) -> &str{
            "dummy_tts"
        }
        fn list_voices(&self) -> Result<Vec<VoiceInfo>, CoreError>{
            Ok(Vec::new())
        }
        fn synthesize(&self, _request: &SynthesisRequest) -> Result<SynthesisResult, CoreError>{
            Ok(SynthesisResult{ audio_bytes: Vec::new(), mime_type: "audio/wav".to_string(), duration_ms: 0 })
        }
    }
    struct DummyDictionaryService;
    impl DictionaryService for DummyDictionaryService{
        fn lookup_all(&self, _term: &str, _options: &LookupOptions) -> Result<Vec<WordEntry>, CoreError>{
            Ok(Vec::new())
        }
        fn list_engines(&self) -> Vec<String>{
            vec!["dummy_dict".to_string()]
        }
    }
    fn build_minimal_container() -> ServiceContainer{
        let bus=Arc::new(EventBus::new());
        let manager=Arc::new(PluginManager::new(PathBuf::from("mods"), bus.clone()));
        ContainerBuilder::new()
            .srs_engine(Box::new(DummySrsEngine))
            .tts_engine(Box::new(DummyTtsEngine))
            .dictionary_service(Box::new(DummyDictionaryService))
            .event_bus(bus)
            .plugin_manager(manager)
            .build()
            .expect("minimal container should build")
    }
    #[test]
    fn build_succeeds_with_required_services(){
        let container=build_minimal_container();
        assert_eq!(container.srs_engine().initial_interval(), chrono::Duration::days(1));
        assert_eq!(container.tts_engine().id(), "dummy_tts");
        assert_eq!(container.dictionary_service().list_engines(), vec!["dummy_dict".to_string()]);
        let _bus: &Arc<EventBus>=container.event_bus();
        let _mods=container.plugin_manager().mods_dir();
        assert!(container.study_mode().is_none());
    }
    #[test]
    fn build_fails_without_srs_engine(){
        let bus=Arc::new(EventBus::new());
        let manager=Arc::new(PluginManager::new(PathBuf::from("mods"), bus.clone()));
        let result=ContainerBuilder::new()
            .tts_engine(Box::new(DummyTtsEngine))
            .dictionary_service(Box::new(DummyDictionaryService))
            .event_bus(bus)
            .plugin_manager(manager)
            .build();
        assert!(result.is_err());
        match result{
            Err(CoreError::Config(msg))=>{
                assert!(msg.contains("srs_engine"), "error should name srs_engine, got: {}", msg);
            }
            _=>{
                panic!("expected Config error for missing srs_engine");
            }
        }
    }
    #[test]
    fn build_fails_without_tts_engine(){
        let bus=Arc::new(EventBus::new());
        let manager=Arc::new(PluginManager::new(PathBuf::from("mods"), bus.clone()));
        let result=ContainerBuilder::new()
            .srs_engine(Box::new(DummySrsEngine))
            .dictionary_service(Box::new(DummyDictionaryService))
            .event_bus(bus)
            .plugin_manager(manager)
            .build();
        assert!(result.is_err());
        match result{
            Err(CoreError::Config(msg))=>{
                assert!(msg.contains("tts_engine"), "error should name tts_engine, got: {}", msg);
            }
            _=>{
                panic!("expected Config error for missing tts_engine");
            }
        }
    }
    #[test]
    fn build_fails_without_dictionary_service(){
        let bus=Arc::new(EventBus::new());
        let manager=Arc::new(PluginManager::new(PathBuf::from("mods"), bus.clone()));
        let result=ContainerBuilder::new()
            .srs_engine(Box::new(DummySrsEngine))
            .tts_engine(Box::new(DummyTtsEngine))
            .event_bus(bus)
            .plugin_manager(manager)
            .build();
        assert!(result.is_err());
        match result{
            Err(CoreError::Config(msg))=>{
                assert!(msg.contains("dictionary_service"), "error should name dictionary_service, got: {}", msg);
            }
            _=>{
                panic!("expected Config error for missing dictionary_service");
            }
        }
    }
    #[test]
    fn optional_services_default_to_none(){
        let container=build_minimal_container();
        assert!(container.study_mode().is_none());
        assert!(container.import_format().is_none());
        assert!(container.export_format().is_none());
        assert!(container.sentence_processor().is_none());
        assert!(container.gamification_rule().is_none());
        assert!(container.card_renderer().is_none());
        assert!(container.morphology_analyzer().is_none());
    }
}
