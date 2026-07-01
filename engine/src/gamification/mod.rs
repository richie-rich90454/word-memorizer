//! Gamification engine implementations (PLAN.md §13, AGENTS.md §5.2).
//!
//! This module bundles the default gamification strategies: XP calculation,
//! streak tracking, achievement checking, and the [`GamificationEngine`] that
//! aggregates a `Vec<Box<dyn GamificationRule>>` chain (the plugin extension
//! point defined in [`word_memorizer_core::traits::gamification_rule`]).
pub mod xp_calculator;
pub use xp_calculator::*;
pub mod streak;
pub use streak::*;
pub mod achievements;
pub use achievements::*;
pub mod engine;
pub use engine::*;
