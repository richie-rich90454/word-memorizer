//! Stats and gamification Tauri commands (PLAN.md §5.2, §13).
//!
//! Returns aggregate XP, level, streak, achievements, and review history
//! for the frontend stats dashboard. Level is derived from total XP via
//! `floor(sqrt(total_xp / 100))` (PLAN.md §13).
use crate::db::DatabaseRepository;
use word_memorizer_core::models::gamification::Achievement;
/// Aggregate stats payload for the stats dashboard.
#[derive(serde::Serialize)]
pub struct StatsResponse{
    /// Cumulative XP.
    pub total_xp: i64,
    /// Current consecutive-day streak.
    pub current_streak: i64,
    /// Longest streak ever achieved.
    pub longest_streak: i64,
    /// Derived level: `floor(sqrt(total_xp / 100))`.
    pub level: i64,
    /// All unlocked achievements for the profile.
    pub achievements: Vec<Achievement>,
}
/// One review record in the history list.
#[derive(serde::Serialize)]
pub struct ReviewRecord{
    /// Domain ID of the reviewed card.
    pub card_id: String,
    /// When the review happened.
    pub reviewed_at: chrono::NaiveDateTime,
    /// Numeric grade (0.0–6.0).
    pub grade: f32,
}
/// XP divisor for the level formula (PLAN.md §13).
const LEVEL_DIVISOR: f64=100.0;
/// Return aggregate stats for `profile_id`.
#[tauri::command]
pub async fn get_stats(
    profile_id: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<StatsResponse, String>{
    let stats=state.get_gamification_stats(&profile_id)
        .await
        .map_err(|e| e.to_string())?;
    let achievements=state.list_achievements(&profile_id)
        .await
        .map_err(|e| e.to_string())?;
    let (total_xp, current_streak, longest_streak)=match stats{
        Some(s) => (s.total_xp, s.current_streak, s.longest_streak),
        None => (0, 0, 0),
    };
    let level=calculate_level(total_xp);
    Ok(StatsResponse{
        total_xp,
        current_streak,
        longest_streak,
        level,
        achievements,
    })
}
/// Return review history for `profile_id` over the last `days` days.
///
/// Phase 2 stub: the database has no `review_history` table yet, so this
/// returns an empty list. A later phase will add the table and populate it
/// from [`submit_review`](super::review::submit_review).
#[tauri::command]
pub async fn get_review_history(
    _profile_id: String,
    _days: i32,
    _state: tauri::State<'_, DatabaseRepository>,
) -> Result<Vec<ReviewRecord>, String>{
    Ok(Vec::new())
}
/// List all unlocked achievements for `profile_id`.
#[tauri::command]
pub async fn get_achievements(
    profile_id: String,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<Vec<Achievement>, String>{
    state.list_achievements(&profile_id)
        .await
        .map_err(|e| e.to_string())
}
/// Derive level from total XP: `floor(sqrt(total_xp / 100))`.
fn calculate_level(total_xp: i64) -> i64{
    if total_xp<=0{
        return 0;
    }
    (total_xp as f64 / LEVEL_DIVISOR).sqrt().floor() as i64
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn level_zero_for_zero_xp(){
        assert_eq!(calculate_level(0), 0);
    }
    #[test]
    fn level_zero_for_negative_xp(){
        assert_eq!(calculate_level(-100), 0);
    }
    #[test]
    fn level_one_for_100_xp(){
        assert_eq!(calculate_level(100), 1);
    }
    #[test]
    fn level_five_for_2500_xp(){
        assert_eq!(calculate_level(2500), 5);
    }
    #[test]
    fn level_ten_for_10000_xp(){
        assert_eq!(calculate_level(10000), 10);
    }
    #[test]
    fn stats_response_serializes(){
        let response=StatsResponse{
            total_xp: 500,
            current_streak: 3,
            longest_streak: 7,
            level: 2,
            achievements: Vec::new(),
        };
        let json=serde_json::to_string(&response).expect("serialize");
        assert!(json.contains("\"total_xp\":500"));
        assert!(json.contains("\"level\":2"));
    }
    #[test]
    fn review_record_serializes(){
        let record=ReviewRecord{
            card_id: "card-1".to_string(),
            reviewed_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            grade: 4.5,
        };
        let json=serde_json::to_string(&record).expect("serialize");
        assert!(json.contains("card-1"));
        assert!(json.contains("4.5"));
    }
}
