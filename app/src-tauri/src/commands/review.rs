//! Review and study-session Tauri commands (PLAN.md §5.2, §9).
//!
//! This module bridges the SRS engine, study-mode factories, and the database
//! to drive the review loop. It also exposes a [`SessionRegistry`] that holds
//! active `Box<dyn StudySession>` handles keyed by a generated session ID.
use std::collections::HashMap;
use std::sync::Mutex;
use uuid::Uuid;
use word_memorizer_core::di::ServiceContainer;
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::card::CardWithMeta;
use word_memorizer_core::models::progress::{Skill, SkillProgress};
use word_memorizer_core::models::session::{Answer, Feedback, ModeConfig, Question, SessionProgress};
use word_memorizer_core::traits::study_mode::StudySession;
use word_memorizer_core::traits::{Grade, ReviewContext};
use crate::db::DatabaseRepository;
/// Default SM-2 ease factor for a brand-new card.
const DEFAULT_EASE: f64=2.5;
/// Default starting interval before the first review.
const DEFAULT_INTERVAL: i32=0;
/// Default starting repetition count.
const DEFAULT_REPS: i32=0;
/// Placeholder proficiency level (0.0–1.0) until profile settings exist.
const DEFAULT_PROFICIENCY: f64=0.5;
/// In-process registry of active study sessions keyed by session ID.
///
/// Sessions are stored behind a [`Mutex`] so `submit`/`next` (which take
/// `&mut self`) can be invoked from Tauri commands. The registry is
/// `Send+Sync` because `Box<dyn StudySession>: Send+Sync`.
pub struct SessionRegistry{
    sessions: Mutex<HashMap<String, Box<dyn StudySession>>>,
}
impl SessionRegistry{
    /// Create an empty registry.
    pub fn new() -> Self{
        SessionRegistry{ sessions: Mutex::new(HashMap::new()) }
    }
    /// Store `session` under `id`.
    pub fn insert(&self, id: String, session: Box<dyn StudySession>){
        if let Ok(mut guard)=self.sessions.lock(){
            guard.insert(id, session);
        }
    }
    /// Submit `answer` to the session identified by `id`.
    pub fn submit(&self, id: &str, answer: &Answer) -> Result<Feedback, String>{
        let mut guard=self.sessions.lock().map_err(|e| e.to_string())?;
        let session=guard.get_mut(id).ok_or_else(|| format!("session not found: {}", id))?;
        session.submit(answer).map_err(|e| e.to_string())
    }
    /// Advance the session to the next question, returning it cloned.
    pub fn advance(&self, id: &str) -> Result<Option<Question>, String>{
        let mut guard=self.sessions.lock().map_err(|e| e.to_string())?;
        let session=guard.get_mut(id).ok_or_else(|| format!("session not found: {}", id))?;
        let next=session.next().map_err(|e| e.to_string())?;
        Ok(next.cloned())
    }
    /// Snapshot of session progress.
    pub fn progress(&self, id: &str) -> Result<SessionProgress, String>{
        let guard=self.sessions.lock().map_err(|e| e.to_string())?;
        let session=guard.get(id).ok_or_else(|| format!("session not found: {}", id))?;
        Ok(session.progress())
    }
}
impl Default for SessionRegistry{
    fn default() -> Self{
        SessionRegistry::new()
    }
}
/// Handle returned by [`start_study_session`] so the frontend can drive the
/// session with `submit_answer` / `advance_session` / `get_session_progress`.
#[derive(serde::Serialize)]
pub struct StudySessionHandle{
    /// Generated session identifier.
    pub session_id: String,
    /// First question of the session, if any.
    pub first_question: Option<Question>,
    /// Total number of questions in the session.
    pub total: usize,
}
/// Return up to `limit` cards whose next review is due for `profile_id`.
#[tauri::command]
pub async fn get_due_cards(
    profile_id: String,
    limit: i64,
    state: tauri::State<'_, DatabaseRepository>,
) -> Result<Vec<CardWithMeta>, String>{
    state.get_due_cards(&profile_id, limit)
        .await
        .map_err(|e| e.to_string())
}
/// Apply `grade` to the card's `skill` SRS state and persist the update.
///
/// Fetches the existing [`SkillProgress`] (or creates a fresh one with SM-2
/// defaults), calls [`SrsEngine::review`](word_memorizer_core::traits::SrsEngine::review),
/// saves the result, and returns the updated progress.
#[tauri::command]
pub async fn submit_review(
    card_id: String,
    profile_id: String,
    grade: Grade,
    skill: Skill,
    db: tauri::State<'_, DatabaseRepository>,
    container: tauri::State<'_, ServiceContainer>,
) -> Result<SkillProgress, String>{
    let card=db.get_card(&card_id).await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("card not found: {}", card_id))?;
    let existing=db.get_skill_progress(&card_id, &profile_id).await
        .map_err(|e| e.to_string())?;
    let current=match existing.into_iter().find(|p| p.skill==skill){
        Some(p) => p,
        None => SkillProgress{
            id: 0,
            card_id: 0,
            profile_id: 0,
            skill,
            ease_factor: DEFAULT_EASE,
            interval_days: DEFAULT_INTERVAL,
            repetitions: DEFAULT_REPS,
            next_review: chrono::Utc::now().naive_utc(),
            last_review: None,
        },
    };
    let context=ReviewContext{
        card_frequency: card.data.frequency,
        user_proficiency_level: DEFAULT_PROFICIENCY,
    };
    let updated=container.srs_engine().review(&current, grade, &context)
        .map_err(|e| e.to_string())?;
    db.upsert_skill_progress(&card_id, &profile_id, &updated)
        .await
        .map_err(|e| e.to_string())?;
    Ok(updated)
}
/// Create a study session from `card_ids` using the registered study mode.
///
/// Fetches each card from the DB, builds a [`ModeConfig`], and asks the
/// container's [`StudyMode`](word_memorizer_core::traits::StudyMode) to
/// produce a [`StudySession`]. The session is stored in [`SessionRegistry`]
/// and a [`StudySessionHandle`] is returned.
#[tauri::command]
pub async fn start_study_session(
    card_ids: Vec<String>,
    mode_id: String,
    settings: serde_json::Value,
    db: tauri::State<'_, DatabaseRepository>,
    container: tauri::State<'_, ServiceContainer>,
    sessions: tauri::State<'_, SessionRegistry>,
) -> Result<StudySessionHandle, String>{
    let mut cards=Vec::with_capacity(card_ids.len());
    for id in &card_ids{
        if let Some(card)=db.get_card(id).await.map_err(|e| e.to_string())?{
            cards.push(card);
        }
    }
    let study_mode=container.study_mode()
        .ok_or_else(|| "no study mode registered".to_string())?;
    let config=ModeConfig{ mode_id, settings };
    let mut session=study_mode.create_session(cards, config)
        .map_err(|e| e.to_string())?;
    let first_question=session.current_question().cloned();
    let total=session.progress().total;
    let session_id=format!("session-{}", Uuid::new_v4());
    let handle=StudySessionHandle{
        session_id: session_id.clone(),
        first_question,
        total,
    };
    sessions.insert(session_id, session);
    Ok(handle)
}
/// Submit `answer` to the session identified by `session_id`.
#[tauri::command]
pub async fn submit_answer(
    session_id: String,
    answer: Answer,
    sessions: tauri::State<'_, SessionRegistry>,
) -> Result<Feedback, String>{
    sessions.submit(&session_id, &answer)
}
/// Advance the session to the next question, returning it (or `None` if done).
#[tauri::command]
pub async fn advance_session(
    session_id: String,
    sessions: tauri::State<'_, SessionRegistry>,
) -> Result<Option<Question>, String>{
    sessions.advance(&session_id)
}
/// Snapshot of session progress for UI progress bars.
#[tauri::command]
pub async fn get_session_progress(
    session_id: String,
    sessions: tauri::State<'_, SessionRegistry>,
) -> Result<SessionProgress, String>{
    sessions.progress(&session_id)
}
#[cfg(test)]
mod tests{
    use super::*;
    use word_memorizer_core::models::session::Answer;
    fn make_answer(text: &str) -> Answer{
        Answer{ text: text.to_string(), chosen_option: None }
    }
    #[test]
    fn session_registry_insert_and_progress_unknown_returns_err(){
        let registry=SessionRegistry::new();
        let result=registry.progress("nonexistent");
        assert!(result.is_err());
    }
    #[test]
    fn session_registry_submit_unknown_returns_err(){
        let registry=SessionRegistry::new();
        let answer=make_answer("test");
        let result=registry.submit("nonexistent", &answer);
        assert!(result.is_err());
    }
    #[test]
    fn session_registry_advance_unknown_returns_err(){
        let registry=SessionRegistry::new();
        let result=registry.advance("nonexistent");
        assert!(result.is_err());
    }
    #[test]
    fn session_registry_default_is_empty(){
        let registry=SessionRegistry::default();
        assert!(registry.progress("any").is_err());
    }
    #[test]
    fn study_session_handle_has_expected_fields(){
        let handle=StudySessionHandle{
            session_id: "session-1".to_string(),
            first_question: None,
            total: 10,
        };
        let json=serde_json::to_string(&handle).expect("serialize");
        assert!(json.contains("session-1"));
        assert!(json.contains("\"total\":10"));
    }
    #[test]
    fn default_proficiency_is_valid_range(){
        assert!(DEFAULT_PROFICIENCY>=0.0 && DEFAULT_PROFICIENCY<=1.0);
    }
    #[test]
    fn default_ease_matches_sm2(){
        assert_eq!(DEFAULT_EASE, 2.5);
    }
}
