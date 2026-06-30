//! Gamification rule interface (PLAN.md §13, AGENTS.md §5.2).
//!
//! [`GamificationRule`] is the Strategy interface for one reward rule. The
//! `GamificationEngine` in the `engine` crate evaluates a
//! `Vec<Box<dyn GamificationRule>>` after each review and aggregates the
//! resulting [`GamificationOutcome`]s. Plugins can register additional rules
//! (new XP sources, custom achievements) via the plugin system.
use crate::error::CoreError;
use crate::models::gamification::Achievement;
use crate::models::session::Feedback;
/// Inputs to a single gamification rule evaluation.
#[derive(Debug, Clone)]
pub struct GamificationContext{
    /// Profile the review belongs to.
    pub profile_id: String,
    /// Card that was reviewed.
    pub card_id: String,
    /// Feedback produced by the study session for this review.
    pub feedback: Feedback,
    /// Current streak in days at the moment of evaluation.
    pub streak: i64,
}
/// Reward output of a single gamification rule.
#[derive(Debug, Clone)]
pub struct GamificationOutcome{
    /// XP this rule wants to award.
    pub xp_awarded: i64,
    /// Achievements this rule wants to unlock.
    pub achievements: Vec<Achievement>,
    /// Human-readable messages to surface to the UI.
    pub messages: Vec<String>,
}
/// Strategy interface for one gamification rule (AGENTS.md §5.2).
pub trait GamificationRule: Send+Sync{
    /// Stable rule identifier (e.g. `"flat_xp"`, `"streak_bonus"`).
    fn id(&self) -> &str;
    /// Decide what reward (if any) applies for `context`.
    fn evaluate(&self, context: &GamificationContext) -> Result<GamificationOutcome, CoreError>;
}
#[cfg(test)]
mod tests{
    use super::*;
    struct FlatXpRule;
    impl GamificationRule for FlatXpRule{
        fn id(&self) -> &str{
            "flat_xp"
        }
        fn evaluate(&self, _context: &GamificationContext) -> Result<GamificationOutcome, CoreError>{
            Ok(GamificationOutcome{
                xp_awarded: 10,
                achievements: vec![],
                messages: vec![],
            })
        }
    }
    fn _assert_object_safe(_: Box<dyn GamificationRule>){}
    #[test]
    fn flat_xp_rule_awards_ten_xp(){
        let rule=FlatXpRule;
        let context=GamificationContext{
            profile_id: "p1".to_string(),
            card_id: "c1".to_string(),
            feedback: Feedback{
                correct: true,
                grade: 5.0,
                explanation: None,
                xp_earned: 0,
            },
            streak: 3,
        };
        let outcome=rule.evaluate(&context).expect("evaluate ok");
        assert_eq!(outcome.xp_awarded, 10);
        assert!(outcome.achievements.is_empty());
        assert!(outcome.messages.is_empty());
        assert_eq!(rule.id(), "flat_xp");
    }
}
