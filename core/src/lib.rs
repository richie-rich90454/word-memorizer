//! Core crate for `word-memorizer`.
//!
//! Contains only traits, data models, error types, the plugin API, and the
//! dependency-injection container. No business logic lives here.
pub mod di;
pub mod error;
pub mod events;
pub mod models;
pub mod plugin;
pub mod traits;
