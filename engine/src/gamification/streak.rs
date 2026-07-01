//! Streak tracking (PLAN.md §13).
//!
//! [`StreakTracker`] owns the per-profile streak state: the current and
//! longest consecutive-day streaks, the daily XP counter and goal, and the
//! streak-freeze pool. A freeze is consumed automatically when a day is missed
//! (PLAN.md §13: `ceil(sqrt(days_met_goal_in_last_30_days))` regenerates the
//! pool) to preserve the learner's streak without awarding a streak day.
use chrono::NaiveDate;
/// Default daily XP goal (PLAN.md §13: 50 XP).
pub const DEFAULT_DAILY_GOAL: i64=50;
/// One-day `chrono::Duration` used when a freeze covers a missed day.
const FREEZE_DAY_OFFSET: chrono::Duration=chrono::Duration::days(1);
/// Mutable streak state for a single profile (PLAN.md §13).
///
/// Construct via [`StreakTracker::new`] (or [`Default`]). Call
/// [`StreakTracker::record_review`] after every review, and
/// [`StreakTracker::reset_daily_xp`] at the day boundary (or whenever a new
/// day's XP should start from zero).
pub struct StreakTracker{
    current_streak: i64,
    longest_streak: i64,
    last_review_date: Option<NaiveDate>,
    freezes_available: i64,
    daily_goal: i64,
    xp_today: i64,
}
impl StreakTracker{
    /// Create a new tracker with the given `daily_goal` (XP) and zero streak.
    ///
    /// `daily_goal` is clamped to `0` when negative so that
    /// [`StreakTracker::day_complete`] never reports a completed day for a
    /// misconfigured goal.
    pub fn new(daily_goal: i64) -> Self{
        let goal=if daily_goal<0{
            0
        }
        else{
            daily_goal
        };
        StreakTracker{
            current_streak: 0,
            longest_streak: 0,
            last_review_date: None,
            freezes_available: 0,
            daily_goal: goal,
            xp_today: 0,
        }
    }
    /// Record a review that earned `xp_earned` XP on `date`.
    ///
    /// XP is added to [`StreakTracker::xp_today`]. When `date` differs from the
    /// last review date, the streak is advanced: a consecutive day increments
    /// the streak, while a gap of more than one day first consumes available
    /// freezes (via [`StreakTracker::check_freeze_consumption`]) and, if the
    /// gap cannot be fully covered, the streak lapses back to `1`. The
    /// longest streak is updated whenever the current streak exceeds it.
    pub fn record_review(&mut self, xp_earned: i64, date: NaiveDate){
        self.xp_today+=xp_earned;
        let is_new_day=self.last_review_date!=Some(date);
        if !is_new_day{
            return;
        }
        while self.check_freeze_consumption(date){}
        let gap=self.last_review_date.map_or(0i64, |prev| (date-prev).num_days());
        if self.last_review_date.is_none()||gap==1{
            self.current_streak+=1;
        }
        else{
            self.current_streak=1;
        }
        if self.current_streak>self.longest_streak{
            self.longest_streak=self.current_streak;
        }
        self.last_review_date=Some(date);
    }
    /// Try to consume one freeze to cover a single missed day before `today`.
    ///
    /// Returns `true` when a freeze was consumed (the streak is preserved for
    /// that day; [`StreakTracker::last_review_date`] is advanced by one day so
    /// repeated calls cover multi-day gaps). Returns `false` when there is no
    /// gap, the gap is a single consecutive day, or the freeze pool is empty.
    pub fn check_freeze_consumption(&mut self, today: NaiveDate) -> bool{
        let prev=match self.last_review_date{
            Some(p)=>p,
            None=>return false,
        };
        let gap=(today-prev).num_days();
        if gap<=1{
            return false;
        }
        if self.freezes_available>0{
            self.freezes_available-=1;
            self.last_review_date=Some(prev+FREEZE_DAY_OFFSET);
            return true;
        }
        false
    }
    /// Recompute the freeze pool from goal-meeting days in the last 30 days.
    ///
    /// `freezes = ceil(sqrt(days_met_goal_last_30))` (PLAN.md §13). A negative
    /// input is clamped to `0` before the square root.
    pub fn recalculate_freezes(&mut self, days_met_goal_last_30: i64){
        let clamped=if days_met_goal_last_30<0{
            0.0
        }
        else{
            days_met_goal_last_30 as f64
        };
        self.freezes_available=clamped.sqrt().ceil() as i64;
    }
    /// Whether the daily XP goal has been reached for the current day.
    pub fn day_complete(&self) -> bool{
        self.xp_today>=self.daily_goal
    }
    /// Reset the per-day XP counter to zero (call at the day boundary).
    pub fn reset_daily_xp(&mut self){
        self.xp_today=0;
    }
    /// Current consecutive-day streak.
    pub fn current_streak(&self) -> i64{
        self.current_streak
    }
    /// Longest streak ever achieved.
    pub fn longest_streak(&self) -> i64{
        self.longest_streak
    }
    /// Date of the last recorded review (covered freeze days included).
    pub fn last_review_date(&self) -> Option<NaiveDate>{
        self.last_review_date
    }
    /// Number of streak freezes currently available.
    pub fn freezes_available(&self) -> i64{
        self.freezes_available
    }
    /// Configured daily XP goal.
    pub fn daily_goal(&self) -> i64{
        self.daily_goal
    }
    /// XP earned so far in the current day.
    pub fn xp_today(&self) -> i64{
        self.xp_today
    }
}
impl Default for StreakTracker{
    fn default() -> Self{
        StreakTracker::new(DEFAULT_DAILY_GOAL)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn d(y: i32, m: u32, day: u32) -> NaiveDate{
        NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
    }
    #[test]
    fn new_starts_with_zero_streak_and_default_goal(){
        let tracker=StreakTracker::new(50);
        assert_eq!(tracker.current_streak(), 0);
        assert_eq!(tracker.longest_streak(), 0);
        assert_eq!(tracker.freezes_available(), 0);
        assert_eq!(tracker.daily_goal(), 50);
        assert_eq!(tracker.xp_today(), 0);
        assert!(tracker.last_review_date().is_none());
    }
    #[test]
    fn new_clamps_negative_daily_goal(){
        let tracker=StreakTracker::new(-10);
        assert_eq!(tracker.daily_goal(), 0);
        assert!(tracker.day_complete());
    }
    #[test]
    fn first_review_starts_streak_at_one(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(10, d(2024, 1, 1));
        assert_eq!(tracker.current_streak(), 1);
        assert_eq!(tracker.longest_streak(), 1);
        assert_eq!(tracker.last_review_date(), Some(d(2024, 1, 1)));
        assert_eq!(tracker.xp_today(), 10);
    }
    #[test]
    fn consecutive_day_increments_streak(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(10, d(2024, 1, 1));
        tracker.record_review(15, d(2024, 1, 2));
        assert_eq!(tracker.current_streak(), 2);
        assert_eq!(tracker.longest_streak(), 2);
        assert_eq!(tracker.xp_today(), 25);
    }
    #[test]
    fn same_day_review_accumulates_xp_without_streak_change(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(10, d(2024, 1, 1));
        tracker.record_review(20, d(2024, 1, 1));
        assert_eq!(tracker.current_streak(), 1);
        assert_eq!(tracker.xp_today(), 30);
    }
    #[test]
    fn missed_day_with_freeze_preserves_streak(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(10, d(2024, 1, 1));
        assert_eq!(tracker.current_streak(), 1);
        tracker.recalculate_freezes(4);
        assert_eq!(tracker.freezes_available(), 2);
        // miss Jan 2, review on Jan 3: freeze covers Jan 2, streak continues.
        tracker.record_review(10, d(2024, 1, 3));
        assert_eq!(tracker.current_streak(), 2);
        assert_eq!(tracker.freezes_available(), 1);
    }
    #[test]
    fn missed_day_without_freeze_resets_streak(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(10, d(2024, 1, 1));
        assert_eq!(tracker.current_streak(), 1);
        // no freezes; miss Jan 2, review on Jan 3 -> streak lapses to 1.
        tracker.record_review(10, d(2024, 1, 3));
        assert_eq!(tracker.current_streak(), 1);
        assert_eq!(tracker.freezes_available(), 0);
    }
    #[test]
    fn multiple_missed_days_with_enough_freezes(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(10, d(2024, 1, 1));
        assert_eq!(tracker.current_streak(), 1);
        tracker.recalculate_freezes(9);
        // sqrt(9)=3 ceil -> 3 freezes; miss Jan 2,3,4, review Jan 5 (gap 4).
        assert_eq!(tracker.freezes_available(), 3);
        tracker.record_review(10, d(2024, 1, 5));
        assert_eq!(tracker.current_streak(), 2);
        assert_eq!(tracker.freezes_available(), 0);
    }
    #[test]
    fn multiple_missed_days_without_enough_freezes_lapses(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(10, d(2024, 1, 1));
        tracker.recalculate_freezes(4);
        // 2 freezes; miss Jan 2,3,4, review Jan 5 (gap 4, needs 3 freezes).
        assert_eq!(tracker.freezes_available(), 2);
        tracker.record_review(10, d(2024, 1, 5));
        assert_eq!(tracker.current_streak(), 1);
        assert_eq!(tracker.freezes_available(), 0);
    }
    #[test]
    fn longest_streak_tracks_peak(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(10, d(2024, 1, 1));
        tracker.record_review(10, d(2024, 1, 2));
        tracker.record_review(10, d(2024, 1, 3));
        assert_eq!(tracker.current_streak(), 3);
        assert_eq!(tracker.longest_streak(), 3);
        // lapse the streak; longest should remain 3.
        tracker.record_review(10, d(2024, 1, 10));
        assert_eq!(tracker.current_streak(), 1);
        assert_eq!(tracker.longest_streak(), 3);
    }
    #[test]
    fn day_complete_true_when_goal_met(){
        let mut tracker=StreakTracker::new(50);
        assert!(!tracker.day_complete());
        tracker.record_review(30, d(2024, 1, 1));
        assert!(!tracker.day_complete());
        tracker.record_review(20, d(2024, 1, 1));
        assert!(tracker.day_complete());
    }
    #[test]
    fn reset_daily_xp_zeroes_counter_without_touching_streak(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(40, d(2024, 1, 1));
        assert_eq!(tracker.xp_today(), 40);
        tracker.reset_daily_xp();
        assert_eq!(tracker.xp_today(), 0);
        assert_eq!(tracker.current_streak(), 1);
    }
    #[test]
    fn recalculate_freezes_uses_ceil_sqrt(){
        let mut tracker=StreakTracker::new(50);
        tracker.recalculate_freezes(0);
        assert_eq!(tracker.freezes_available(), 0);
        tracker.recalculate_freezes(1);
        // sqrt(1)=1 ceil=1.
        assert_eq!(tracker.freezes_available(), 1);
        tracker.recalculate_freezes(2);
        // sqrt(2)=1.414 ceil=2.
        assert_eq!(tracker.freezes_available(), 2);
        tracker.recalculate_freezes(9);
        // sqrt(9)=3 ceil=3.
        assert_eq!(tracker.freezes_available(), 3);
        tracker.recalculate_freezes(30);
        // sqrt(30)=5.477 ceil=6.
        assert_eq!(tracker.freezes_available(), 6);
    }
    #[test]
    fn recalculate_freezes_clamps_negative(){
        let mut tracker=StreakTracker::new(50);
        tracker.recalculate_freezes(-5);
        assert_eq!(tracker.freezes_available(), 0);
    }
    #[test]
    fn check_freeze_consumption_standalone_advances_date(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(10, d(2024, 1, 1));
        tracker.recalculate_freezes(4);
        // standalone call: cover Jan 2 (gap from Jan 1 to Jan 3 is 2).
        let consumed=tracker.check_freeze_consumption(d(2024, 1, 3));
        assert!(consumed);
        assert_eq!(tracker.freezes_available(), 1);
        assert_eq!(tracker.last_review_date(), Some(d(2024, 1, 2)));
        // next review on Jan 3 is now consecutive (gap 1).
        tracker.record_review(10, d(2024, 1, 3));
        assert_eq!(tracker.current_streak(), 2);
    }
    #[test]
    fn check_freeze_consumption_returns_false_when_no_gap(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(10, d(2024, 1, 1));
        tracker.recalculate_freezes(4);
        // same-day check: gap 0 -> false.
        assert!(!tracker.check_freeze_consumption(d(2024, 1, 1)));
        // consecutive-day check: gap 1 -> false (no freeze needed).
        assert!(!tracker.check_freeze_consumption(d(2024, 1, 2)));
        assert_eq!(tracker.freezes_available(), 2);
    }
    #[test]
    fn check_freeze_consumption_returns_false_when_no_freezes(){
        let mut tracker=StreakTracker::new(50);
        tracker.record_review(10, d(2024, 1, 1));
        // gap 2 but no freezes available.
        assert!(!tracker.check_freeze_consumption(d(2024, 1, 3)));
    }
    #[test]
    fn check_freeze_consumption_returns_false_when_no_prior_review(){
        let mut tracker=StreakTracker::new(50);
        assert!(!tracker.check_freeze_consumption(d(2024, 1, 3)));
    }
    #[test]
    fn default_uses_default_daily_goal(){
        let tracker=StreakTracker::default();
        assert_eq!(tracker.daily_goal(), DEFAULT_DAILY_GOAL);
    }
}
