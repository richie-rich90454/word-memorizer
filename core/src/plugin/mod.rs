//! Plugin API for `word-memorizer` (PLAN.md §7.1, AGENTS.md §5).
//!
//! [`Plugin`] is the stable contract every dynamic extension implements. The
//! `PluginManager` loads plugins and drives their lifecycle via this trait.
pub mod api;
pub use api::*;
pub mod context;
pub use context::*;
pub mod manager;
pub use manager::*;
