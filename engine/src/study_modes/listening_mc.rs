//! Listening multiple‑choice study mode (PLAN.md §4.2, AGENTS.md §5.2).
//!
//! [`ListeningMultipleChoiceMode`] plays the card's audio and asks the learner
//! to pick the correct spelling from four options. [`ListeningMultipleChoiceSession`]
//! builds the option set per card: the correct spelling plus three distractors
//! drawn from other cards in the session, falling back to random strings when
//! the session is too small to supply three distinct distractors.
use rand::seq::SliceRandom;
use rand::Rng;
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::card::Card;
use word_memorizer_core::models::progress::Skill;
use word_memorizer_core::models::session::{Answer, Feedback, ModeConfig, Question, QuestionType, SessionProgress};
use word_memorizer_core::traits::study_mode::{StudyMode, StudySession};
use super::base::build_question;
/// Number of distractor options.
const DISTRACTOR_COUNT: usize=3;
/// XP earned for a correct choice.
const XP_CORRECT: i32=15;
/// Grade awarded for a correct choice (max).
const GRADE_CORRECT: f32=5.0;
/// Grade awarded for a wrong choice.
const GRADE_WRONG: f32=0.0;
/// Length of generated random-string distractors.
const RANDOM_DISTRACTOR_LEN: usize=6;
/// Prompt shown above the audio + options.
const PROMPT_TEXT: &str="Listen and choose the correct word";
/// Listening multiple‑choice study mode.
pub struct ListeningMultipleChoiceMode;
impl ListeningMultipleChoiceMode{
    /// Create a new listening multiple‑choice mode.
    pub fn new() -> Self{
        ListeningMultipleChoiceMode
    }
}
impl Default for ListeningMultipleChoiceMode{
    fn default() -> Self{
        Self::new()
    }
}
impl StudyMode for ListeningMultipleChoiceMode{
    fn id(&self) -> &str{
        "listening_mc"
    }
    fn display_name(&self) -> &str{
        "Listening Multiple Choice"
    }
    fn create_session(&self, cards: Vec<Card>, _config: ModeConfig) -> Result<Box<dyn StudySession>, CoreError>{
        Ok(Box::new(ListeningMultipleChoiceSession::new(cards)))
    }
}
/// Stateful session for [`ListeningMultipleChoiceMode`].
///
/// For each card, four options are generated and shuffled; the index of the
/// correct spelling is tracked in [`current_correct_index`](Self::current_correct_index)
/// (accessible to tests) so `submit` can compare `answer.chosen_option` to it.
pub struct ListeningMultipleChoiceSession{
    cards: Vec<Card>,
    current_index: usize,
    current_question: Option<Question>,
    current_correct_index: usize,
    answered: usize,
    correct: usize,
}
impl ListeningMultipleChoiceSession{
    /// Build a session that iterates through `cards` in order.
    pub fn new(cards: Vec<Card>) -> Self{
        let mut session=ListeningMultipleChoiceSession{
            cards,
            current_index: 0,
            current_question: None,
            current_correct_index: 0,
            answered: 0,
            correct: 0,
        };
        session.set_question_at(0);
        session
    }
    fn set_question_at(&mut self, idx: usize){
        if let Some(card)=self.cards.get(idx){
            let (question, correct_index)=Self::build_question_for(card, &self.cards);
            self.current_index=idx;
            self.current_question=Some(question);
            self.current_correct_index=correct_index;
        }
        else{
            self.current_index=idx;
            self.current_question=None;
            self.current_correct_index=0;
        }
    }
    fn build_question_for(card: &Card, all_cards: &[Card]) -> (Question, usize){
        let (options, correct_index)=Self::build_options(card, all_cards);
        let audio_url=card.audio_urls.first().cloned().unwrap_or_default();
        let mut q=build_question(card, Skill::Listening, QuestionType::MultipleChoice, PROMPT_TEXT.to_string(), Some(card.spelling.clone()));
        q.render_schema=serde_json::json!({"type":"listening_mc","audio_url":audio_url,"options":options});
        (q, correct_index)
    }
    fn build_options(card: &Card, all_cards: &[Card]) -> (Vec<String>, usize){
        let mut rng=rand::thread_rng();
        let mut candidates: Vec<String>=all_cards.iter().filter(|c| c.spelling!=card.spelling).map(|c| c.spelling.clone()).collect();
        candidates.shuffle(&mut rng);
        let mut distractors: Vec<String>=Vec::new();
        for s in candidates{
            if s!=card.spelling && !distractors.contains(&s){
                distractors.push(s);
            }
            if distractors.len()==DISTRACTOR_COUNT{
                break;
            }
        }
        while distractors.len()<DISTRACTOR_COUNT{
            let rs=Self::random_string(&mut rng, RANDOM_DISTRACTOR_LEN);
            if rs!=card.spelling && !distractors.contains(&rs){
                distractors.push(rs);
            }
        }
        let mut options=distractors;
        options.push(card.spelling.clone());
        options.shuffle(&mut rng);
        let correct_index=options.iter().position(|o| o==&card.spelling).unwrap_or(0);
        (options, correct_index)
    }
    fn random_string<R: Rng>(rng: &mut R, len: usize) -> String{
        (0..len).map(|_|{
            let idx=rng.gen_range(0..26u8);
            char::from(b'a'+idx)
        }).collect()
    }
}
impl StudySession for ListeningMultipleChoiceSession{
    fn current_question(&self) -> Option<&Question>{
        self.current_question.as_ref()
    }
    fn submit(&mut self, answer: &Answer) -> Result<Feedback, CoreError>{
        if self.current_question.is_none(){
            return Err(CoreError::InvalidInput("no active question to submit".to_string()));
        }
        self.answered+=1;
        let chosen=answer.chosen_option.unwrap_or(usize::MAX);
        if chosen==self.current_correct_index{
            self.correct+=1;
            Ok(Feedback{
                correct: true,
                grade: GRADE_CORRECT,
                explanation: None,
                xp_earned: XP_CORRECT,
            })
        }
        else{
            let spelling=self.current_question.as_ref().and_then(|q| q.expected_answer.clone()).unwrap_or_default();
            Ok(Feedback{
                correct: false,
                grade: GRADE_WRONG,
                explanation: Some(format!("The correct answer is: {}", spelling)),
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
        self.set_question_at(self.current_index+1);
        Ok(self.current_question.as_ref())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::collections::BTreeMap;
    use word_memorizer_core::models::word::{Definition, PartOfSpeech, PosEntry, WordEntry};
    /// Total options per question (1 correct + DISTRACTOR_COUNT distractors).
    const OPTION_COUNT: usize=DISTRACTOR_COUNT+1;
    fn sample_card(id: i64, spelling: &str, definition: &str, audio: &str) -> Card{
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
            audio_urls,
            image_urls: vec![],
            uuid: format!("{}-uuid", id),
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
        }
    }
    fn config() -> ModeConfig{
        ModeConfig{ mode_id: "listening_mc".to_string(), settings: serde_json::Value::Null }
    }
    #[test]
    fn mode_id_and_display_name(){
        let mode=ListeningMultipleChoiceMode::new();
        assert_eq!(mode.id(), "listening_mc");
        assert_eq!(mode.display_name(), "Listening Multiple Choice");
    }
    #[expect(clippy::default_constructed_unit_structs, reason="exercising the Default impl required by the DI contract")]
    #[test]
    fn default_matches_new(){
        let a=ListeningMultipleChoiceMode::new();
        let b=ListeningMultipleChoiceMode::default();
        assert_eq!(a.id(), b.id());
        assert_eq!(a.display_name(), b.display_name());
    }
    #[test]
    fn correct_option_awards_full_grade_and_xp(){
        let cards=vec![
            sample_card(1, "apple", "a fruit", "https://e.com/apple.mp3"),
            sample_card(2, "banana", "a fruit", "https://e.com/banana.mp3"),
            sample_card(3, "cherry", "a fruit", "https://e.com/cherry.mp3"),
            sample_card(4, "grape", "a fruit", "https://e.com/grape.mp3"),
        ];
        let mut session=ListeningMultipleChoiceSession::new(cards);
        let q=session.current_question().expect("question exists");
        assert_eq!(q.question_type, QuestionType::MultipleChoice);
        assert_eq!(q.prompt, "Listen and choose the correct word");
        assert_eq!(q.expected_answer, Some("apple".to_string()));
        let correct_idx=session.current_correct_index;
        let f=session.submit(&Answer{ text: String::new(), chosen_option: Some(correct_idx) }).expect("submit ok");
        assert!(f.correct);
        assert!((f.grade - 5.0).abs() < 1e-6);
        assert_eq!(f.xp_earned, 15);
        assert_eq!(f.explanation, None);
        assert_eq!(session.progress().correct, 1);
    }
    #[test]
    fn wrong_option_reports_correct_answer(){
        let cards=vec![
            sample_card(1, "apple", "a fruit", "https://e.com/apple.mp3"),
            sample_card(2, "banana", "a fruit", "https://e.com/banana.mp3"),
            sample_card(3, "cherry", "a fruit", "https://e.com/cherry.mp3"),
            sample_card(4, "grape", "a fruit", "https://e.com/grape.mp3"),
        ];
        let mut session=ListeningMultipleChoiceSession::new(cards);
        let correct_idx=session.current_correct_index;
        let wrong_idx=(correct_idx+1)%OPTION_COUNT;
        let f=session.submit(&Answer{ text: String::new(), chosen_option: Some(wrong_idx) }).expect("submit ok");
        assert!(!f.correct);
        assert!((f.grade - 0.0).abs() < 1e-6);
        assert_eq!(f.xp_earned, 0);
        assert_eq!(f.explanation, Some("The correct answer is: apple".to_string()));
        assert_eq!(session.progress().correct, 0);
        assert_eq!(session.progress().answered, 1);
    }
    #[test]
    fn distractor_generation_produces_four_distinct_options(){
        let cards=vec![
            sample_card(1, "apple", "a fruit", "https://e.com/apple.mp3"),
            sample_card(2, "banana", "a fruit", "https://e.com/banana.mp3"),
            sample_card(3, "cherry", "a fruit", "https://e.com/cherry.mp3"),
            sample_card(4, "grape", "a fruit", "https://e.com/grape.mp3"),
        ];
        let session=ListeningMultipleChoiceSession::new(cards);
        let q=session.current_question().expect("question exists");
        let schema=&q.render_schema;
        let options=schema.get("options").expect("options key");
        let arr=options.as_array().expect("options is array");
        assert_eq!(arr.len(), OPTION_COUNT);
        let spellings: Vec<String>=arr.iter().map(|v| v.as_str().unwrap().to_string()).collect();
        let mut unique=spellings.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), OPTION_COUNT, "options must be distinct: {:?}", spellings);
        assert!(spellings.contains(&"apple".to_string()));
        assert_eq!(spellings[session.current_correct_index], "apple");
        assert!(schema.get("audio_url").and_then(|v| v.as_str()).unwrap_or("").contains("apple.mp3"));
    }
    #[test]
    fn small_session_fills_with_random_distractors(){
        // Only one card: cannot draw distractors from other cards, so random strings fill the gaps.
        let cards=vec![sample_card(1, "apple", "a fruit", "https://e.com/apple.mp3")];
        let session=ListeningMultipleChoiceSession::new(cards);
        let q=session.current_question().expect("question exists");
        let options=q.render_schema.get("options").and_then(|v| v.as_array()).expect("options array");
        assert_eq!(options.len(), OPTION_COUNT);
        let spellings: Vec<String>=options.iter().map(|v| v.as_str().unwrap().to_string()).collect();
        assert!(spellings.contains(&"apple".to_string()));
        let mut unique=spellings.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), OPTION_COUNT);
        assert_eq!(spellings[session.current_correct_index], "apple");
    }
    #[test]
    fn session_iterates_then_ends(){
        let cards=vec![
            sample_card(1, "apple", "a fruit", "https://e.com/apple.mp3"),
            sample_card(2, "banana", "a fruit", "https://e.com/banana.mp3"),
            sample_card(3, "cherry", "a fruit", "https://e.com/cherry.mp3"),
            sample_card(4, "grape", "a fruit", "https://e.com/grape.mp3"),
        ];
        let mut session=ListeningMultipleChoiceSession::new(cards);
        assert_eq!(session.progress().total, 4);
        let idx1=session.current_correct_index;
        session.submit(&Answer{ text: String::new(), chosen_option: Some(idx1) }).expect("submit ok");
        let q2=session.next().expect("next ok").expect("second question");
        assert_eq!(q2.expected_answer, Some("banana".to_string()));
        let idx2=session.current_correct_index;
        session.submit(&Answer{ text: String::new(), chosen_option: Some((idx2+1)%OPTION_COUNT) }).expect("submit ok");
        let done=session.next().expect("next ok");
        assert!(done.is_some());
        assert_eq!(session.progress().answered, 2);
        assert_eq!(session.progress().correct, 1);
    }
    #[test]
    fn submit_without_question_returns_error(){
        let mode=ListeningMultipleChoiceMode::new();
        let mut session=mode.create_session(vec![], config()).expect("create_session ok");
        assert!(session.current_question().is_none());
        let err=session.submit(&Answer{ text: String::new(), chosen_option: Some(0) });
        assert!(err.is_err());
    }
    #[test]
    fn session_is_object_safe(){
        let cards=vec![sample_card(1, "apple", "a fruit", "https://e.com/apple.mp3")];
        let mode: Box<dyn StudyMode>=Box::new(ListeningMultipleChoiceMode::new());
        let session: Box<dyn StudySession>=mode.create_session(cards, config()).expect("create_session ok");
        assert!(session.current_question().is_some());
    }
    #[test]
    fn random_string_is_lowercase_ascii_of_given_length(){
        let mut rng=rand::thread_rng();
        let s=ListeningMultipleChoiceSession::random_string(&mut rng, 8);
        assert_eq!(s.len(), 8);
        assert!(s.chars().all(|c| c.is_ascii_lowercase()));
    }
}
