//! Spaced-repetition strategy interface (PLAN.md §3.3, AGENTS.md §5.2).
//!
//! [`SrsEngine`] is the strategy interface every scheduling algorithm
//! implements. Implementations live in the `engine` crate (e.g. `Sm2Engine`);
//! the core only defines the contract so plugins can swap schedulers at
//! runtime via `Box<dyn SrsEngine>`.
use serde::{Serialize, Deserialize};
use crate::error::CoreError;
use crate::models::progress::SkillProgress;
/// Review quality reported by the user, mapped to a numeric SM‑2 quality.
///
/// Variants are serialized as lowercase strings (`"forgot"`, `"hard"`, …)
/// so they round-trip through Tauri IPC and JSON storage without ambiguity.
/// Half-step grades are expressed via [`grade_to_quality`] rather than a
/// non-`Copy` enum variant, keeping [`Grade`] cheap to pass by value and
/// the trait object-safe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all="lowercase")]
pub enum Grade{
    /// Complete lapse; quality 0.0.
    Forgot,
    /// Recalled with significant effort; quality 2.0.
    Hard,
    /// Correct after a moment of thought; quality 4.0.
    Good,
    /// Correct with no hesitation; quality 5.0.
    Easy,
    /// Perfect and instant; quality 6.0.
    Perfect,
}
/// Contextual signals influencing a single review decision.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewContext{
    /// Zipf-style frequency of the card's word, if known.
    pub card_frequency: Option<f64>,
    /// Caller-supplied proficiency estimate in `0.0..=1.0`.
    pub user_proficiency_level: f64,
}
/// Strategy interface for spaced-repetition scheduling.
///
/// Implementations must be `Send+Sync` so they can live behind a
/// `Box<dyn SrsEngine>` inside the shared `ServiceContainer`.
pub trait SrsEngine: Send+Sync{
    /// Apply `grade` to `progress`, returning the updated progress.
    ///
    /// Returning a fresh [`SkillProgress`] (rather than mutating in place)
    /// keeps the trait method side-effect free from the caller's view and
    /// trivially mockable.
    fn review(&self, progress: &SkillProgress, grade: Grade, context: &ReviewContext) -> Result<SkillProgress, CoreError>;
    /// Base interval used before any reviews have been recorded.
    fn initial_interval(&self) -> chrono::Duration;
}
/// Map a discrete [`Grade`] to the numeric SM‑2 quality scalar.
///
/// `Forgot`→`0.0`, `Hard`→`2.0`, `Good`→`4.0`, `Easy`→`5.0`,
/// `Perfect`→`6.0`. Callers needing half-step grades (e.g. `3.5`) can
/// interpolate between adjacent variants before invoking an engine.
pub fn grade_to_quality(g: Grade) -> f32{
    match g{
        Grade::Forgot=>0.0,
        Grade::Hard=>2.0,
        Grade::Good=>4.0,
        Grade::Easy=>5.0,
        Grade::Perfect=>6.0,
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::models::progress::Skill;
    fn sample_progress() -> SkillProgress{
        SkillProgress{
            id: 1,
            card_id: 42,
            profile_id: 7,
            skill: Skill::Reading,
            ease_factor: 2.5,
            interval_days: 6,
            repetitions: 2,
            next_review: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            last_review: Some(chrono::DateTime::from_timestamp(1699900000, 0).unwrap().naive_utc()),
        }
    }
    struct DummySrsEngine;
    impl SrsEngine for DummySrsEngine{
        fn review(&self, progress: &SkillProgress, _grade: Grade, _context: &ReviewContext) -> Result<SkillProgress, CoreError>{
            let mut next=progress.clone();
            next.repetitions+=1;
            Ok(next)
        }
        fn initial_interval(&self) -> chrono::Duration{
            chrono::Duration::days(1)
        }
    }
    fn _assert_object_safe(_: Box<dyn SrsEngine>){}
    #[test]
    fn grade_to_quality_table(){
        assert_eq!(grade_to_quality(Grade::Forgot), 0.0);
        assert_eq!(grade_to_quality(Grade::Hard), 2.0);
        assert_eq!(grade_to_quality(Grade::Good), 4.0);
        assert_eq!(grade_to_quality(Grade::Easy), 5.0);
        assert_eq!(grade_to_quality(Grade::Perfect), 6.0);
    }
    #[test]
    fn dummy_srs_engine_increments_repetitions(){
        let engine=DummySrsEngine;
        let progress=sample_progress();
        let context=ReviewContext{ card_frequency: None, user_proficiency_level: 0.5 };
        let next=engine.review(&progress, Grade::Good, &context).expect("review ok");
        assert_eq!(next.repetitions, progress.repetitions+1);
        assert_eq!(next.card_id, progress.card_id);
    }
    #[test]
    fn grade_serializes_lowercase(){
        let json=serde_json::to_string(&Grade::Perfect).expect("serialize");
        assert_eq!(json, "\"perfect\"");
        let back: Grade=serde_json::from_str("\"hard\"").expect("deserialize");
        assert_eq!(back, Grade::Hard);
    }
}
