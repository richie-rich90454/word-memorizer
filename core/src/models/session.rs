use serde::{Deserialize, Serialize};
use crate::models::Skill;
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum QuestionType{
    FrontText,
    Audio,
    Cloze,
    MultipleChoice,
    TypedProduction,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Question{
    pub card_id: i64,
    pub skill: Skill,
    pub question_type: QuestionType,
    pub prompt: String,
    pub render_schema: serde_json::Value,
    pub expected_answer: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Answer{
    pub text: String,
    pub chosen_option: Option<usize>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Feedback{
    pub correct: bool,
    pub grade: f32,
    pub explanation: Option<String>,
    pub xp_earned: i32,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModeConfig{
    pub mode_id: String,
    pub settings: serde_json::Value,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionProgress{
    pub total: usize,
    pub answered: usize,
    pub correct: usize,
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn question_round_trips(){
        let question=Question{
            card_id: 42,
            skill: Skill::Writing,
            question_type: QuestionType::TypedProduction,
            prompt: "Translate: apple".to_string(),
            render_schema: serde_json::Value::String("typed-input".to_string()),
            expected_answer: Some("苹果".to_string()),
        };
        let json=serde_json::to_string(&question).expect("serialize");
        let back: Question=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(question, back);
    }
    #[test]
    fn answer_round_trips(){
        let answer=Answer{
            text: "apple".to_string(),
            chosen_option: Some(2),
        };
        let json=serde_json::to_string(&answer).expect("serialize");
        let back: Answer=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(answer, back);
    }
    #[test]
    fn feedback_round_trips(){
        let feedback=Feedback{
            correct: true,
            grade: 5.0,
            explanation: Some("Perfect!".to_string()),
            xp_earned: 15,
        };
        let json=serde_json::to_string(&feedback).expect("serialize");
        let back: Feedback=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(feedback, back);
    }
    #[test]
    fn mode_config_round_trips(){
        let config=ModeConfig{
            mode_id: "classic_flashcard".to_string(),
            settings: serde_json::Value::String("default".to_string()),
        };
        let json=serde_json::to_string(&config).expect("serialize");
        let back: ModeConfig=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(config, back);
    }
    #[test]
    fn session_progress_round_trips(){
        let progress=SessionProgress{
            total: 20,
            answered: 7,
            correct: 5,
        };
        let json=serde_json::to_string(&progress).expect("serialize");
        let back: SessionProgress=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(progress, back);
    }
}
