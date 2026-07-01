//! Classic flashcard study mode (PLAN.md §4.2, AGENTS.md §5.2).
//!
//! [`ClassicFlashcardMode`] shows the card spelling as the prompt and expects
//! the learner to flip the card and self‑grade. [`ClassicFlashcardSession`] is
//! the stateful handle driven by the review loop: `current_question` →
//! `submit` → `next` until `next` returns `Ok(None)`.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::card::Card;
use word_memorizer_core::models::progress::Skill;
use word_memorizer_core::models::session::{Answer, Feedback, ModeConfig, Question, QuestionType, SessionProgress};
use word_memorizer_core::traits::study_mode::{StudyMode, StudySession};
use super::base::{build_question, extract_first_definition};
/// XP earned per self‑graded flip.
const XP_PER_FLIP: i32=10;
/// Default grade when the submitted text is not a parseable number.
const DEFAULT_GRADE: f32=3.0;
/// Self‑graded flashcard study mode.
///
/// Construct via [`ClassicFlashcardMode::new`] or [`Default`]. Each card is
/// shown as a front‑only flashcard; the learner flips it and self‑grades with
/// a numeric answer text (parsed to a 0‑5 grade, defaulting to `3.0`).
pub struct ClassicFlashcardMode;
impl ClassicFlashcardMode{
    /// Create a new classic flashcard mode.
    pub fn new() -> Self{
        ClassicFlashcardMode
    }
}
impl Default for ClassicFlashcardMode{
    fn default() -> Self{
        Self::new()
    }
}
impl StudyMode for ClassicFlashcardMode{
    fn id(&self) -> &str{
        "classic_flashcard"
    }
    fn display_name(&self) -> &str{
        "Classic Flashcard"
    }
    fn create_session(&self, cards: Vec<Card>, _config: ModeConfig) -> Result<Box<dyn StudySession>, CoreError>{
        Ok(Box::new(ClassicFlashcardSession::new(cards)))
    }
}
/// Stateful session for [`ClassicFlashcardMode`].
///
/// Iterates through `cards` in order, building a [`Question`] per card whose
/// `render_schema` describes a flashcard widget (front = spelling, back =
/// definitions). Submit is always self‑graded correct.
pub struct ClassicFlashcardSession{
    cards: Vec<Card>,
    current_index: usize,
    current_question: Option<Question>,
    answered: usize,
    correct: usize,
}
impl ClassicFlashcardSession{
    /// Build a session that iterates through `cards` in order.
    pub fn new(cards: Vec<Card>) -> Self{
        let mut session=ClassicFlashcardSession{
            cards,
            current_index: 0,
            current_question: None,
            answered: 0,
            correct: 0,
        };
        session.current_question=session.cards.first().map(Self::build_question_for);
        session
    }
    fn build_question_for(card: &Card) -> Question{
        let mut q=build_question(card, Skill::Reading, QuestionType::FrontText, card.spelling.clone(), None);
        q.render_schema=serde_json::json!({"type":"flashcard","front":"spelling","back":"definitions"});
        q
    }
}
impl StudySession for ClassicFlashcardSession{
    fn current_question(&self) -> Option<&Question>{
        self.current_question.as_ref()
    }
    fn submit(&mut self, answer: &Answer) -> Result<Feedback, CoreError>{
        if self.current_question.is_none(){
            return Err(CoreError::InvalidInput("no active question to submit".to_string()));
        }
        self.answered+=1;
        self.correct+=1;
        let grade=answer.text.parse::<f32>().unwrap_or(DEFAULT_GRADE);
        let explanation=self.cards.get(self.current_index).and_then(extract_first_definition);
        Ok(Feedback{
            correct: true,
            grade,
            explanation,
            xp_earned: XP_PER_FLIP,
        })
    }
    fn progress(&self) -> SessionProgress{
        SessionProgress{
            total: self.cards.len(),
            answered: self.answered,
            correct: self.correct,
        }
    }
    fn next(&mut self) -> Result<Option<&Question>, CoreError>{
        self.current_index+=1;
        self.current_question=self.cards.get(self.current_index).map(Self::build_question_for);
        Ok(self.current_question.as_ref())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::collections::BTreeMap;
    use word_memorizer_core::models::word::{Definition, PartOfSpeech, PosEntry, WordEntry};
    fn sample_card(id: i64, spelling: &str, definition: &str) -> Card{
        Card{
            id,
            deck_id: 1,
            spelling: spelling.to_string(),
            data: WordEntry{
                spelling: spelling.to_string(),
                pronunciation: None,
                pos_entries: vec![PosEntry{
                    pos: PartOfSpeech::Noun,
                    definitions: vec![Definition{
                        text: definition.to_string(),
                        example: None,
                        synonyms: vec![],
                        source: None,
                    }],
                }],
                examples: vec![],
                synonyms: vec![],
                antonyms: vec![],
                frequency: None,
                etymology: None,
                morphology: None,
                tags: vec![],
                extensions: BTreeMap::new(),
            },
            audio_urls: vec![],
            image_urls: vec![],
            uuid: format!("{}-uuid", id),
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
        }
    }
    fn config() -> ModeConfig{
        ModeConfig{ mode_id: "classic_flashcard".to_string(), settings: serde_json::Value::Null }
    }
    #[test]
    fn mode_id_and_display_name(){
        let mode=ClassicFlashcardMode::new();
        assert_eq!(mode.id(), "classic_flashcard");
        assert_eq!(mode.display_name(), "Classic Flashcard");
    }
    #[expect(clippy::default_constructed_unit_structs, reason="exercising the Default impl required by the DI contract")]
    #[test]
    fn default_matches_new(){
        let a=ClassicFlashcardMode::new();
        let b=ClassicFlashcardMode::default();
        assert_eq!(a.id(), b.id());
        assert_eq!(a.display_name(), b.display_name());
    }
    #[test]
    fn session_iterates_three_cards(){
        let cards=vec![
            sample_card(1, "apple", "a fruit"),
            sample_card(2, "banana", "a yellow fruit"),
            sample_card(3, "cherry", "a small red fruit"),
        ];
        let mode=ClassicFlashcardMode::new();
        let mut session=mode.create_session(cards, config()).expect("create_session ok");
        assert_eq!(session.progress().total, 3);
        assert_eq!(session.progress().answered, 0);
        // First card.
        let q1=session.current_question().expect("first question");
        assert_eq!(q1.card_id, 1);
        assert_eq!(q1.prompt, "apple");
        assert_eq!(q1.question_type, QuestionType::FrontText);
        assert_eq!(q1.expected_answer, None);
        let f1=session.submit(&Answer{ text: "4".to_string(), chosen_option: None }).expect("submit ok");
        assert!(f1.correct);
        assert_eq!(f1.xp_earned, 10);
        assert!((f1.grade - 4.0).abs() < 1e-6);
        assert_eq!(f1.explanation, Some("a fruit".to_string()));
        assert_eq!(session.progress().answered, 1);
        assert_eq!(session.progress().correct, 1);
        // Second card.
        let q2=session.next().expect("next ok").expect("second question");
        assert_eq!(q2.card_id, 2);
        assert_eq!(q2.prompt, "banana");
        session.submit(&Answer{ text: "irrelevant".to_string(), chosen_option: None }).expect("submit ok");
        assert_eq!(session.progress().answered, 2);
        // Third card.
        let q3=session.next().expect("next ok").expect("third question");
        assert_eq!(q3.card_id, 3);
        assert_eq!(q3.prompt, "cherry");
        session.submit(&Answer{ text: "5".to_string(), chosen_option: None }).expect("submit ok");
        assert_eq!(session.progress().answered, 3);
        assert_eq!(session.progress().correct, 3);
        // Done.
        let done=session.next().expect("next ok");
        assert!(done.is_none());
        assert_eq!(session.progress().answered, 3);
    }
    #[test]
    fn empty_session_has_no_question(){
        let mode=ClassicFlashcardMode::new();
        let session=mode.create_session(vec![], config()).expect("create_session ok");
        assert!(session.current_question().is_none());
        assert_eq!(session.progress().total, 0);
    }
    #[test]
    fn submit_without_question_returns_error(){
        let mode=ClassicFlashcardMode::new();
        let mut session=mode.create_session(vec![], config()).expect("create_session ok");
        let err=session.submit(&Answer{ text: "3".to_string(), chosen_option: None });
        assert!(err.is_err());
    }
    #[test]
    fn default_grade_when_text_not_numeric(){
        let cards=vec![sample_card(1, "apple", "a fruit")];
        let mode=ClassicFlashcardMode::new();
        let mut session=mode.create_session(cards, config()).expect("create_session ok");
        let f=session.submit(&Answer{ text: "good".to_string(), chosen_option: None }).expect("submit ok");
        assert!((f.grade - 3.0).abs() < 1e-6);
    }
    #[test]
    fn explanation_none_when_card_has_no_definition(){
        let mut card=sample_card(1, "apple", "placeholder");
        card.data.pos_entries.clear();
        let mode=ClassicFlashcardMode::new();
        let mut session=mode.create_session(vec![card], config()).expect("create_session ok");
        let f=session.submit(&Answer{ text: "3".to_string(), chosen_option: None }).expect("submit ok");
        assert_eq!(f.explanation, None);
    }
    #[test]
    fn session_is_object_safe(){
        let mode: Box<dyn StudyMode>=Box::new(ClassicFlashcardMode::new());
        let session: Box<dyn StudySession>=mode.create_session(vec![sample_card(1, "apple", "a fruit")], config()).expect("create_session ok");
        assert!(session.current_question().is_some());
    }
}
