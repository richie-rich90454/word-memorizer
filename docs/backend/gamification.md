# Gamification

`word-memorizer` rewards reviews through a `GamificationEngine` that runs a `Vec<Box<dyn GamificationRule>>` over each review and aggregates XP, achievements, and messages. The engine ships three default rules (flat XP, streak bonus, perfect bonus); plugins add more via `GamificationRule` (see [Plugin System](../architecture/plugin-system.md)). A `StreakTracker` tracks consecutive-day streaks with a freeze system, and `XpCalculator` derives the learner's level from cumulative XP. This realises the Strategy pattern from [AGENTS.md §5.2](../../AGENTS.md).

Source: [`core/src/traits/gamification_rule.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/traits/gamification_rule.rs), [`engine/src/gamification/`](https://github.com/your-org/word-memorizer/blob/main/engine/src/gamification/).

## `GamificationRule` trait

`GamificationRule` is the Strategy interface for one reward rule. The `GamificationEngine` evaluates every rule against a `GamificationContext` and folds the per-rule `GamificationOutcome`s into a single `GamificationResult`.

```rust
pub trait GamificationRule: Send+Sync{
    fn id(&self) -> &str;
    fn evaluate(&self, context: &GamificationContext) -> Result<GamificationOutcome, CoreError>;
}
pub struct GamificationContext{
    pub profile_id: String,
    pub card_id: String,
    pub feedback: Feedback,
    pub streak: i64,
}
pub struct GamificationOutcome{
    pub xp_awarded: i64,
    pub achievements: Vec<Achievement>,
    pub messages: Vec<String>,
}
```

`GamificationContext::feedback` is the `Feedback` produced by the study session for this review (correctness, grade, XP). `streak` is the current consecutive-day streak at the moment of evaluation.

## `GamificationEngine`

`GamificationEngine` owns the rule list and is the Strategy aggregator. Constructed with three default rules (flat XP, streak bonus, perfect bonus; PLAN.md §13). Rules are evaluated in registration order; the first error short-circuits the evaluation.

```rust
pub struct GamificationEngine{
    rules: Vec<Box<dyn GamificationRule>>,
}
impl GamificationEngine{
    pub fn new() -> Self;
    pub fn add_rule(&mut self, rule: Box<dyn GamificationRule>);
    pub fn rule_count(&self) -> usize;
    pub fn evaluate(&self, context: &GamificationContext) -> Result<GamificationResult, CoreError>;
}
```

`add_rule` is the plugin extension point — a plugin's rule is appended to the pipeline and evaluated after every previously-registered rule on each review.

## Default rules

| Rule id | XP awarded | Condition |
|---------|-----------|-----------|
| `flat_xp` | `+10` | every review |
| `streak_bonus` | `+min(streak, 20)` | scaled by current streak |
| `perfect_bonus` | `+5` | `feedback.grade >= 5.0` |

Constants:

```rust
const FLAT_XP_AWARD: i64=10;
const STREAK_BONUS_CAP: i64=20;
const PERFECT_BONUS: i64=5;
const PERFECT_GRADE: f32=5.0;
```

The streak bonus is capped at `20` so a very long streak cannot inflate XP without bound; the perfect bonus fires only at grade `5.0` or above. Messages from each rule are concatenated in evaluation order so the UI can show a breakdown (e.g. `"Flat +10 XP"`, `"Streak bonus +5 XP"`, `"Perfect review +5 XP"`).

## XP calculation (`XpCalculator`)

`XpCalculator` is a stateless helper that turns a review's base XP, the learner's current streak, and the review grade into the final XP award, and derives the learner's level from cumulative XP. Formulas (PLAN.md §13):

- **XP award:** `base_xp * streak_multiplier + perfect_bonus` where `streak_multiplier = min(1 + streak_days * 0.01, 1.5)` and `perfect_bonus = +5` when `grade >= 5.0`.
- **Level:** `level = floor(sqrt(total_xp / 100))`.
- **XP threshold for level `n+1`:** `(n+1)^2 * 100`.

```rust
impl XpCalculator{
    pub fn calculate_xp(base_xp: i64, streak_days: i64, grade: f32) -> i64;
    pub fn level_from_xp(total_xp: i64) -> i64;
    pub fn xp_for_next_level(current_level: i64) -> i64;
}
```

`calculate_xp(10, 50, 5.0)` = `10 * 1.5 + 5 = 20`. `level_from_xp(400)` = `floor(sqrt(4)) = 2`. `xp_for_next_level(2)` = `3^2 * 100 = 900`. The two functions are inverses at the boundary: `level_from_xp(xp_for_next_level(n)) == n + 1`.

## Streak tracking (`StreakTracker`)

`StreakTracker` owns the per-profile streak state: current and longest consecutive-day streaks, the daily XP counter and goal, and the streak-freeze pool. A freeze is consumed automatically when a day is missed (PLAN.md §13).

```rust
pub struct StreakTracker{
    current_streak: i64,
    longest_streak: i64,
    last_review_date: Option<NaiveDate>,
    freezes_available: i64,
    daily_goal: i64,
    xp_today: i64,
}
impl StreakTracker{
    pub fn new(daily_goal: i64) -> Self;
    pub fn record_review(&mut self, xp_earned: i64, date: NaiveDate);
    pub fn check_freeze_consumption(&mut self, today: NaiveDate) -> bool;
    pub fn recalculate_freezes(&mut self, days_met_goal_last_30: i64);
    pub fn day_complete(&self) -> bool;
    pub fn reset_daily_xp(&mut self);
}
```

`record_review` adds XP to `xp_today`; when the date differs from the last review date, the streak is advanced. A gap of more than one day first consumes available freezes (each freeze covers one missed day, advancing `last_review_date` by one day); if the gap cannot be fully covered, the streak lapses back to `1`.

### Freeze regeneration

```
freezes = ceil(sqrt(days_met_goal_last_30))
```

A negative input is clamped to `0` before the square root. `recalculate_freezes(9)` = `ceil(sqrt(9)) = 3` freezes. The pool is recomputed periodically from the count of goal-meeting days in the last 30 days.

### Daily goal

The default daily goal is `50` XP (`DEFAULT_DAILY_GOAL`). `day_complete` returns `true` once `xp_today >= daily_goal`. A negative `daily_goal` is clamped to `0` so a misconfigured goal never reports a completed day. `reset_daily_xp` is called at the day boundary.

## Achievements

Achievements are defined in `app/src-tauri/resources/achievements.json` (id, name, description, condition). Each `GamificationRule` can emit `Achievement`s in its `GamificationOutcome`; the engine aggregates them into `GamificationResult::achievements`. Plugins add custom achievements by registering a rule that unlocks them based on `GamificationContext` signals.

## Usage example

```rust
let engine=GamificationEngine::new();
let ctx=GamificationContext{
    profile_id: "p1".to_string(),
    card_id: "c1".to_string(),
    feedback: Feedback{ correct: true, grade: 5.0, explanation: None, xp_earned: 0 },
    streak: 5,
};
let result=engine.evaluate(&ctx).expect("evaluate ok");
// 10 (flat) + 5 (streak, min(5, 20)) + 5 (perfect) = 20.
assert_eq!(result.total_xp, 20);
assert_eq!(result.messages.len(), 3);
```

## Cross-links

- [Architecture Overview](../architecture/overview.md) — Strategy pattern in the workspace.
- [Study Modes](./study-modes.md) — `Feedback::grade` feeds the gamification engine.
- [Plugin System](../architecture/plugin-system.md) — `Plugin::provide_gamification_rules` extension point.
- [SM-2 SRS Engine](./srs-engine.md) — `Feedback` grades originate from the scheduler.
