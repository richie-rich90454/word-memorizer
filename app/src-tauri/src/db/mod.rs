//! Database layer for the Tauri backend (PLAN.md §5, §8).
//!
//! [`DatabaseRepository`] is the single persistence gateway between the
//! Tauri command layer and the SQLite database. It owns the connection pool
//! and exposes typed CRUD methods for every domain entity (profile, deck,
//! card, skill_progress, achievement, gamification_stats). Commands depend
//! only on this repository, never on raw SQL.
pub mod repository;
pub use repository::*;
