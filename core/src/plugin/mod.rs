//! Plugin API for `word-memorizer` (PLAN.md §7.1, AGENTS.md §5).
//!
//! [`Plugin`] is the stable contract every dynamic extension implements. The
//! [`PluginManager`] loads plugins — both in-process registrations and
//! dynamically loaded `.so`/`.dll`/`.dylib` libraries — and drives their
//! lifecycle via this trait.
pub mod abi;
pub use abi::*;
pub mod api;
pub use api::*;
pub mod context;
pub use context::*;
pub mod manager;
pub use manager::*;
pub mod manifest;
pub use manifest::*;
