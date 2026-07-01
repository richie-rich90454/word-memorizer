//! Typed‑production study mode (PLAN.md §4.2, AGENTS.md §5.2).
//!
//! [`TypedProductionMode`] shows the first definition as the prompt and expects
//! the learner to type the card's spelling. [`TypedProductionSession`] checks
//! the submitted text case‑insensitively against the expected spelling via
//! [`check_text_answer`](super::base::check_text_answer).
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::card::Card;
use word_memorizer_core::models::progress::Skill;
use word_memorizer_core::models::session::{Answer, Feedback, ModeConfig, Question, QuestionType, SessionProgress};
use word_memorizer_core::traits::study_mode::{StudyMode, StudySession};
use super::base::{build_question, check_text_answer, extract_first_definition};
/// XP earned for a correct spelling.
const XP_CORRECT: i32=15;
/// Grade awarded for a correct spelling (max).
const GRADE_CORRECT: f32=5.0;
/// Grade awarded for a wrong spelling.
const GRADE_WRONG: f32=0.0;
/// Typed‑production study mode: prompt = first definition, answer = spelling.
pub struct TypedProductionMode;
impl TypedProductionMode{
    /// Create a new typed‑production mode.
    pub fn new() -> Self{
        TypedProductionMode
    }
}
impl Default for TypedProductionMode{
    fn default() -> Self{
        Self::new()
    }
}
impl StudyMode for TypedProductionMode{
    fn id(&self) -> &str{
        "typed_production"
    }
    fn display_name(&self) -> &str{
        "Typed Production"
    }
    fn create_session(&self, cards: Vec<Card>, _config: ModeConfig) -> Result<Box<dyn StudySession>, CoreError>{
        Ok(Box::new(TypedProductionSession::new(cards)))
    }
}
/// Stateful session for [`TypedProductionMode`].
///
/// Each question's `expected_answer` holds the card spelling; `submit`
/// compares the learner's text to it case‑insensitively. Cards without a
/// definition are skipped (no prompt can be shown).
pub struct TypedProductionSession{
    cards: Vec<Card>,
    current_index: usize,
    current_question: Option<Question>,
    answered: usize,
    correct: usize,
}
impl TypedProductionSession{
    /// Build a session over `cards`, skipping any card lacking a definition.
    pub fn new(cards: Vec<Card>) -> Self{
        let session=TypedProductionSession{
            cards,
            current_index: 0,
            current_question: None,
            answered: 0,
            correct: 0,
        };
        session.advance_to(0)
    }
    fn build_question_for(card: &Card) -> Option<Question>{
        let prompt=extract_first_definition(card)?;
        let mut q=build_question(card, Skill::Writing, QuestionType::TypedProduction, prompt, Some(card.spelling.clone()));
        q.render_schema=serde_json::json!({"type":"typed_production"});
        Some(q)
    }
    fn advance_to(mut self, start: usize) -> Self{
        let mut idx=start;
        while idx<self.cards.len(){
            if let Some(q)=Self::build_question_for(&self.cards[idx]){
                self.current_index=idx;
                self.current_question=Some(q);
                return self;
            }
            idx+=1;
        }
        self.current_index=idx;
        self.current_question=None;
        self
    }
}
impl StudySession for TypedProductionSession{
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
        let start=self.current_index+1;
        let next_card=self.cards.get(start..).and_then(|slice|{
            slice.iter().enumerate().find_map(|(offset, card)| Self::build_question_for(card).map(|q| (start+offset, q)))
        });
        match next_card{
            Some((idx, q))=>{
                self.current_index=idx;
                self.current_question=Some(q);
            }
            None=>{
                self.current_index=self.cards.len();
                self.current_question=None;
            }
        }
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
        ModeConfig{ mode_id: "typed_production".to_string(), settings: serde_json::Value::Null }
    }
    #[test]
    fn mode_id_and_display_name(){
        let mode=TypedProductionMode::new();
        assert_eq!(mode.id(), "typed_production");
        assert_eq!(mode.display_name(), "Typed Production");
    }
    #[expect(clippy::default_constructed_unit_structs, reason="exercising the Default impl required by the DI contract")]
    #[test]
    fn default_matches_new(){
        let a=TypedProductionMode::new();
        let b=TypedProductionMode::default();
        assert_eq!(a.id(), b.id());
        assert_eq!(a.display_name(), b.display_name());
    }
    #[test]
    fn correct_answer_awards_full_grade_and_xp(){
        let cards=vec![sample_card(1, "apple", "a round fruit")];
        let mode=TypedProductionMode::new();
        let mut session=mode.create_session(cards, config()).expect("create_session ok");
        let q=session.current_question().expect("question exists");
        assert_eq!(q.prompt, "a round fruit");
        assert_eq!(q.expected_answer, Some("apple".to_string()));
        assert_eq!(q.question_type, QuestionType::TypedProduction);
        let f=session.submit(&Answer{ text: "apple".to_string(), chosen_option: None }).expect("submit ok");
        assert!(f.correct);
        assert!((f.grade - 5.0).abs() < 1e-6);
        assert_eq!(f.xp_earned, 15);
        assert_eq!(f.explanation, None);
        assert_eq!(session.progress().correct, 1);
        assert_eq!(session.progress().answered, 1);
    }
    #[test]
    fn wrong_answer_reports_correct_spelling(){
        let cards=vec![sample_card(1, "apple", "a round fruit")];
        let mode=TypedProductionMode::new();
        let mut session=mode.create_session(cards, config()).expect("create_session ok");
        let f=session.submit(&Answer{ text: "aple".to_string(), chosen_option: None }).expect("submit ok");
        assert!(!f.correct);
        assert!((f.grade - 0.0).abs() < 1e-6);
        assert_eq!(f.xp_earned, 0);
        assert_eq!(f.explanation, Some("The correct answer is: apple".to_string()));
        assert_eq!(session.progress().correct, 0);
        assert_eq!(session.progress().answered, 1);
    }
    #[test]
    fn case_insensitive_match_is_correct(){
        let cards=vec![sample_card(1, "Apple", "a round fruit")];
        let mode=TypedProductionMode::new();
        let mut session=mode.create_session(cards, config()).expect("create_session ok");
        let f=session.submit(&Answer{ text: "  APPLE ".to_string(), chosen_option: None }).expect("submit ok");
        assert!(f.correct);
        assert!((f.grade - 5.0).abs() < 1e-6);
    }
    #[test]
    fn session_iterates_then_ends(){
        let cards=vec![
            sample_card(1, "apple", "a round fruit"),
            sample_card(2, "banana", "a yellow fruit"),
        ];
        let mode=TypedProductionMode::new();
        let mut session=mode.create_session(cards, config()).expect("create_session ok");
        assert_eq!(session.progress().total, 2);
        assert_eq!(session.current_question().expect("q").prompt, "a round fruit");
        session.submit(&Answer{ text: "apple".to_string(), chosen_option: None }).expect("submit ok");
        let q2=session.next().expect("next ok").expect("second question");
        assert_eq!(q2.prompt, "a yellow fruit");
        session.submit(&Answer{ text: "banana".to_string(), chosen_option: None }).expect("submit ok");
        let done=session.next().expect("next ok");
        assert!(done.is_none());
        assert_eq!(session.progress().answered, 2);
        assert_eq!(session.progress().correct, 2);
    }
    #[test]
    fn cards_without_definition_are_skipped(){
        let mut no_def=sample_card(1, "zzz", "placeholder");
        no_def.data.pos_entries.clear();
        let cards=vec![no_def, sample_card(2, "apple", "a round fruit")];
        let mode=TypedProductionMode::new();
        let session=mode.create_session(cards, config()).expect("create_session ok");
        // Skips card 1 (no definition), lands on card 2.
        let q=session.current_question().expect("question exists");
        assert_eq!(q.card_id, 2);
        assert_eq!(q.prompt, "a round fruit");
    }
    #[test]
    fn submit_without_question_returns_error(){
        let mode=TypedProductionMode::new();
        let mut session=mode.create_session(vec![], config()).expect("create_session ok");
        assert!(session.current_question().is_none());
        let err=session.submit(&Answer{ text: "x".to_string(), chosen_option: None });
        assert!(err.is_err());
    }
    #[test]
    fn session_is_object_safe(){
        let mode: Box<dyn StudyMode>=Box::new(TypedProductionMode::new());
        let session: Box<dyn StudySession>=mode.create_session(vec![sample_card(1, "apple", "a round fruit")], config()).expect("create_session ok");
        assert!(session.current_question().is_some());
    }
}
