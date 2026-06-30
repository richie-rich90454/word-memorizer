//! `PluginContext` passed to plugins so they can emit events and read their
//! data directory / configuration (PLAN.md §7.3, AGENTS.md §5).
//!
//! A fresh `PluginContext` is built by the `PluginManager` for each plugin and
//! handed to [`crate::plugin::api::Plugin::on_load`]. Plugins emit domain
//! events through [`PluginContext::emit`], which forwards to the shared
//! [`crate::events::bus::EventBus`].
use std::sync::Arc;
use std::path::PathBuf;
use crate::events::EventBus;
use crate::events::Event;
/// Runtime context handed to a plugin on load.
///
/// All fields are public so plugins can read their `data_dir` and `config`
/// directly; event publication goes through [`PluginContext::emit`] for
/// convenience and to keep the `EventBus` reference centralised.
pub struct PluginContext{
    /// Shared event bus the plugin can publish to.
    pub event_bus: Arc<EventBus>,
    /// Filesystem directory the plugin may use for persistent state.
    pub data_dir: PathBuf,
    /// Plugin-specific configuration loaded from the app settings.
    pub config: serde_json::Value,
}
impl PluginContext{
    /// Construct a new plugin context from its dependencies.
    pub fn new(event_bus: Arc<EventBus>, data_dir: PathBuf, config: serde_json::Value) -> Self{
        PluginContext{ event_bus, data_dir, config }
    }
    /// Publish `event` to the shared [`EventBus`].
    pub fn emit(&self, event: Event){
        self.event_bus.publish(event);
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::events::EventHandler;
    use std::sync::Mutex;
    #[test]
    fn plugin_context_emit_publishes_to_bus(){
        let bus=Arc::new(EventBus::new());
        let captured=Arc::new(Mutex::new(None));
        let captured_clone=captured.clone();
        let handler: EventHandler=Arc::new(move |event|{
            *captured_clone.lock().expect("lock")=Some(event);
        });
        bus.subscribe(handler);
        let ctx=PluginContext::new(bus.clone(), PathBuf::from("mods"), serde_json::Value::Null);
        assert_eq!(ctx.data_dir, PathBuf::from("mods"));
        assert!(ctx.config.is_null());
        ctx.emit(Event::PluginLoaded{ plugin_id: "demo".to_string() });
        let received=captured.lock().expect("lock").take();
        match received{
            Some(Event::PluginLoaded{ plugin_id })=>{
                assert_eq!(plugin_id, "demo");
            }
            _=>{
                panic!("expected PluginLoaded event");
            }
        }
    }
}
