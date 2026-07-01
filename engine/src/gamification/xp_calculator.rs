//! XP and level calculations (PLAN.md §13).
//!
//! [`XpCalculator`] is a stateless helper that turns a review's base XP, the
//! learner's current streak, and the review grade into the final XP award,
//! and derives the learner's level from their cumulative XP.
//!
//! Formulas (PLAN.md §13):
//! - XP award: `base_xp * streak_multiplier + perfect_bonus` where the
//!   streak multiplier is `min(1 + streak_days * 0.01, 1.5)` and the perfect
//!   bonus is `+5` when `grade >= 5.0`.
//! - Level: `floor(sqrt(total_xp / 100))`.
//! - XP threshold for level `n+1`: `(n+1)^2 * 100`.
/// Cap on the streak-based XP multiplier (PLAN.md §13: `min(..., 1.5)`).
const STREAK_MULTIPLIER_CAP: f64=1.5;
/// Per-day contribution to the streak multiplier (`0.01`).
const STREAK_MULTIPLIER_STEP: f64=0.01;
/// Bonus XP awarded for a perfect (`grade >= 5.0`) review.
const PERFECT_BONUS: i64=5;
/// Perfect grade threshold.
const PERFECT_GRADE: f32=5.0;
/// XP divisor used when deriving a level from total XP (`100`).
const LEVEL_XP_DIVISOR: f64=100.0;
/// Stateless XP/level calculator (PLAN.md §13).
///
/// All methods are pure functions over their inputs; the struct exists so it
/// can be injected into the [`super::engine::GamificationEngine`] and swapped
/// by plugins if a different scaling curve is desired.
pub struct XpCalculator;
impl XpCalculator{
    /// Create a new calculator with the default scaling constants.
    pub fn new() -> Self{
        XpCalculator
    }
    /// Compute the XP to award for a single review.
    ///
    /// `base_xp` is scaled by the streak multiplier (`1 + streak_days * 0.01`,
    /// capped at `1.5`) and then a `+5` perfect bonus is added when
    /// `grade >= 5.0`. The result is truncated to `i64`.
    pub fn calculate_xp(base_xp: i64, streak_days: i64, grade: f32) -> i64{
        let multiplier=(1.0+(streak_days as f64*STREAK_MULTIPLIER_STEP)).min(STREAK_MULTIPLIER_CAP);
        let scaled=(base_xp as f64)*multiplier;
        let perfect_bonus=if grade>=PERFECT_GRADE{
            PERFECT_BONUS
        }
        else{
            0
        };
        (scaled as i64)+perfect_bonus
    }
    /// Derive the learner's level from their cumulative XP.
    ///
    /// `level = floor(sqrt(total_xp / 100))`. A negative `total_xp` is clamped
    /// to `0` before the square root to keep the result non-negative.
    pub fn level_from_xp(total_xp: i64) -> i64{
        let clamped=if total_xp<0{
            0.0
        }
        else{
            total_xp as f64
        };
        (clamped/LEVEL_XP_DIVISOR).sqrt().floor() as i64
    }
    /// Total XP threshold required to reach `current_level + 1`.
    ///
    /// Returns `((current_level + 1)^2) * 100`. Callers comparing against the
    /// learner's `total_xp` can derive remaining XP as
    /// `xp_for_next_level(level) - total_xp`.
    pub fn xp_for_next_level(current_level: i64) -> i64{
        let next_level=(current_level+1) as f64;
        (next_level.powi(2)*LEVEL_XP_DIVISOR) as i64
    }
}
impl Default for XpCalculator{
    fn default() -> Self{
        XpCalculator
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn calculate_xp_no_streak_no_perfect(){
        let xp=XpCalculator::calculate_xp(10, 0, 3.0);
        assert_eq!(xp, 10);
    }
    #[test]
    fn calculate_xp_perfect_bonus_added(){
        let xp=XpCalculator::calculate_xp(10, 0, 5.0);
        assert_eq!(xp, 15);
    }
    #[test]
    fn calculate_xp_perfect_bonus_only_at_grade_five(){
        let below=XpCalculator::calculate_xp(10, 0, 4.99);
        assert_eq!(below, 10);
        let at=XpCalculator::calculate_xp(10, 0, 5.0);
        assert_eq!(at, 15);
    }
    #[test]
    fn calculate_xp_streak_multiplier_scales(){
        // streak 50 -> multiplier 1.5 (capped). base 10 -> 15 + 0 = 15.
        let xp=XpCalculator::calculate_xp(10, 50, 3.0);
        assert_eq!(xp, 15);
    }
    #[test]
    fn calculate_xp_streak_multiplier_caps_at_1_5(){
        // streak 100 -> 1 + 1.0 = 2.0 capped at 1.5 -> 10*1.5 = 15.
        let capped=XpCalculator::calculate_xp(10, 100, 3.0);
        assert_eq!(capped, 15);
        // streak 50 is exactly the cap boundary (1 + 0.5 = 1.5).
        let boundary=XpCalculator::calculate_xp(10, 50, 3.0);
        assert_eq!(boundary, 15);
        // streak beyond the cap yields the same value.
        let beyond=XpCalculator::calculate_xp(10, 500, 3.0);
        assert_eq!(beyond, 15);
    }
    #[test]
    fn calculate_xp_streak_and_perfect_combined(){
        // streak 50 -> 1.5 multiplier; base 10 -> 15; perfect +5 -> 20.
        let xp=XpCalculator::calculate_xp(10, 50, 5.0);
        assert_eq!(xp, 20);
    }
    #[test]
    fn calculate_xp_small_streak_multiplier(){
        // streak 10 -> 1 + 0.1 = 1.1; base 10 -> 11.0 -> 11 as i64.
        let xp=XpCalculator::calculate_xp(10, 10, 3.0);
        assert_eq!(xp, 11);
    }
    #[test]
    fn level_from_xp_zero_and_low(){
        assert_eq!(XpCalculator::level_from_xp(0), 0);
        assert_eq!(XpCalculator::level_from_xp(99), 0);
    }
    #[test]
    fn level_from_xp_level_one_boundary(){
        assert_eq!(XpCalculator::level_from_xp(100), 1);
        assert_eq!(XpCalculator::level_from_xp(399), 1);
    }
    #[test]
    fn level_from_xp_level_two_boundary(){
        assert_eq!(XpCalculator::level_from_xp(400), 2);
        assert_eq!(XpCalculator::level_from_xp(899), 2);
    }
    #[test]
    fn level_from_xp_level_three(){
        assert_eq!(XpCalculator::level_from_xp(900), 3);
    }
    #[test]
    fn level_from_xp_negative_clamps_to_zero(){
        assert_eq!(XpCalculator::level_from_xp(-50), 0);
    }
    #[test]
    fn xp_for_next_level_zero(){
        // level 0 -> reach level 1: 1^2 * 100 = 100.
        assert_eq!(XpCalculator::xp_for_next_level(0), 100);
    }
    #[test]
    fn xp_for_next_level_one(){
        // level 1 -> reach level 2: 2^2 * 100 = 400.
        assert_eq!(XpCalculator::xp_for_next_level(1), 400);
    }
    #[test]
    fn xp_for_next_level_two(){
        // level 2 -> reach level 3: 3^2 * 100 = 900.
        assert_eq!(XpCalculator::xp_for_next_level(2), 900);
    }
    #[test]
    fn xp_for_next_level_matches_level_from_xp(){
        for level in 0..10{
            let threshold=XpCalculator::xp_for_next_level(level);
            let derived=XpCalculator::level_from_xp(threshold);
            assert_eq!(derived, level+1, "threshold {} for level {} derives level {}", threshold, level, derived);
        }
    }
    #[test]
    fn new_returns_calculator(){
        let _calc=XpCalculator::new();
    }
    fn assert_default_implemented<T: Default>(){}
    #[test]
    fn default_is_implemented(){
        assert_default_implemented::<XpCalculator>();
    }
}
