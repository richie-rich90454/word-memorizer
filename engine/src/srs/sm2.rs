//! Default SM‑2 spaced‑repetition engine (PLAN.md §3.3, §4.1).
//!
//! [`Sm2Engine`] is the default [`SrsEngine`] implementation: a stateless
//! SM‑2 scheduler with a ±10% fuzzy‑scheduling jitter and a post‑lapse ease
//! boost. It is the canonical scheduler wired by `ContainerBuilder`.
use rand::Rng;
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::progress::SkillProgress;
use word_memorizer_core::traits::srs_engine::{grade_to_quality, Grade, ReviewContext, SrsEngine};
/// Minimum ease factor; never schedule below this even after many lapses.
const EASE_FLOOR: f64=1.3;
/// Maximum ease factor after a post-lapse boost.
const EASE_CAP: f64=2.5;
/// Second-review fixed interval (SM‑2 step 2).
const SECOND_INTERVAL: i32=6;
/// Post-lapse ease multiplier applied after a reset.
const LAPSE_BOOST: f64=1.3;
/// Ease delta applied for a complete lapse (q=0).
const LAPSE_EASE_DELTA: f64=-0.8;
/// Lower bound of the ±10% scheduling jitter.
const JITTER_LO: f64=0.9;
/// Upper bound (exclusive) of the ±10% scheduling jitter.
const JITTER_HI: f64=1.1;
/// Lapse threshold: grades with quality below this trigger a reset.
const LAPSE_THRESHOLD: f32=3.0;
/// Stateless SM‑2 spaced‑repetition scheduler.
///
/// Construct via [`Sm2Engine::new`] or [`Default`]. The engine holds no state;
/// every [`SrsEngine::review`] call returns a fresh [`SkillProgress`] derived
/// from the input plus the SM‑2 quality mapping (see [`grade_to_quality`]).
pub struct Sm2Engine;
impl Sm2Engine{
    /// Create a new SM‑2 engine with default parameters.
    pub fn new() -> Self{
        Sm2Engine
    }
    /// SM‑2 scheduling with caller-supplied RNG (for deterministic tests).
    fn review_internal<R: Rng>(&self, progress: &SkillProgress, grade: Grade, _context: &ReviewContext, rng: &mut R) -> Result<SkillProgress, CoreError>{
        let quality=grade_to_quality(grade);
        let now=chrono::Utc::now().naive_utc();
        let mut next=progress.clone();
        next.last_review=Some(now);
        if quality<LAPSE_THRESHOLD{
            // Lapse: reset repetitions and interval; apply q=0 ease delta, floor, boost, cap.
            next.repetitions=0;
            next.interval_days=1;
            let mut ease=progress.ease_factor+LAPSE_EASE_DELTA;
            if ease<EASE_FLOOR{
                ease=EASE_FLOOR;
            }
            ease*=LAPSE_BOOST;
            if ease>EASE_CAP{
                ease=EASE_CAP;
            }
            next.ease_factor=ease;
        }
        else{
            // Success: advance repetitions and compute the next interval.
            next.repetitions=progress.repetitions+1;
            next.interval_days=self.compute_success_interval(progress, rng);
            let q=quality as f64;
            let ease_delta=0.1-(5.0-q)*(0.08+(5.0-q)*0.02);
            let mut ease=progress.ease_factor+ease_delta;
            if ease<EASE_FLOOR{
                ease=EASE_FLOOR;
            }
            next.ease_factor=ease;
        }
        let days=chrono::Duration::days(next.interval_days as i64);
        next.next_review=now+days;
        Ok(next)
    }
    /// Compute the success-branch interval using SM‑2 steps and ±10% jitter.
    fn compute_success_interval<R: Rng>(&self, progress: &SkillProgress, rng: &mut R) -> i32{
        if progress.repetitions==0{
            1
        }
        else if progress.repetitions==1{
            SECOND_INTERVAL
        }
        else{
            let jitter=rng.gen_range(JITTER_LO..JITTER_HI);
            let raw=progress.interval_days as f64*progress.ease_factor*jitter;
            let rounded=raw.round() as i32;
            if rounded<1{
                1
            }
            else{
                rounded
            }
        }
    }
}
impl Default for Sm2Engine{
    fn default() -> Self{
        Sm2Engine::new()
    }
}
impl SrsEngine for Sm2Engine{
    fn review(&self, progress: &SkillProgress, grade: Grade, context: &ReviewContext) -> Result<SkillProgress, CoreError>{
        let mut rng=rand::thread_rng();
        self.review_internal(progress, grade, context, &mut rng)
    }
    fn initial_interval(&self) -> chrono::Duration{
        chrono::Duration::days(1)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use proptest::prelude::*;
    use word_memorizer_core::models::progress::Skill;
    fn make_progress(ease: f64, interval: i32, reps: i32) -> SkillProgress{
        SkillProgress{
            id: 1,
            card_id: 42,
            profile_id: 7,
            skill: Skill::Reading,
            ease_factor: ease,
            interval_days: interval,
            repetitions: reps,
            next_review: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            last_review: Some(chrono::DateTime::from_timestamp(1699900000, 0).unwrap().naive_utc()),
        }
    }
    fn context() -> ReviewContext{
        ReviewContext{ card_frequency: None, user_proficiency_level: 0.5 }
    }
    #[test]
    fn forgot_resets_repetitions(){
        let engine=Sm2Engine::new();
        let progress=make_progress(2.5, 30, 3);
        let result=engine.review(&progress, Grade::Forgot, &context()).expect("review ok");
        assert_eq!(result.repetitions, 0);
        assert_eq!(result.interval_days, 1);
        // Lapse ease: (2.5 - 0.8) floored then *1.3 = 1.7*1.3 = 2.21 (matches integration test).
        assert!((result.ease_factor - 2.21).abs() < 0.01, "ease {} should be ~2.21", result.ease_factor);
    }
    #[test]
    fn first_review_good(){
        let engine=Sm2Engine::new();
        let mut progress=make_progress(2.5, 0, 0);
        progress.last_review=None;
        let result=engine.review(&progress, Grade::Good, &context()).expect("review ok");
        assert_eq!(result.interval_days, 1);
        assert_eq!(result.repetitions, 1);
        // Good (q=4) ease delta = 0.1 - 1*(0.08+0.02) = 0; ease unchanged.
        assert!((result.ease_factor - 2.5).abs() < 0.01);
        assert!(result.last_review.is_some());
    }
    #[test]
    fn second_review_good(){
        let engine=Sm2Engine::new();
        let progress=make_progress(2.5, 1, 1);
        let result=engine.review(&progress, Grade::Good, &context()).expect("review ok");
        assert_eq!(result.interval_days, 6);
        assert_eq!(result.repetitions, 2);
    }
    #[test]
    fn third_review_good_uses_ease(){
        let engine=Sm2Engine::new();
        let progress=make_progress(2.5, 6, 2);
        let result=engine.review(&progress, Grade::Good, &context()).expect("review ok");
        // raw = 6 * 2.5 = 15; jitter in [0.9, 1.1) -> interval in [round(13.5), round(16.5)) = [14, 16].
        assert!(result.interval_days >= 14 && result.interval_days <= 16, "interval {} not in [14, 16]", result.interval_days);
        assert_eq!(result.repetitions, 3);
    }
    #[test]
    fn ease_factor_floor(){
        let engine=Sm2Engine::new();
        let progress=make_progress(1.31, 30, 3);
        let result=engine.review(&progress, Grade::Forgot, &context()).expect("review ok");
        assert_eq!(result.repetitions, 0);
        assert_eq!(result.interval_days, 1);
        // q=0 ease delta = -0.8 -> 0.51 floored to 1.3, then *1.3 = 1.69.
        assert!((result.ease_factor - 1.69).abs() < 0.01, "ease {} should be ~1.69", result.ease_factor);
    }
    #[test]
    fn initial_interval_returns_one_day(){
        let engine=Sm2Engine::new();
        assert_eq!(engine.initial_interval(), chrono::Duration::days(1));
    }
    #[test]
    fn hard_grade_lowers_ease(){
        let engine=Sm2Engine::new();
        let progress=make_progress(2.5, 30, 3);
        let result=engine.review(&progress, Grade::Hard, &context()).expect("review ok");
        assert_eq!(result.repetitions, 0);
        assert_eq!(result.interval_days, 1);
        // Lapse uses q=0 ease delta (-0.8): (2.5 - 0.8) * 1.3 = 2.21.
        assert!((result.ease_factor - 2.21).abs() < 0.01, "ease {} should be ~2.21", result.ease_factor);
    }
    #[test]
    fn lapse_caps_ease_at_max(){
        let engine=Sm2Engine::new();
        let progress=make_progress(2.8, 30, 3);
        let result=engine.review(&progress, Grade::Forgot, &context()).expect("review ok");
        assert_eq!(result.interval_days, 1);
        // (2.8 - 0.8) * 1.3 = 2.6 -> capped at 2.5.
        assert!((result.ease_factor - 2.5).abs() < 0.01, "ease {} should be capped at 2.5", result.ease_factor);
    }
    #[test]
    fn success_reps2_interval_floor_at_one(){
        let engine=Sm2Engine::new();
        // Pre-floor ease below 1.3 (defensive): raw = 1*0.4 = 0.4 -> round(0.4*jitter) = 0 -> floored to 1.
        let progress=make_progress(0.4, 1, 2);
        let result=engine.review(&progress, Grade::Good, &context()).expect("review ok");
        assert_eq!(result.interval_days, 1);
        // Success ease floor: 0.4 + 0 (Good delta) -> floored to 1.3.
        assert!((result.ease_factor - 1.3).abs() < 0.01, "ease {} should be floored at 1.3", result.ease_factor);
        assert_eq!(result.repetitions, 3);
    }
    proptest!{
        #[test]
        fn jitter_bounds(
            ease in 1.3f64..2.8,
            reps in 0i32..10,
            interval in 1i32..365,
        ){
            let engine=Sm2Engine::new();
            let progress=make_progress(ease, interval, reps);
            let result=engine.review(&progress, Grade::Good, &context()).expect("review ok");
            if reps==0{
                prop_assert_eq!(result.interval_days, 1);
            }
            else if reps==1{
                prop_assert_eq!(result.interval_days, 6);
            }
            else{
                let raw=interval as f64 * ease;
                prop_assert!((result.interval_days as f64) >= raw * 0.9 - 1.0, "interval {} < raw*0.9-1 (raw={})", result.interval_days, raw);
                prop_assert!((result.interval_days as f64) <= raw * 1.1 + 1.0, "interval {} > raw*1.1+1 (raw={})", result.interval_days, raw);
            }
        }
        #[test]
        fn interval_progression_monotonic(
            start_ease in 1.3f64..2.8,
            start_interval in 1i32..100,
            start_reps in 2i32..6,
        ){
            let engine=Sm2Engine::new();
            let mut progress=make_progress(start_ease, start_interval, start_reps);
            for _ in 0..4{
                let prev=progress.interval_days as f64;
                progress=engine.review(&progress, Grade::Good, &context()).expect("review ok");
                prop_assert!((progress.interval_days as f64) >= prev * 0.9, "interval {} < prev*0.9 (prev={})", progress.interval_days, prev);
            }
        }
        #[test]
        fn ease_factor_never_below_1_3(grade_idx in prop::collection::vec(0u8..5, 1..8)){
            let engine=Sm2Engine::new();
            let mut progress=make_progress(2.5, 6, 3);
            for idx in grade_idx{
                let grade=match idx{
                    0=>Grade::Forgot,
                    1=>Grade::Hard,
                    2=>Grade::Good,
                    3=>Grade::Easy,
                    _=>Grade::Perfect,
                };
                progress=engine.review(&progress, grade, &context()).expect("review ok");
                prop_assert!(progress.ease_factor >= 1.3, "ease {} < 1.3 after grade {:?}", progress.ease_factor, grade);
            }
        }
    }
}
