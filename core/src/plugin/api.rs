//! `Plugin` trait and metadata (PLAN.md §7.1, AGENTS.md §5.2).
//!
//! [`Plugin`] is the contract every dynamic extension implements. Phase 0
//! defines it as a plain `Send+Sync` trait usable as `Box<dyn Plugin>`; the
//! `#[abi_stable::sabi_trait]` decoration that enables loading
//! `.so`/`.dll`/`.dylib` plugins across compiler versions is deferred to the
//! plugin-system phase because `CoreError` and `PluginMeta` currently use
//! `String` (not ABI-stable `RString`).
use crate::error::CoreError;
/// Static metadata describing a plugin.
#[derive(Debug, Clone, Default)]
pub struct PluginMeta{
    /// Stable, unique plugin identifier (e.g. `"tone_drill"`).
    pub id: String,
    /// Human-readable name shown in the UI.
    pub name: String,
    /// Semantic version string (e.g. `"1.0.0"`).
    pub version: String,
    /// Author or maintainer credited in the UI.
    pub author: String,
    /// Short description of what the plugin provides.
    pub description: String,
    /// Optional homepage `URL`.
    pub homepage: Option<String>,
    /// Optional `SPDX` license identifier.
    pub license: Option<String>,
}
/// Contract every `word-memorizer` plugin implements (PLAN.md §7.1).
///
/// Phase 0 ships a plain trait so the DI container and `PluginManager` can
/// hold `Box<dyn Plugin>`. ABI-stable dynamic loading is a later phase.
// TODO(plugin-system): re-decorate with #[abi_stable::sabi_trait] for dynamic loading
pub trait Plugin: Send+Sync{
    /// Return this plugin's static metadata.
    fn meta(&self) -> PluginMeta;
    /// Called once when the plugin is loaded by the `PluginManager`.
    fn on_load(&self) -> Result<(), CoreError>;
    /// Called once when the plugin is unloaded (shutdown or disable).
    fn on_unload(&self) -> Result<(), CoreError>;
    /// Identifiers of extension points this plugin provides (e.g.
    /// `["study_mode:tone_drill"]`). Used by the manager to route registration.
    fn extensions(&self) -> Vec<String>;
}
#[cfg(test)]
mod tests{
    use super::*;
    struct DummyPlugin;
    impl Plugin for DummyPlugin{
        fn meta(&self) -> PluginMeta{
            PluginMeta::default()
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
    fn _assert_object_safe(_: Box<dyn Plugin>){}
    #[test]
    fn dummy_plugin_meta_is_default(){
        let plugin=DummyPlugin;
        let meta=plugin.meta();
        assert_eq!(meta.id, "");
        assert_eq!(meta.version, "");
        assert!(meta.homepage.is_none());
        assert!(meta.license.is_none());
    }
    #[test]
    fn dummy_plugin_load_and_unload_succeed(){
        let plugin=DummyPlugin;
        assert!(plugin.on_load().is_ok());
        assert!(plugin.on_unload().is_ok());
        assert!(plugin.extensions().is_empty());
    }
}
