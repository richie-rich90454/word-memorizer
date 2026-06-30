//! Dependency-injection primitives for `word-memorizer` (AGENTS.md §5).
//!
//! [`Provider`] is the foundational DI abstraction: a strategy that produces a
//! `T` on demand. The `ServiceContainer` (in [`crate::di::container`]) assembles
//! concrete `Box<dyn Trait>` services built from providers.
pub mod provider;
pub use provider::*;
pub mod container;
pub use container::*;
