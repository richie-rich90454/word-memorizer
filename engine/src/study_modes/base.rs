//! Shared helpers for study-mode sessions (PLAN.md §4.2, AGENTS.md §5.2).
//!
//! These free functions are used by every concrete [`StudyMode`]
//! implementation in this module to build [`Question`]s, shuffle cards, and
//! extract definition/example text from [`Card`]s without duplicating logic.
use rand::Rng;
use word_memorizer_core::models::card::Card;
use word_memorizer_core::models::progress::Skill;
use word_memorizer_core::models::session::{Question, QuestionType};
/// Build a [`Question`] anchored at `card.id` with the supplied fields.
///
/// `render_schema` is initialised to [`serde_json::Value::Null`]; each mode is
/// expected to overwrite it with its own widget description before exposing
/// the question to the UI.
pub fn build_question(card: &Card, skill: Skill, qtype: QuestionType, prompt: String, expected: Option<String>) -> Question{
    Question{
        card_id: card.id,
        skill,
        question_type: qtype,
        prompt,
        render_schema: serde_json::Value::Null,
        expected_answer: expected,
    }
}
/// Fisher‑Yates shuffle of `cards` using `rand::Rng`.
///
/// Consumes and returns a new [`Vec`] with the cards in random order. An empty
/// or single-element input is returned unchanged (the shuffle loop is a no-op).
pub fn shuffle_cards(cards: Vec<Card>) -> Vec<Card>{
    let mut rng=rand::thread_rng();
    let mut out=cards;
    let len=out.len();
    for i in (1..len).rev(){
        let j=rng.gen_range(0..=i);
        out.swap(i, j);
    }
    out
}
/// Collect every definition text from `card.data.pos_entries`, in order.
pub fn extract_definitions(card: &Card) -> Vec<String>{
    card.data.pos_entries.iter().flat_map(|pe| pe.definitions.iter()).map(|d| d.text.clone()).collect()
}
/// Return the first definition text for `card`, or [`None`] if it has none.
///
/// Skips [`PosEntry`](word_memorizer_core::models::word::PosEntry)s with no
/// definitions and returns the first non-empty definition list's first item.
pub fn extract_first_definition(card: &Card) -> Option<String>{
    card.data.pos_entries.iter().find_map(|pe| pe.definitions.first().map(|d| d.text.clone()))
}
/// Collect every example sentence from `card.data.examples`, in order.
pub fn extract_examples(card: &Card) -> Vec<String>{
    card.data.examples.iter().map(|e| e.sentence.clone()).collect()
}
/// Case‑insensitive, trimmed comparison of two free-text answers.
///
/// Leading/trailing whitespace on either side is ignored, as is ASCII case.
pub fn check_text_answer(submitted: &str, expected: &str) -> bool{
    submitted.trim().to_lowercase()==expected.trim().to_lowercase()
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::collections::BTreeMap;
    use word_memorizer_core::models::word::{Definition, ExampleSentence, PartOfSpeech, PosEntry, WordEntry};
    fn sample_card(id: i64, spelling: &str, definitions: Vec<&str>, examples: Vec<&str>) -> Card{
        let pos_entries=vec![PosEntry{
            pos: PartOfSpeech::Noun,
            definitions: definitions.into_iter().map(|t| Definition{
                text: t.to_string(),
                example: None,
                synonyms: vec![],
                source: None,
            }).collect(),
        }];
        let ex=examples.into_iter().map(|s| ExampleSentence{
            sentence: s.to_string(),
            translation: None,
        }).collect();
        Card{
            id,
            deck_id: 1,
            spelling: spelling.to_string(),
            data: WordEntry{
                spelling: spelling.to_string(),
                pronunciation: None,
                pos_entries,
                examples: ex,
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
    #[test]
    fn build_question_sets_fields_and_null_schema(){
        let card=sample_card(7, "apple", vec!["a fruit"], vec![]);
        let q=build_question(&card, Skill::Reading, QuestionType::FrontText, "prompt".to_string(), Some("apple".to_string()));
        assert_eq!(q.card_id, 7);
        assert_eq!(q.skill, Skill::Reading);
        assert_eq!(q.question_type, QuestionType::FrontText);
        assert_eq!(q.prompt, "prompt");
        assert_eq!(q.expected_answer, Some("apple".to_string()));
        assert_eq!(q.render_schema, serde_json::Value::Null);
    }
    #[test]
    fn shuffle_preserves_elements(){
        let cards=vec![sample_card(1, "a", vec![], vec![]), sample_card(2, "b", vec![], vec![]), sample_card(3, "c", vec![], vec![])];
        let shuffled=shuffle_cards(cards);
        assert_eq!(shuffled.len(), 3);
        let mut ids: Vec<i64>=shuffled.iter().map(|c| c.id).collect();
        ids.sort();
        assert_eq!(ids, vec![1, 2, 3]);
    }
    #[test]
    fn shuffle_empty_and_single_are_safe(){
        let empty=shuffle_cards(vec![]);
        assert!(empty.is_empty());
        let one=shuffle_cards(vec![sample_card(1, "a", vec![], vec![])]);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].id, 1);
    }
    #[test]
    fn extract_definitions_collects_all(){
        let card=sample_card(1, "apple", vec!["a fruit", "a tree"], vec![]);
        let defs=extract_definitions(&card);
        assert_eq!(defs, vec!["a fruit".to_string(), "a tree".to_string()]);
    }
    #[test]
    fn extract_definitions_empty_when_none(){
        let card=sample_card(1, "apple", vec![], vec![]);
        assert!(extract_definitions(&card).is_empty());
    }
    #[test]
    fn extract_first_definition_returns_some(){
        let card=sample_card(1, "apple", vec!["a fruit"], vec![]);
        assert_eq!(extract_first_definition(&card), Some("a fruit".to_string()));
    }
    #[test]
    fn extract_first_definition_returns_none_when_empty(){
        let card=sample_card(1, "apple", vec![], vec![]);
        assert_eq!(extract_first_definition(&card), None);
    }
    #[test]
    fn extract_examples_collects_sentences(){
        let card=sample_card(1, "apple", vec![], vec!["I like apples.", "Apples are red."]);
        let ex=extract_examples(&card);
        assert_eq!(ex, vec!["I like apples.".to_string(), "Apples are red.".to_string()]);
    }
    #[test]
    fn extract_examples_empty_when_none(){
        let card=sample_card(1, "apple", vec![], vec![]);
        assert!(extract_examples(&card).is_empty());
    }
    #[test]
    fn check_text_answer_case_insensitive_and_trimmed(){
        assert!(check_text_answer("  Apple ", "apple"));
        assert!(check_text_answer("APPLE", "apple"));
        assert!(check_text_answer("apple", "  APPLE  "));
        assert!(!check_text_answer("pear", "apple"));
        assert!(check_text_answer("", ""));
        assert!(check_text_answer("  ", ""));
    }
}
