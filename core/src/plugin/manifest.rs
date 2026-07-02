//! Plugin manifest parsing (PLAN.md §7.2).
//!
//! Each plugin ships a `plugin.json` manifest alongside its dynamic library.
//! The manifest declares the plugin's identity, entry points, and metadata,
//! and is read by [`PluginManager::scan_and_load`] before the library is
//! loaded so that a malformed plugin can be skipped without executing any of
//! its native code.
use serde::{Deserialize, Serialize};
use std::path::Path;
use crate::error::CoreError;
/// Manifest describing a dynamically loaded plugin (PLAN.md §7.2).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest{
    /// Stable, unique plugin identifier (e.g. `"tone-drill"`).
    pub id: String,
    /// Human-readable name shown in the UI.
    pub name: String,
    /// Semantic version string (e.g. `"0.1.0"`).
    pub version: String,
    /// Author or maintainer credited in the UI.
    pub author: String,
    /// Short description of what the plugin provides.
    pub description: String,
    /// Name of the `extern "C"` symbol that creates the plugin instance.
    pub entry_point: String,
    /// Name of the `extern "C"` symbol that destroys a plugin instance.
    pub destroy_point: String,
    /// Optional homepage URL.
    pub homepage: Option<String>,
    /// Optional SPDX license identifier.
    pub license: Option<String>,
}
impl PluginManifest{
    /// Read and parse a `plugin.json` manifest from `path`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Io`] if the file cannot be read, or
    /// [`CoreError::Serialization`] if the contents are not valid JSON or do
    /// not match the manifest schema.
    pub fn from_json_file(path: &Path) -> Result<Self, CoreError>{
        let content=std::fs::read_to_string(path)?;
        serde_json::from_str(&content).map_err(|e| CoreError::Serialization(e.to_string()))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn manifest_parses_valid_json(){
        let dir=tempfile::tempdir().expect("tempdir");
        let path=dir.path().join("plugin.json");
        let json=r#"{
            "id":"tone-drill",
            "name":"Tone Drill",
            "version":"0.1.0",
            "author":"word-memorizer contributors",
            "description":"Drill study mode focused on tones",
            "entry_point":"word_memorizer_plugin_create",
            "destroy_point":"word_memorizer_plugin_destroy",
            "homepage":null,
            "license":"MIT"
        }"#;
        std::fs::write(&path, json).expect("write");
        let manifest=PluginManifest::from_json_file(&path).expect("parse");
        assert_eq!(manifest.id, "tone-drill");
        assert_eq!(manifest.name, "Tone Drill");
        assert_eq!(manifest.version, "0.1.0");
        assert_eq!(manifest.entry_point, "word_memorizer_plugin_create");
        assert_eq!(manifest.destroy_point, "word_memorizer_plugin_destroy");
        assert!(manifest.homepage.is_none());
        assert_eq!(manifest.license.as_deref(), Some("MIT"));
    }
    #[test]
    fn manifest_returns_serialization_error_for_invalid_json(){
        let dir=tempfile::tempdir().expect("tempdir");
        let path=dir.path().join("plugin.json");
        std::fs::write(&path, b"{ not valid json").expect("write");
        let result=PluginManifest::from_json_file(&path);
        assert!(result.is_err());
        match result{
            Err(CoreError::Serialization(_))=>{
                // expected
            }
            other=>{
                panic!("expected CoreError::Serialization, got {:?}", other);
            }
        }
    }
    #[test]
    fn manifest_returns_io_error_for_missing_file(){
        let dir=tempfile::tempdir().expect("tempdir");
        let path=dir.path().join("does_not_exist.json");
        let result=PluginManifest::from_json_file(&path);
        assert!(result.is_err());
        match result{
            Err(CoreError::Io(_))=>{
                // expected
            }
            other=>{
                panic!("expected CoreError::Io, got {:?}", other);
            }
        }
    }
    #[test]
    fn manifest_round_trips_through_serde(){
        let manifest=PluginManifest{
            id: "x".to_string(),
            name: "X".to_string(),
            version: "1.0.0".to_string(),
            author: "a".to_string(),
            description: "d".to_string(),
            entry_point: "create".to_string(),
            destroy_point: "destroy".to_string(),
            homepage: Some("https://example.com".to_string()),
            license: None,
        };
        let json=serde_json::to_string(&manifest).expect("serialize");
        let parsed: PluginManifest=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed.id, manifest.id);
        assert_eq!(parsed.homepage, manifest.homepage);
        assert_eq!(parsed.license, manifest.license);
    }
}
