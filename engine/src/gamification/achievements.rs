//! Achievement checking (PLAN.md §13).
//!
//! [`AchievementChecker`] evaluates the built-in achievement definitions
//! against a [`GamificationContext`] and a [`GamificationStats`] snapshot,
//! returning the [`Achievement`]s whose conditions are satisfied. Plugins can
//! add custom achievements by registering additional [`GamificationRule`]s.
use word_memorizer_core::models::gamification::Achievement;
use word_memorizer_core::traits::gamification_rule::GamificationContext;
/// Speed-demon average review time threshold in milliseconds.
const SPEED_DEMON_THRESHOLD_MS: u32=3000;
/// Aggregate learner statistics consumed by achievement evaluation.
///
/// All fields are snapshot values at the moment of evaluation (the
/// [`super::engine::GamificationEngine`] is responsible for keeping them
/// current).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GamificationStats{
    /// Total reviews ever recorded for the profile.
    pub total_reviews: i64,
    /// Total distinct cards learned (interval >= 1) by the profile.
    pub total_cards_learned: i64,
    /// Current level derived from cumulative XP.
    pub level: i64,
    /// Number of perfect-grade reviews recorded so far today.
    pub perfect_reviews_today: i64,
    /// Average review duration in milliseconds across recent reviews.
    pub avg_review_time_ms: u32,
}
/// A condition that must hold for an [`AchievementDefinition`] to unlock.
#[derive(Debug, Clone, PartialEq)]
pub enum AchievementCondition{
    /// Unlocked when `total_reviews >= n`.
    TotalReviews(i64),
    /// Unlocked when the context streak is `>= n` days.
    StreakDays(i64),
    /// Unlocked when `level >= n`.
    Level(i64),
    /// Unlocked when `perfect_reviews_today >= n`.
    PerfectReviewsToday(i64),
    /// Unlocked when `total_cards_learned >= n`.
    TotalCardsLearned(i64),
    /// Unlocked when `avg_review_time_ms < n` (faster reviews).
    AvgReviewTimeMs(u32),
}
/// Static definition of an achievement (id, copy, unlock condition).
#[derive(Debug, Clone, PartialEq)]
pub struct AchievementDefinition{
    pub id: String,
    pub name: String,
    pub description: String,
    pub condition: AchievementCondition,
}
/// Stateless evaluator for built-in achievements (PLAN.md §13).
pub struct AchievementChecker;
impl AchievementChecker{
    /// Create a new checker (stateless; exists for API symmetry).
    pub fn new() -> Self{
        AchievementChecker
    }
    /// The built-in achievement definitions (PLAN.md §13).
    ///
    /// Plugins add more achievements by registering [`GamificationRule`]s that
    /// emit [`Achievement`]s directly; this list covers the seven default
    /// milestones: first review, 7/30-day streaks, level 5, a perfect-day,
    /// 100 cards learned, and the speed-demon award.
    pub fn default_achievements() -> Vec<AchievementDefinition>{
        vec![
            AchievementDefinition{
                id: "first_review".to_string(),
                name: "First Review".to_string(),
                description: "Complete your first review".to_string(),
                condition: AchievementCondition::TotalReviews(1),
            },
            AchievementDefinition{
                id: "streak_7".to_string(),
                name: "Week Warrior".to_string(),
                description: "Maintain a 7-day streak".to_string(),
                condition: AchievementCondition::StreakDays(7),
            },
            AchievementDefinition{
                id: "streak_30".to_string(),
                name: "Monthly Master".to_string(),
                description: "Maintain a 30-day streak".to_string(),
                condition: AchievementCondition::StreakDays(30),
            },
            AchievementDefinition{
                id: "level_5".to_string(),
                name: "Rising Star".to_string(),
                description: "Reach level 5".to_string(),
                condition: AchievementCondition::Level(5),
            },
            AchievementDefinition{
                id: "perfect_day".to_string(),
                name: "Perfect Day".to_string(),
                description: "Score a perfect review today".to_string(),
                condition: AchievementCondition::PerfectReviewsToday(1),
            },
            AchievementDefinition{
                id: "100_cards".to_string(),
                name: "Centurion".to_string(),
                description: "Learn 100 cards".to_string(),
                condition: AchievementCondition::TotalCardsLearned(100),
            },
            AchievementDefinition{
                id: "speed_demon".to_string(),
                name: "Speed Demon".to_string(),
                description: "Average under 3s per review".to_string(),
                condition: AchievementCondition::AvgReviewTimeMs(SPEED_DEMON_THRESHOLD_MS),
            },
        ]
    }
    /// Evaluate whether a single condition is satisfied.
    fn condition_met(condition: &AchievementCondition, context: &GamificationContext, stats: &GamificationStats) -> bool{
        match condition{
            AchievementCondition::TotalReviews(n)=>stats.total_reviews>=*n,
            AchievementCondition::StreakDays(n)=>context.streak>=*n,
            AchievementCondition::Level(n)=>stats.level>=*n,
            AchievementCondition::PerfectReviewsToday(n)=>stats.perfect_reviews_today>=*n,
            AchievementCondition::TotalCardsLearned(n)=>stats.total_cards_learned>=*n,
            // Require at least one review and a non-zero average so an
            // uninitialised 0ms average does not unlock the speed award.
            AchievementCondition::AvgReviewTimeMs(n)=>stats.total_reviews>0&&stats.avg_review_time_ms>0&&stats.avg_review_time_ms<*n,
        }
    }
    /// Return every built-in achievement whose condition is currently met.
    ///
    /// Each returned [`Achievement`] carries `unlocked_at = Some(now)` so the
    /// caller can persist it directly. Conditions are evaluated in definition
    /// order; the result preserves that order.
    pub fn check_achievements(context: &GamificationContext, stats: &GamificationStats) -> Vec<Achievement>{
        let now=chrono::Utc::now().naive_utc();
        Self::default_achievements().into_iter().filter(|def| Self::condition_met(&def.condition, context, stats)).map(|def| Achievement{
            id: def.id,
            name: def.name,
            description: def.description,
            unlocked_at: Some(now),
        }).collect()
    }
}
impl Default for AchievementChecker{
    fn default() -> Self{
        AchievementChecker::new()
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use word_memorizer_core::models::session::Feedback;
    fn context(streak: i64) -> GamificationContext{
        GamificationContext{
            profile_id: "p1".to_string(),
            card_id: "c1".to_string(),
            feedback: Feedback{
                correct: true,
                grade: 5.0,
                explanation: None,
                xp_earned: 0,
            },
            streak,
        }
    }
    fn stats(total_reviews: i64, total_cards: i64, level: i64, perfect_today: i64, avg_ms: u32) -> GamificationStats{
        GamificationStats{
            total_reviews,
            total_cards_learned: total_cards,
            level,
            perfect_reviews_today: perfect_today,
            avg_review_time_ms: avg_ms,
        }
    }
    #[test]
    fn default_achievements_has_seven_definitions(){
        let defs=AchievementChecker::default_achievements();
        assert_eq!(defs.len(), 7);
        let ids: Vec<&str>=defs.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, vec!["first_review", "streak_7", "streak_30", "level_5", "perfect_day", "100_cards", "speed_demon"]);
    }
    #[test]
    fn no_achievements_when_nothing_met(){
        let ctx=context(0);
        let st=stats(0, 0, 0, 0, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        assert!(unlocked.is_empty(), "expected no achievements, got {:?}", unlocked);
    }
    #[test]
    fn first_review_unlocks_at_one_review(){
        let ctx=context(0);
        let st=stats(1, 0, 0, 0, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        assert_eq!(unlocked.len(), 1);
        assert_eq!(unlocked[0].id, "first_review");
        assert_eq!(unlocked[0].name, "First Review");
        assert!(unlocked[0].unlocked_at.is_some());
    }
    #[test]
    fn first_review_stays_unlocked_above_one(){
        let ctx=context(0);
        let st=stats(5, 0, 0, 0, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        assert_eq!(unlocked.len(), 1);
        assert_eq!(unlocked[0].id, "first_review");
    }
    #[test]
    fn streak_7_unlocks_at_seven(){
        let ctx=context(7);
        let st=stats(10, 0, 0, 0, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        let ids: Vec<String>=unlocked.iter().map(|a| a.id.clone()).collect();
        assert!(ids.contains(&"streak_7".to_string()));
        assert!(!ids.contains(&"streak_30".to_string()));
    }
    #[test]
    fn streak_30_unlocks_at_thirty(){
        let ctx=context(30);
        let st=stats(100, 0, 0, 0, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        let ids: Vec<String>=unlocked.iter().map(|a| a.id.clone()).collect();
        assert!(ids.contains(&"streak_7".to_string()));
        assert!(ids.contains(&"streak_30".to_string()));
    }
    #[test]
    fn level_5_unlocks_at_level_five(){
        let ctx=context(0);
        let st=stats(10, 0, 5, 0, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        let ids: Vec<String>=unlocked.iter().map(|a| a.id.clone()).collect();
        assert!(ids.contains(&"level_5".to_string()));
    }
    #[test]
    fn level_5_does_not_unlock_below_five(){
        let ctx=context(0);
        let st=stats(10, 0, 4, 0, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        let ids: Vec<String>=unlocked.iter().map(|a| a.id.clone()).collect();
        assert!(!ids.contains(&"level_5".to_string()));
    }
    #[test]
    fn perfect_day_unlocks_with_one_perfect_today(){
        let ctx=context(0);
        let st=stats(10, 0, 0, 1, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        let ids: Vec<String>=unlocked.iter().map(|a| a.id.clone()).collect();
        assert!(ids.contains(&"perfect_day".to_string()));
    }
    #[test]
    fn hundred_cards_unlocks_at_one_hundred(){
        let ctx=context(0);
        let st=stats(10, 100, 0, 0, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        let ids: Vec<String>=unlocked.iter().map(|a| a.id.clone()).collect();
        assert!(ids.contains(&"100_cards".to_string()));
    }
    #[test]
    fn hundred_cards_does_not_unlock_below_one_hundred(){
        let ctx=context(0);
        let st=stats(10, 99, 0, 0, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        let ids: Vec<String>=unlocked.iter().map(|a| a.id.clone()).collect();
        assert!(!ids.contains(&"100_cards".to_string()));
    }
    #[test]
    fn speed_demon_unlocks_under_three_seconds(){
        let ctx=context(0);
        let st=stats(5, 0, 0, 0, 2500);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        let ids: Vec<String>=unlocked.iter().map(|a| a.id.clone()).collect();
        assert!(ids.contains(&"speed_demon".to_string()));
    }
    #[test]
    fn speed_demon_does_not_unlock_at_threshold(){
        let ctx=context(0);
        // avg exactly 3000ms: condition is strictly less than.
        let st=stats(5, 0, 0, 0, 3000);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        let ids: Vec<String>=unlocked.iter().map(|a| a.id.clone()).collect();
        assert!(!ids.contains(&"speed_demon".to_string()));
    }
    #[test]
    fn speed_demon_does_not_unlock_with_no_reviews(){
        // avg 0 but total_reviews 0 -> guard prevents unlock.
        let ctx=context(0);
        let st=stats(0, 0, 0, 0, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        assert!(unlocked.is_empty());
    }
    #[test]
    fn multiple_achievements_unlock_at_once(){
        let ctx=context(30);
        let st=stats(200, 150, 6, 2, 2000);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        let ids: Vec<String>=unlocked.iter().map(|a| a.id.clone()).collect();
        // first_review (>=1), streak_7, streak_30, level_5, perfect_day, 100_cards, speed_demon.
        assert_eq!(unlocked.len(), 7);
        assert!(ids.contains(&"first_review".to_string()));
        assert!(ids.contains(&"streak_7".to_string()));
        assert!(ids.contains(&"streak_30".to_string()));
        assert!(ids.contains(&"level_5".to_string()));
        assert!(ids.contains(&"perfect_day".to_string()));
        assert!(ids.contains(&"100_cards".to_string()));
        assert!(ids.contains(&"speed_demon".to_string()));
    }
    #[test]
    fn achievements_carry_unlocked_at_timestamp(){
        let ctx=context(7);
        let st=stats(1, 0, 0, 0, 0);
        let unlocked=AchievementChecker::check_achievements(&ctx, &st);
        assert_eq!(unlocked.len(), 2);
        for a in &unlocked{
            assert!(a.unlocked_at.is_some(), "achievement {} missing unlocked_at", a.id);
        }
    }
    #[test]
    fn condition_met_total_reviews(){
        let ctx=context(0);
        let st=stats(5, 0, 0, 0, 0);
        assert!(AchievementChecker::condition_met(&AchievementCondition::TotalReviews(5), &ctx, &st));
        assert!(!AchievementChecker::condition_met(&AchievementCondition::TotalReviews(6), &ctx, &st));
    }
    #[test]
    fn condition_met_streak_days(){
        let ctx=context(10);
        let st=stats(0, 0, 0, 0, 0);
        assert!(AchievementChecker::condition_met(&AchievementCondition::StreakDays(10), &ctx, &st));
        assert!(!AchievementChecker::condition_met(&AchievementCondition::StreakDays(11), &ctx, &st));
    }
    #[test]
    fn condition_met_avg_review_time_strictly_less(){
        let ctx=context(0);
        let st=stats(1, 0, 0, 0, 2999);
        assert!(AchievementChecker::condition_met(&AchievementCondition::AvgReviewTimeMs(3000), &ctx, &st));
        assert!(!AchievementChecker::condition_met(&AchievementCondition::AvgReviewTimeMs(2999), &ctx, &st));
    }
    #[test]
    fn new_and_default_are_equivalent(){
        let _a=AchievementChecker::new();
        fn assert_default<T: Default>(){}
        assert_default::<AchievementChecker>();
    }
    #[test]
    fn gamification_stats_default_is_zeros(){
        let st=GamificationStats::default();
        assert_eq!(st, stats(0, 0, 0, 0, 0));
    }
}
