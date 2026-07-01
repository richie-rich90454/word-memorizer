//! Example plugin: tone-drill study mode.
//!
//! Demonstrates how a third-party plugin registers a new study mode.
//! This is a Phase 0 stub — full implementation comes in the plugin-system phase.
use word_memorizer_core::plugin::{Plugin, PluginMeta};
pub struct ToneDrillPlugin;
impl ToneDrillPlugin{
    pub fn new() -> Self{
        ToneDrillPlugin
    }
}
impl Default for ToneDrillPlugin{
    fn default() -> Self{
        Self::new()
    }
}
impl Plugin for ToneDrillPlugin{
    fn meta(&self) -> PluginMeta{
        PluginMeta{
            id: "tone-drill".to_string(),
            name: "Tone Drill".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            author: "word-memorizer contributors".to_string(),
            description: "Drill study mode focused on tones and pronunciation".to_string(),
            homepage: None,
            license: Some("MIT".to_string()),
        }
    }
    fn on_load(&self) -> Result<(), word_memorizer_core::error::CoreError>{
        Ok(())
    }
    fn on_unload(&self) -> Result<(), word_memorizer_core::error::CoreError>{
        Ok(())
    }
    fn extensions(&self) -> Vec<String>{
        vec!["study_mode:tone_drill".to_string()]
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use word_memorizer_core::plugin::Plugin;
    #[test]
    fn plugin_meta_has_correct_id(){
        let plugin=ToneDrillPlugin::new();
        assert_eq!(plugin.meta().id, "tone-drill");
    }
    #[test]
    fn plugin_loads_successfully(){
        let plugin=ToneDrillPlugin::new();
        assert!(plugin.on_load().is_ok());
    }
    #[test]
    fn plugin_advertises_study_mode_extension(){
        let plugin=ToneDrillPlugin::new();
        let extensions=plugin.extensions();
        assert!(extensions.contains(&"study_mode:tone_drill".to_string()));
    }
    #[test]
    fn _assert_object_safe(){
        fn _check(_: Box<dyn Plugin>){}
    }
}
