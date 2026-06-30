//! Study-mode factory and session interfaces (PLAN.md §3.4, AGENTS.md §5.2).
//!
//! [`StudyMode`] is the factory/strategy interface for a study mode (classic
//! flashcard, typed production, listening MC, …). It produces a
//! [`StudySession`] driven by the review loop. Both traits are object-safe so
//! the DI container can hold `Vec<Box<dyn StudyMode>>` and command handlers
//! can drive a `Box<dyn StudySession>` without knowing the concrete mode.
use crate::error::CoreError;
use crate::models::card::Card;
use crate::models::session::{Question, Answer, Feedback, ModeConfig, SessionProgress};
/// Factory + strategy interface for a single study mode.
///
/// Implementations are registered in the `ServiceContainer` and looked up by
/// [`StudyMode::id`]. [`StudyMode::create_session`] is the Factory Method
/// (AGENTS.md §5.2) returning a mode-specific [`StudySession`] trait object.
pub trait StudyMode: Send+Sync{
    /// Stable identifier (e.g. `"classic_flashcard"`); used as a registry key.
    fn id(&self) -> &str;
    /// Human-readable name shown in the UI; comes from localised strings.
    fn display_name(&self) -> &str;
    /// Build a new session over `cards` configured by `config`.
    fn create_session(&self, cards: Vec<Card>, config: ModeConfig) -> Result<Box<dyn StudySession>, CoreError>;
}
/// Stateful handle for one in-progress study session.
///
/// The frontend drives the session with `current_question` → `submit` →
/// `next` until `next` returns `Ok(None)`. All state lives in Rust; the UI
/// only renders the [`Question`] schema and forwards [`Answer`]s.
pub trait StudySession: Send+Sync{
    /// Current question, or `None` if the session has not started/finished.
    fn current_question(&self) -> Option<&Question>;
    /// Submit an answer for the current question and obtain feedback.
    fn submit(&mut self, answer: &Answer) -> Result<Feedback, CoreError>;
    /// Snapshot of session progress for UI progress bars.
    fn progress(&self) -> SessionProgress;
    /// Advance to the next question; `Ok(None)` means the session is done.
    fn next(&mut self) -> Result<Option<&Question>, CoreError>;
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::models::progress::Skill;
    use crate::models::session::QuestionType;
    struct DummyStudyMode;
    impl StudyMode for DummyStudyMode{
        fn id(&self) -> &str{
            "dummy"
        }
        fn display_name(&self) -> &str{
            "Dummy"
        }
        fn create_session(&self, cards: Vec<Card>, _config: ModeConfig) -> Result<Box<dyn StudySession>, CoreError>{
            let card_id=cards.first().map(|c| c.id).unwrap_or(0);
            let question=Question{
                card_id,
                skill: Skill::Reading,
                question_type: QuestionType::FrontText,
                prompt: "dummy prompt".to_string(),
                render_schema: serde_json::Value::Null,
                expected_answer: None,
            };
            Ok(Box::new(DummyStudySession{ question, answered: 0, correct: 0, total: 1 }))
        }
    }
    struct DummyStudySession{
        question: Question,
        answered: usize,
        correct: usize,
        total: usize,
    }
    impl StudySession for DummyStudySession{
        fn current_question(&self) -> Option<&Question>{
            Some(&self.question)
        }
        fn submit(&mut self, _answer: &Answer) -> Result<Feedback, CoreError>{
            self.answered+=1;
            self.correct+=1;
            Ok(Feedback{
                correct: true,
                grade: 5.0,
                explanation: None,
                xp_earned: 10,
            })
        }
        fn progress(&self) -> SessionProgress{
            SessionProgress{
                total: self.total,
                answered: self.answered,
                correct: self.correct,
            }
        }
        fn next(&mut self) -> Result<Option<&Question>, CoreError>{
            Ok(None)
        }
    }
    fn _assert_study_mode_object_safe(_: Box<dyn StudyMode>){}
    fn _assert_study_session_object_safe(_: Box<dyn StudySession>){}
    #[test]
    fn dummy_study_mode_creates_session(){
        let mode=DummyStudyMode;
        let config=ModeConfig{
            mode_id: "dummy".to_string(),
            settings: serde_json::Value::Null,
        };
        let mut session=mode.create_session(vec![], config).expect("create_session ok");
        assert!(session.current_question().is_some());
        let answer=Answer{ text: "resp".to_string(), chosen_option: None };
        let feedback=session.submit(&answer).expect("submit ok");
        assert!(feedback.correct);
        assert_eq!(session.progress().answered, 1);
        let next=session.next().expect("next ok");
        assert!(next.is_none());
    }
}
