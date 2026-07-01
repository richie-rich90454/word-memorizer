//! Listening typed study mode (PLAN.md §4.2, AGENTS.md §5.2).
//!
//! [`ListeningTypedMode`] plays the card's audio and asks the learner to type
//! the spelling. [`ListeningTypedSession`] compares the submitted text to the
//! card spelling case‑insensitively via
//! [`check_text_answer`](super::base::check_text_answer), identical to the
//! typed‑production grading logic but exercising the [`Listening`](word_memorizer_core::models::progress::Skill::Listening) skill.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::card::Card;
use word_memorizer_core::models::progress::Skill;
use word_memorizer_core::models::session::{Answer, Feedback, ModeConfig, Question, QuestionType, SessionProgress};
use word_memorizer_core::traits::study_mode::{StudyMode, StudySession};
use super::base::{build_question, check_text_answer};
/// XP earned for a correct spelling.
const XP_CORRECT: i32=15;
/// Grade awarded for a correct spelling (max).
const GRADE_CORRECT: f32=5.0;
/// Grade awarded for a wrong spelling.
const GRADE_WRONG: f32=0.0;
/// Prompt shown above the audio widget.
const PROMPT_TEXT: &str="Listen and type the word";
/// Listening typed study mode: prompt = audio, answer = spelling.
pub struct ListeningTypedMode;
impl ListeningTypedMode{
    /// Create a new listening typed mode.
    pub fn new() -> Self{
        ListeningTypedMode
    }
}
impl Default for ListeningTypedMode{
    fn default() -> Self{
        Self::new()
    }
}
impl StudyMode for ListeningTypedMode{
    fn id(&self) -> &str{
        "listening_typed"
    }
    fn display_name(&self) -> &str{
        "Listening Typed"
    }
    fn create_session(&self, cards: Vec<Card>, _config: ModeConfig) -> Result<Box<dyn StudySession>, CoreError>{
        Ok(Box::new(ListeningTypedSession::new(cards)))
    }
}
/// Stateful session for [`ListeningTypedMode`].
///
/// Each question's `expected_answer` holds the card spelling; `submit`
/// compares the learner's text to it case‑insensitively. Every card yields a
/// question (cards without audio use an empty `audio_url` in the schema).
pub struct ListeningTypedSession{
    cards: Vec<Card>,
    current_index: usize,
    current_question: Option<Question>,
    answered: usize,
    correct: usize,
}
impl ListeningTypedSession{
    /// Build a session that iterates through `cards` in order.
    pub fn new(cards: Vec<Card>) -> Self{
        let mut session=ListeningTypedSession{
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
        let audio_url=card.audio_urls.first().cloned().unwrap_or_default();
        let mut q=build_question(card, Skill::Listening, QuestionType::TypedProduction, PROMPT_TEXT.to_string(), Some(card.spelling.clone()));
        q.render_schema=serde_json::json!({"type":"listening_typed","audio_url":audio_url});
        q
    }
}
impl StudySession for ListeningTypedSession{
    fn current_question(&self) -> Option<&Question>{
        self.current_question.as_ref()
    }
    fn submit(&mut self, answer: &Answer) -> Result<Feedback, CoreError>{
        let question=match self.current_question.as_ref(){
            Some(q)=>q,
            None=>return Err(CoreError::InvalidInput("no active question to submit".to_string())),
        };
        self.answered+=1;
        let expected=question.expected_answer.as_deref().unwrap_or("");
        if check_text_answer(&answer.text, expected){
            self.correct+=1;
            Ok(Feedback{
                correct: true,
                grade: GRADE_CORRECT,
                explanation: None,
                xp_earned: XP_CORRECT,
            })
        }
        else{
            let explanation=Some(format!("The correct answer is: {}", expected));
            Ok(Feedback{
                correct: false,
                grade: GRADE_WRONG,
                explanation,
                xp_earned: 0,
            })
        }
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
    fn sample_card(id: i64, spelling: &str, audio: &str) -> Card{
        let audio_urls=if audio.is_empty(){ vec![] }else{ vec![audio.to_string()] };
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
                        text: "a definition".to_string(),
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
            audio_urls,
            image_urls: vec![],
            uuid: format!("{}-uuid", id),
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
        }
    }
    fn config() -> ModeConfig{
        ModeConfig{ mode_id: "listening_typed".to_string(), settings: serde_json::Value::Null }
    }
    #[test]
    fn mode_id_and_display_name(){
        let mode=ListeningTypedMode::new();
        assert_eq!(mode.id(), "listening_typed");
        assert_eq!(mode.display_name(), "Listening Typed");
    }
    #[expect(clippy::default_constructed_unit_structs, reason="exercising the Default impl required by the DI contract")]
    #[test]
    fn default_matches_new(){
        let a=ListeningTypedMode::new();
        let b=ListeningTypedMode::default();
        assert_eq!(a.id(), b.id());
        assert_eq!(a.display_name(), b.display_name());
    }
    #[test]
    fn correct_answer_awards_full_grade_and_xp(){
        let cards=vec![sample_card(1, "apple", "https://e.com/apple.mp3")];
        let mode=ListeningTypedMode::new();
        let mut session=mode.create_session(cards, config()).expect("create_session ok");
        let q=session.current_question().expect("question exists");
        assert_eq!(q.prompt, "Listen and type the word");
        assert_eq!(q.question_type, QuestionType::TypedProduction);
        assert_eq!(q.expected_answer, Some("apple".to_string()));
        assert_eq!(q.skill, Skill::Listening);
        let f=session.submit(&Answer{ text: "apple".to_string(), chosen_option: None }).expect("submit ok");
        assert!(f.correct);
        assert!((f.grade - 5.0).abs() < 1e-6);
        assert_eq!(f.xp_earned, 15);
        assert_eq!(f.explanation, None);
        assert_eq!(session.progress().correct, 1);
    }
    #[test]
    fn wrong_answer_reports_correct_spelling(){
        let cards=vec![sample_card(1, "apple", "https://e.com/apple.mp3")];
        let mode=ListeningTypedMode::new();
        let mut session=mode.create_session(cards, config()).expect("create_session ok");
        let f=session.submit(&Answer{ text: "aple".to_string(), chosen_option: None }).expect("submit ok");
        assert!(!f.correct);
        assert!((f.grade - 0.0).abs() < 1e-6);
        assert_eq!(f.xp_earned, 0);
        assert_eq!(f.explanation, Some("The correct answer is: apple".to_string()));
        assert_eq!(session.progress().correct, 0);
    }
    #[test]
    fn case_insensitive_match_is_correct(){
        let cards=vec![sample_card(1, "Apple", "https://e.com/apple.mp3")];
        let mode=ListeningTypedMode::new();
        let mut session=mode.create_session(cards, config()).expect("create_session ok");
        let f=session.submit(&Answer{ text: "  APPLE ".to_string(), chosen_option: None }).expect("submit ok");
        assert!(f.correct);
        assert!((f.grade - 5.0).abs() < 1e-6);
    }
    #[test]
    fn render_schema_includes_audio_url(){
        let cards=vec![sample_card(1, "apple", "https://e.com/apple.mp3")];
        let mode=ListeningTypedMode::new();
        let session=mode.create_session(cards, config()).expect("create_session ok");
        let q=session.current_question().expect("question exists");
        assert_eq!(q.render_schema.get("type").and_then(|v| v.as_str()), Some("listening_typed"));
        assert_eq!(q.render_schema.get("audio_url").and_then(|v| v.as_str()), Some("https://e.com/apple.mp3"));
    }
    #[test]
    fn missing_audio_uses_empty_url(){
        let cards=vec![sample_card(1, "apple", "")];
        let mode=ListeningTypedMode::new();
        let session=mode.create_session(cards, config()).expect("create_session ok");
        let q=session.current_question().expect("question exists");
        assert_eq!(q.render_schema.get("audio_url").and_then(|v| v.as_str()), Some(""));
    }
    #[test]
    fn session_iterates_then_ends(){
        let cards=vec![
            sample_card(1, "apple", "https://e.com/apple.mp3"),
            sample_card(2, "banana", "https://e.com/banana.mp3"),
        ];
        let mode=ListeningTypedMode::new();
        let mut session=mode.create_session(cards, config()).expect("create_session ok");
        assert_eq!(session.progress().total, 2);
        session.submit(&Answer{ text: "apple".to_string(), chosen_option: None }).expect("submit ok");
        let q2=session.next().expect("next ok").expect("second question");
        assert_eq!(q2.expected_answer, Some("banana".to_string()));
        session.submit(&Answer{ text: "banana".to_string(), chosen_option: None }).expect("submit ok");
        let done=session.next().expect("next ok");
        assert!(done.is_none());
        assert_eq!(session.progress().answered, 2);
        assert_eq!(session.progress().correct, 2);
    }
    #[test]
    fn submit_without_question_returns_error(){
        let mode=ListeningTypedMode::new();
        let mut session=mode.create_session(vec![], config()).expect("create_session ok");
        assert!(session.current_question().is_none());
        let err=session.submit(&Answer{ text: "x".to_string(), chosen_option: None });
        assert!(err.is_err());
    }
    #[test]
    fn session_is_object_safe(){
        let cards=vec![sample_card(1, "apple", "https://e.com/apple.mp3")];
        let mode: Box<dyn StudyMode>=Box::new(ListeningTypedMode::new());
        let session: Box<dyn StudySession>=mode.create_session(cards, config()).expect("create_session ok");
        assert!(session.current_question().is_some());
    }
}
