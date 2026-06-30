//! Event bus and domain events for `word-memorizer` (AGENTS.md §5.2).
//!
//! The [`crate::events::bus::EventBus`] implements the Observer pattern so
//! plugins and services can react to domain events (review completed, level
//! up, …) without coupling to the emitter.
pub mod bus;
pub use bus::*;
