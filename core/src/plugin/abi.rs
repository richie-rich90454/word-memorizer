//! C ABI convention for plugin entry points (PLAN.md §7.2, AGENTS.md §10).
//!
//! Each plugin shared library exports two `extern "C"` functions:
//! - `word_memorizer_plugin_create() -> *mut c_void` returns a heap-allocated
//!   `Box<Box<dyn Plugin>>` (a box around the trait object) as a raw pointer.
//!   The double boxing is required because `Box<dyn Plugin>` is a fat pointer
//!   (data + vtable), while `*mut c_void` is a thin pointer. Boxing the trait
//!   object first yields a thin pointer to a sized type that can be safely
//!   passed across the C ABI.
//! - `word_memorizer_plugin_destroy(ptr: *mut c_void)` reclaims that pointer.
//!
//! This works correctly when both the host and plugin are compiled with the
//! same Rust compiler (same ABI for trait objects). True cross-compiler ABI
//! stability via `abi_stable` is a future enhancement.
use std::ffi::c_void;
use std::path::Path;
use libloading::{Library, Symbol};
use crate::error::CoreError;
use crate::plugin::api::Plugin;
/// Function pointer type for the `word_memorizer_plugin_create` entry point.
pub type PluginCreateFn=unsafe extern "C" fn() -> *mut c_void;
/// Function pointer type for the `word_memorizer_plugin_destroy` entry point.
pub type PluginDestroyFn=unsafe extern "C" fn(*mut c_void);
/// A dynamically loaded plugin: the loaded [`Library`] keeps the
/// `.so`/`.dll`/`.dylib` mapped into the process, and `plugin` is the
/// instantiated trait object produced by the library's `create` entry point.
///
/// # Field order and drop order
///
/// Fields are declared `plugin` first, `library` second so that Rust's
/// automatic field-order drop releases the trait object (whose vtable lives
/// inside the loaded library) before the [`Library`] itself is dropped and the
/// `.so`/`.dll` is unmapped. Dropping the library first would leave the
/// plugin's vtable pointing at unmapped memory — that is undefined behaviour.
pub struct LoadedPlugin{
    /// The plugin trait object created by `library`'s `create` entry point.
    pub plugin: Box<dyn Plugin>,
    /// The loaded dynamic library. Dropping this unloads the .so/.dll.
    pub library: Library,
}
/// Load the dynamic library at `library_path` and instantiate its plugin.
///
/// # Errors
///
/// Returns [`CoreError::Config`] if the library cannot be loaded, if the
/// required `word_memorizer_plugin_create` symbol is missing, or if the
/// create function returns null.
///
/// # Safety for callers
///
/// The function itself is safe to call, but it loads arbitrary native code
/// from `library_path`. Only load libraries from a trusted location (the
/// configured `mods/` directory). The plugin is assumed to have been
/// compiled with the same Rust compiler version as the host so that the
/// `Box<dyn Plugin>` ABI matches.
pub fn load_plugin(library_path: &Path) -> Result<LoadedPlugin, CoreError>{
    // SAFETY: Loading a dynamic library executes its initialiser code, which
    // may perform arbitrary actions. The caller is responsible for passing a
    // trusted path; `PluginManager::scan_and_load` only invokes this on files
    // found inside the configured `mods/` directory.
    let library=unsafe{
        Library::new(library_path).map_err(|e| CoreError::Config(format!("Failed to load library: {}", e)))?
    };
    // SAFETY: `Library::get` returns a `Symbol` borrowing `library`. We call
    // the function and release the symbol before `library` moves into
    // `LoadedPlugin`, so no aliasing occurs.
    let create_fn: Symbol<PluginCreateFn>=unsafe{
        library.get(b"word_memorizer_plugin_create\0").map_err(|e| CoreError::Config(format!("Missing create symbol: {}", e)))?
    };
    // SAFETY: Calling `create_fn()` runs arbitrary code from the loaded
    // library. The plugin contract promises that
    // `word_memorizer_plugin_create` returns a `*mut c_void` produced by
    // `Box::into_raw(Box::new(Box::new(concrete_plugin)) as Box<Box<dyn Plugin>>)`,
    // i.e. a thin pointer to a heap-allocated `Box<dyn Plugin>`. We trust the
    // plugin author followed the ABI convention.
    let ptr=unsafe{ create_fn() };
    if ptr.is_null(){
        return Err(CoreError::Config("Plugin create returned null".to_string()));
    }
    // SAFETY: `ptr` was produced by `Box::into_raw` on a `Box<Box<dyn Plugin>>`
    // by the plugin's create function. We reconstruct that `Box<Box<dyn Plugin>>`.
    // The host and plugin must share the same Rust compiler version so that the
    // trait object layout matches. We then move the inner `Box<dyn Plugin>` out
    // and let the outer `Box` drop naturally.
    let boxed_trait=unsafe{ Box::from_raw(ptr as *mut Box<dyn Plugin>) };
    let plugin: Box<dyn Plugin>=*boxed_trait;
    Ok(LoadedPlugin{ plugin, library })
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn load_plugin_returns_config_error_for_missing_file(){
        let path=Path::new("/this/path/definitely/does/not/exist.plugin");
        match load_plugin(path){
            Err(CoreError::Config(_))=>{
                // expected
            }
            Err(other)=>{
                panic!("expected CoreError::Config, got {}", other);
            }
            Ok(_)=>{
                panic!("expected error for missing file, got Ok");
            }
        }
    }
    #[test]
    fn plugin_create_fn_is_extern_c(){
        fn _assert_extern_c(_: PluginCreateFn){}
        // No-op: just ensures the type compiles.
    }
}
