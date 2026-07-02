//! Example plugin: tone-drill study mode.
//!
//! Demonstrates how a third-party plugin registers a new study mode and is
//! loaded dynamically by the `PluginManager` via the C ABI defined in
//! `core::plugin::abi`. The plugin is compiled as a `cdylib` so the host can
//! `dlopen` it and call the two exported entry points:
//!
//! - [`word_memorizer_plugin_create`] allocates a `Box<Box<dyn Plugin>>` and
//!   returns it as a `*mut c_void`. The double boxing converts the fat
//!   `Box<dyn Plugin>` pointer into a thin pointer that can cross the C ABI.
//! - [`word_memorizer_plugin_destroy`] takes that pointer back, reconstructs
//!   the `Box<Box<dyn Plugin>>`, and lets it drop, which runs both the trait
//!   object's destructor and the inner allocation's destructor.
use std::os::raw::c_void;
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
/// Allocate a `ToneDrillPlugin` on the heap, box it as `Box<dyn Plugin>`,
/// then box that fat pointer again as `Box<Box<dyn Plugin>>` so it can be
/// converted to a thin `*mut c_void` that crosses the C ABI.
///
/// The host takes ownership of the allocation and must release it with
/// [`word_memorizer_plugin_destroy`].
///
/// # Safety
///
/// The returned pointer is owned by the caller until it is passed back to
/// [`word_memorizer_plugin_destroy`]. Reading or copying the pointer after
/// that is undefined behaviour.
#[no_mangle]
pub extern "C" fn word_memorizer_plugin_create() -> *mut c_void{
    let plugin: Box<dyn Plugin>=Box::new(ToneDrillPlugin::new());
    let boxed: Box<Box<dyn Plugin>>=Box::new(plugin);
    Box::into_raw(boxed) as *mut c_void
}
/// Free a plugin pointer previously returned by
/// [`word_memorizer_plugin_create`].
///
/// # Safety
///
/// `ptr` must be a non-null pointer returned by
/// [`word_memorizer_plugin_create`] that has not already been destroyed.
/// Passing any other value (null, a pointer from a different allocator,
/// or a pointer previously destroyed) is undefined behaviour.
#[no_mangle]
pub extern "C" fn word_memorizer_plugin_destroy(ptr: *mut c_void){
    if ptr.is_null(){
        return;
    }
    // SAFETY: `ptr` was produced by `Box::into_raw` on a
    // `Box<Box<dyn Plugin>>` in `word_memorizer_plugin_create`. Reconstructing
    // the box and dropping it frees both the inner trait object and the outer
    // allocation. The caller guarantees `ptr` is valid and uniquely owned.
    unsafe{
        let _=Box::from_raw(ptr as *mut Box<dyn Plugin>);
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
    #[test]
    fn create_returns_non_null_pointer(){
        let ptr=word_memorizer_plugin_create();
        assert!(!ptr.is_null());
        word_memorizer_plugin_destroy(ptr);
    }
    #[test]
    fn destroy_is_noop_for_null(){
        word_memorizer_plugin_destroy(std::ptr::null_mut());
    }
    #[test]
    fn round_trip_pointer_reconstructs_valid_plugin(){
        let ptr=word_memorizer_plugin_create();
        // SAFETY: `ptr` was produced by `word_memorizer_plugin_create`, which
        // allocates a `Box<Box<dyn Plugin>>` and casts it to `*mut c_void`.
        // Reconstructing the box here is safe because the pointer is valid and
        // uniquely owned at this point.
        let boxed: Box<Box<dyn Plugin>>=unsafe{ Box::from_raw(ptr as *mut Box<dyn Plugin>) };
        let plugin: Box<dyn Plugin>=*boxed;
        assert_eq!(plugin.meta().id, "tone-drill");
        assert!(plugin.on_load().is_ok());
        assert!(plugin.on_unload().is_ok());
    }
    #[test]
    fn create_and_destroy_can_be_called_multiple_times(){
        for _ in 0..3{
            let ptr=word_memorizer_plugin_create();
            assert!(!ptr.is_null());
            word_memorizer_plugin_destroy(ptr);
        }
    }
}
