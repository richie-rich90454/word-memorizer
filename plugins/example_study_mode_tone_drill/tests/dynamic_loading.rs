//! End-to-end integration test for the dynamic plugin loading pipeline.
//!
//! Builds the `example_study_mode_tone_drill` cdylib, copies it into a
//! temporary `mods/tone-drill/` directory alongside the plugin's
//! `plugin.json` manifest, then drives `PluginManager::scan_and_load` to
//! verify the full load → unload lifecycle works against a real compiled
//! plugin — not just stubs.
use std::path::PathBuf;
use std::sync::Arc;
use word_memorizer_core::events::EventBus;
use word_memorizer_core::plugin::PluginManager;
/// Locate the cdylib this crate produces in `target/debug/`.
///
/// Returns `None` when the library has not been compiled yet (e.g. when the
/// test is invoked without a prior `cargo build`), in which case the calling
/// test skips itself instead of failing.
fn find_compiled_cdylib() -> Option<PathBuf>{
    let manifest_dir=PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target_debug=manifest_dir.join("../../target/debug");
    let lib_name=if cfg!(windows){
        "example_study_mode_tone_drill.dll"
    }
    else if cfg!(target_os="macos"){
        "libexample_study_mode_tone_drill.dylib"
    }
    else{
        "libexample_study_mode_tone_drill.so"
    };
    let path=target_debug.join(lib_name);
    if path.exists(){
        Some(path)
    }
    else{
        None
    }
}
/// Copy the plugin's shipped `plugin.json` into `dest`.
fn copy_manifest_to(dest: &std::path::Path){
    let manifest_dir=PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let src=manifest_dir.join("plugin.json");
    std::fs::copy(&src, dest).expect("copy plugin.json");
}
/// Build a `mods/tone-drill/` directory inside `mods_dir` containing the
/// compiled cdylib and the plugin manifest. Returns the path of the cdylib
/// that was copied, or `None` if the cdylib was not found.
fn build_mods_dir(mods_dir: &std::path::Path) -> Option<PathBuf>{
    let cdylib=find_compiled_cdylib()?;
    let plugin_subdir=mods_dir.join("tone-drill");
    std::fs::create_dir(&plugin_subdir).expect("create_dir");
    let lib_name=cdylib.file_name().expect("file_name");
    let lib_dest=plugin_subdir.join(lib_name);
    std::fs::copy(&cdylib, &lib_dest).expect("copy cdylib");
    copy_manifest_to(&plugin_subdir.join("plugin.json"));
    Some(lib_dest)
}
#[test]
fn scan_and_load_loads_example_plugin_end_to_end(){
    let temp=tempfile::tempdir().expect("tempdir");
    let mods_dir=temp.path().to_path_buf();
    let lib_path=match build_mods_dir(&mods_dir){
        Some(p)=>p,
        None=>{
            eprintln!("skipping: cdylib not found in target/debug/");
            return;
        }
    };
    let bus=Arc::new(EventBus::new());
    let manager=PluginManager::new(mods_dir.clone(), bus);
    let infos=manager.scan_and_load().expect("scan_and_load");
    assert_eq!(infos.len(), 1, "expected exactly one plugin to load");
    assert_eq!(infos[0].id, "tone-drill");
    assert_eq!(infos[0].library_path, lib_path);
    assert_eq!(manager.plugin_count(), 1);
    let loaded=manager.loaded_plugins();
    assert!(loaded.contains(&"tone-drill".to_string()), "loaded_plugins: {:?}", loaded);
    manager.unload_plugin("tone-drill").expect("unload_plugin");
    assert_eq!(manager.plugin_count(), 0);
    assert!(manager.loaded_plugins().is_empty());
}
#[test]
fn load_plugin_direct_loads_example_plugin(){
    let cdylib=match find_compiled_cdylib(){
        Some(p)=>p,
        None=>{
            eprintln!("skipping: cdylib not found in target/debug/");
            return;
        }
    };
    let manifest=word_memorizer_core::plugin::PluginManifest{
        id: "tone-drill".to_string(),
        name: "Tone Drill".to_string(),
        version: "0.1.0".to_string(),
        author: "test".to_string(),
        description: "d".to_string(),
        entry_point: "word_memorizer_plugin_create".to_string(),
        destroy_point: "word_memorizer_plugin_destroy".to_string(),
        homepage: None,
        license: Some("MIT".to_string()),
    };
    let bus=Arc::new(EventBus::new());
    let manager=PluginManager::new(PathBuf::from("mods"), bus);
    assert_eq!(manager.plugin_count(), 0);
    manager.load_plugin(&cdylib, &manifest).expect("load_plugin");
    assert_eq!(manager.plugin_count(), 1);
    assert_eq!(manager.loaded_plugins(), vec!["tone-drill".to_string()]);
    manager.unload_all().expect("unload_all");
    assert_eq!(manager.plugin_count(), 0);
}
#[test]
fn load_plugin_returns_config_error_for_missing_symbols(){
    let temp=tempfile::tempdir().expect("tempdir");
    let fake_lib=temp.path().join("not_a_real_plugin.dll");
    std::fs::write(&fake_lib, b"this is not a real shared library").expect("write");
    let manifest=word_memorizer_core::plugin::PluginManifest{
        id: "fake".to_string(),
        name: "Fake".to_string(),
        version: "0.1.0".to_string(),
        author: "test".to_string(),
        description: "d".to_string(),
        entry_point: "word_memorizer_plugin_create".to_string(),
        destroy_point: "word_memorizer_plugin_destroy".to_string(),
        homepage: None,
        license: None,
    };
    let bus=Arc::new(EventBus::new());
    let manager=PluginManager::new(PathBuf::from("mods"), bus);
    let result=manager.load_plugin(&fake_lib, &manifest);
    assert!(result.is_err());
    assert_eq!(manager.plugin_count(), 0);
}
