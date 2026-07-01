//! Gamification engine (PLAN.md §13, AGENTS.md §5.2).
//!
//! [`GamificationEngine`] is the Strategy aggregator: it owns a
//! `Vec<Box<dyn GamificationRule>>` and evaluates every rule against a
//! [`GamificationContext`], folding the per-rule [`GamificationOutcome`]s
//! into a single [`GamificationResult`]. Plugins extend the reward pipeline
//! by pushing additional rules via [`GamificationEngine::add_rule`].
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::gamification::Achievement;
use word_memorizer_core::traits::gamification_rule::{GamificationContext, GamificationOutcome, GamificationRule};
/// Flat XP awarded for any review (PLAN.md §13).
const FLAT_XP_AWARD: i64=10;
/// Cap on the streak-based XP bonus (PLAN.md §13: `min(streak, 20)`).
const STREAK_BONUS_CAP: i64=20;
/// Bonus XP awarded for a perfect (`grade >= 5.0`) review.
const PERFECT_BONUS: i64=5;
/// Perfect grade threshold.
const PERFECT_GRADE: f32=5.0;
/// Number of default rules registered by [`GamificationEngine::new`].
const DEFAULT_RULE_COUNT: usize=3;
/// Aggregated reward output of a full gamification evaluation.
///
/// Produced by [`GamificationEngine::evaluate`] after running every
/// registered [`GamificationRule`]. Callers persist `total_xp` against the
/// profile, unlock the `achievements`, and surface the `messages` to the UI.
#[derive(Debug, Clone, PartialEq)]
pub struct GamificationResult{
    /// Total XP to award for this review (sum across all rules).
    pub total_xp: i64,
    /// Achievements unlocked by any rule (deduplicated by callers if needed).
    pub achievements: Vec<Achievement>,
    /// Human-readable messages from all rules, in evaluation order.
    pub messages: Vec<String>,
}
/// Strategy aggregator that runs every registered [`GamificationRule`].
///
/// Constructed with three default rules (flat XP, streak bonus, perfect bonus;
/// see PLAN.md §13). Plugins add additional rules — new XP sources or custom
/// achievements — by calling [`GamificationEngine::add_rule`].
pub struct GamificationEngine{
    rules: Vec<Box<dyn GamificationRule>>,
}
impl GamificationEngine{
    /// Create a new engine pre-loaded with the three default rules.
    ///
    /// The default pipeline is:
    /// 1. [`FlatXpRule`] — `+10` XP for any review.
    /// 2. [`StreakBonusRule`] — `+min(streak, 20)` XP scaled by the current streak.
    /// 3. [`PerfectBonusRule`] — `+5` XP when the review grade is `>= 5.0`.
    pub fn new() -> Self{
        let mut rules: Vec<Box<dyn GamificationRule>>=Vec::with_capacity(DEFAULT_RULE_COUNT);
        rules.push(Box::new(FlatXpRule));
        rules.push(Box::new(StreakBonusRule));
        rules.push(Box::new(PerfectBonusRule));
        GamificationEngine{ rules }
    }
    /// Register an additional gamification rule (plugin extension point).
    ///
    /// The rule is appended to the end of the pipeline and will be evaluated
    /// after every previously-registered rule on each call to
    /// [`GamificationEngine::evaluate`].
    pub fn add_rule(&mut self, rule: Box<dyn GamificationRule>){
        self.rules.push(rule);
    }
    /// Number of rules currently registered.
    pub fn rule_count(&self) -> usize{
        self.rules.len()
    }
    /// Evaluate every rule against `context`, aggregating their outcomes.
    ///
    /// Rules are evaluated in registration order. The first rule that returns
    /// an [`Err`] short-circuits the evaluation and propagates the error;
    /// otherwise XP, achievements, and messages are concatenated.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError`] verbatim from the first failing rule.
    pub fn evaluate(&self, context: &GamificationContext) -> Result<GamificationResult, CoreError>{
        let mut total_xp=0i64;
        let mut achievements: Vec<Achievement>=vec![];
        let mut messages: Vec<String>=vec![];
        for rule in &self.rules{
            let outcome=rule.evaluate(context)?;
            total_xp+=outcome.xp_awarded;
            achievements.extend(outcome.achievements);
            messages.extend(outcome.messages);
        }
        Ok(GamificationResult{ total_xp, achievements, messages })
    }
}
impl Default for GamificationEngine{
    fn default() -> Self{
        GamificationEngine::new()
    }
}
/// Award a flat `+10` XP for every review.
struct FlatXpRule;
impl GamificationRule for FlatXpRule{
    fn id(&self) -> &str{
        "flat_xp"
    }
    fn evaluate(&self, _context: &GamificationContext) -> Result<GamificationOutcome, CoreError>{
        Ok(GamificationOutcome{
            xp_awarded: FLAT_XP_AWARD,
            achievements: vec![],
            messages: vec![format!("Flat +{} XP", FLAT_XP_AWARD)],
        })
    }
}
/// Award `min(streak, 20)` XP scaled by the current streak (PLAN.md §13).
struct StreakBonusRule;
impl GamificationRule for StreakBonusRule{
    fn id(&self) -> &str{
        "streak_bonus"
    }
    fn evaluate(&self, context: &GamificationContext) -> Result<GamificationOutcome, CoreError>{
        let bonus=context.streak.min(STREAK_BONUS_CAP);
        let messages=if bonus>0{
            vec![format!("Streak bonus +{} XP", bonus)]
        }
        else{
            vec![]
        };
        Ok(GamificationOutcome{
            xp_awarded: bonus,
            achievements: vec![],
            messages,
        })
    }
}
/// Award `+5` XP when the review grade is `>= 5.0` (PLAN.md §13).
struct PerfectBonusRule;
impl GamificationRule for PerfectBonusRule{
    fn id(&self) -> &str{
        "perfect_bonus"
    }
    fn evaluate(&self, context: &GamificationContext) -> Result<GamificationOutcome, CoreError>{
        if context.feedback.grade>=PERFECT_GRADE{
            Ok(GamificationOutcome{
                xp_awarded: PERFECT_BONUS,
                achievements: vec![],
                messages: vec![format!("Perfect review +{} XP", PERFECT_BONUS)],
            })
        }
        else{
            Ok(GamificationOutcome{
                xp_awarded: 0,
                achievements: vec![],
                messages: vec![],
            })
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use word_memorizer_core::models::session::Feedback;
    fn context(grade: f32, streak: i64) -> GamificationContext{
        GamificationContext{
            profile_id: "p1".to_string(),
            card_id: "c1".to_string(),
            feedback: Feedback{
                correct: true,
                grade,
                explanation: None,
                xp_earned: 0,
            },
            streak,
        }
    }
    struct StaticRule;
    impl GamificationRule for StaticRule{
        fn id(&self) -> &str{
            "static_test"
        }
        fn evaluate(&self, _context: &GamificationContext) -> Result<GamificationOutcome, CoreError>{
            Ok(GamificationOutcome{
                xp_awarded: 7,
                achievements: vec![],
                messages: vec!["static +7".to_string()],
            })
        }
    }
    struct FailingRule;
    impl GamificationRule for FailingRule{
        fn id(&self) -> &str{
            "failing"
        }
        fn evaluate(&self, _context: &GamificationContext) -> Result<GamificationOutcome, CoreError>{
            Err(CoreError::InvalidInput("rule failed".to_string()))
        }
    }
    struct AchievementRule;
    impl GamificationRule for AchievementRule{
        fn id(&self) -> &str{
            "achievement_test"
        }
        fn evaluate(&self, _context: &GamificationContext) -> Result<GamificationOutcome, CoreError>{
            Ok(GamificationOutcome{
                xp_awarded: 0,
                achievements: vec![Achievement{
                    id: "test_achievement".to_string(),
                    name: "Test".to_string(),
                    description: "Test achievement".to_string(),
                    unlocked_at: None,
                }],
                messages: vec![],
            })
        }
    }
    #[test]
    fn new_creates_engine_with_three_default_rules(){
        let engine=GamificationEngine::new();
        assert_eq!(engine.rule_count(), 3);
    }
    #[test]
    fn default_matches_new(){
        let default=GamificationEngine::default();
        let newed=GamificationEngine::new();
        assert_eq!(default.rule_count(), newed.rule_count());
    }
    #[test]
    fn add_rule_appends_to_pipeline(){
        let mut engine=GamificationEngine::new();
        assert_eq!(engine.rule_count(), 3);
        engine.add_rule(Box::new(StaticRule));
        assert_eq!(engine.rule_count(), 4);
    }
    #[test]
    fn evaluate_aggregates_xp_from_all_default_rules(){
        // grade 5.0, streak 0: 10 (flat) + 0 (streak) + 5 (perfect) = 15.
        let engine=GamificationEngine::new();
        let ctx=context(5.0, 0);
        let result=engine.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(result.total_xp, 15);
    }
    #[test]
    fn evaluate_flat_xp_only_when_not_perfect_and_no_streak(){
        // grade 3.0, streak 0: 10 + 0 + 0 = 10.
        let engine=GamificationEngine::new();
        let ctx=context(3.0, 0);
        let result=engine.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(result.total_xp, 10);
    }
    #[test]
    fn evaluate_streak_bonus_capped_at_twenty(){
        // streak 100 -> min(100, 20) = 20. grade 3.0 -> 10 + 20 + 0 = 30.
        let engine=GamificationEngine::new();
        let ctx=context(3.0, 100);
        let result=engine.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(result.total_xp, 30);
    }
    #[test]
    fn evaluate_streak_bonus_uses_actual_streak_below_cap(){
        // streak 5 -> 5. grade 5.0 -> 10 + 5 + 5 = 20.
        let engine=GamificationEngine::new();
        let ctx=context(5.0, 5);
        let result=engine.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(result.total_xp, 20);
    }
    #[test]
    fn evaluate_perfect_bonus_at_grade_five(){
        // grade 5.0, streak 0: 10 + 0 + 5 = 15.
        let engine=GamificationEngine::new();
        let ctx=context(5.0, 0);
        let result=engine.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(result.total_xp, 15);
    }
    #[test]
    fn evaluate_no_perfect_bonus_below_grade_five(){
        // grade 4.99 -> no perfect bonus. streak 0: 10 + 0 + 0 = 10.
        let engine=GamificationEngine::new();
        let ctx=context(4.99, 0);
        let result=engine.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(result.total_xp, 10);
    }
    #[test]
    fn evaluate_aggregates_messages_in_order(){
        let engine=GamificationEngine::new();
        let ctx=context(5.0, 5);
        let result=engine.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(result.messages.len(), 3);
        assert_eq!(result.messages[0], "Flat +10 XP");
        assert_eq!(result.messages[1], "Streak bonus +5 XP");
        assert_eq!(result.messages[2], "Perfect review +5 XP");
    }
    #[test]
    fn evaluate_minimal_messages_when_no_bonus_awarded(){
        // grade 3.0, streak 0: only flat rule emits a message.
        let engine=GamificationEngine::new();
        let ctx=context(3.0, 0);
        let result=engine.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(result.messages.len(), 1);
        assert_eq!(result.messages[0], "Flat +10 XP");
    }
    #[test]
    fn evaluate_includes_achievements_from_custom_rule(){
        let mut engine=GamificationEngine::new();
        engine.add_rule(Box::new(AchievementRule));
        let ctx=context(3.0, 0);
        let result=engine.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(result.achievements.len(), 1);
        assert_eq!(result.achievements[0].id, "test_achievement");
    }
    #[test]
    fn evaluate_custom_rule_xp_added_to_total(){
        let mut engine=GamificationEngine::new();
        engine.add_rule(Box::new(StaticRule));
        let ctx=context(3.0, 0);
        let result=engine.evaluate(&ctx).expect("evaluate ok");
        // 10 (flat) + 0 (streak) + 0 (perfect) + 7 (static) = 17.
        assert_eq!(result.total_xp, 17);
    }
    #[test]
    fn evaluate_propagates_error_from_failing_rule(){
        let mut engine=GamificationEngine::new();
        engine.add_rule(Box::new(FailingRule));
        let ctx=context(3.0, 0);
        let err=engine.evaluate(&ctx).expect_err("evaluate should error");
        assert!(matches!(err, CoreError::InvalidInput(_)));
    }
    #[test]
    fn evaluate_empty_engine_returns_zero_result(){
        let engine=GamificationEngine{ rules: vec![] };
        let ctx=context(3.0, 0);
        let result=engine.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(result.total_xp, 0);
        assert!(result.achievements.is_empty());
        assert!(result.messages.is_empty());
    }
    #[test]
    fn flat_xp_rule_id_is_flat_xp(){
        let rule=FlatXpRule;
        assert_eq!(rule.id(), "flat_xp");
    }
    #[test]
    fn streak_bonus_rule_id_is_streak_bonus(){
        let rule=StreakBonusRule;
        assert_eq!(rule.id(), "streak_bonus");
    }
    #[test]
    fn perfect_bonus_rule_id_is_perfect_bonus(){
        let rule=PerfectBonusRule;
        assert_eq!(rule.id(), "perfect_bonus");
    }
    #[test]
    fn flat_xp_rule_awards_ten(){
        let rule=FlatXpRule;
        let ctx=context(0.0, 0);
        let outcome=rule.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(outcome.xp_awarded, 10);
        assert!(outcome.achievements.is_empty());
        assert_eq!(outcome.messages.len(), 1);
    }
    #[test]
    fn streak_bonus_rule_capped_at_twenty(){
        let rule=StreakBonusRule;
        let ctx=context(0.0, 100);
        let outcome=rule.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(outcome.xp_awarded, 20);
    }
    #[test]
    fn streak_bonus_rule_uses_actual_streak(){
        let rule=StreakBonusRule;
        let ctx=context(0.0, 7);
        let outcome=rule.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(outcome.xp_awarded, 7);
    }
    #[test]
    fn streak_bonus_rule_zero_streak_no_message(){
        let rule=StreakBonusRule;
        let ctx=context(0.0, 0);
        let outcome=rule.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(outcome.xp_awarded, 0);
        assert!(outcome.messages.is_empty());
    }
    #[test]
    fn perfect_bonus_rule_awards_five_at_grade_five(){
        let rule=PerfectBonusRule;
        let ctx=context(5.0, 0);
        let outcome=rule.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(outcome.xp_awarded, 5);
        assert_eq!(outcome.messages.len(), 1);
    }
    #[test]
    fn perfect_bonus_rule_awards_zero_below_grade_five(){
        let rule=PerfectBonusRule;
        let ctx=context(4.99, 0);
        let outcome=rule.evaluate(&ctx).expect("evaluate ok");
        assert_eq!(outcome.xp_awarded, 0);
        assert!(outcome.messages.is_empty());
    }
    #[test]
    fn gamification_result_fields_are_public(){
        let result=GamificationResult{
            total_xp: 42,
            achievements: vec![],
            messages: vec!["hi".to_string()],
        };
        assert_eq!(result.total_xp, 42);
        assert_eq!(result.messages, vec!["hi".to_string()]);
    }
    fn assert_default_implemented<T: Default>(){}
    #[test]
    fn default_is_implemented(){
        assert_default_implemented::<GamificationEngine>();
    }
}
