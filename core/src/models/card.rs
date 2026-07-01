use serde::{Deserialize, Serialize};
use crate::models::{SkillProgress, WordEntry};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Card{
    pub id: i64,
    pub deck_id: i64,
    pub spelling: String,
    pub data: WordEntry,
    pub audio_urls: Vec<String>,
    pub image_urls: Vec<String>,
    pub uuid: String,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CardWithMeta{
    pub card: Card,
    pub progress: Vec<SkillProgress>,
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::collections::BTreeMap;
    use crate::models::{Definition, PartOfSpeech, PosEntry, Skill};
    fn sample_word_entry() -> WordEntry{
        WordEntry{
            spelling: "apple".to_string(),
            pronunciation: None,
            pos_entries: vec![PosEntry{
                pos: PartOfSpeech::Noun,
                definitions: vec![Definition{
                    text: "a round fruit".to_string(),
                    example: None,
                    synonyms: vec![],
                    source: Some("WordNet".to_string()),
                }],
            }],
            examples: vec![],
            synonyms: vec![],
            antonyms: vec![],
            frequency: Some(3.8),
            etymology: None,
            morphology: None,
            tags: vec!["fruit".to_string()],
            extensions: BTreeMap::new(),
        }
    }
    #[test]
    fn card_round_trips(){
        let card=Card{
            id: 10,
            deck_id: 1,
            spelling: "apple".to_string(),
            data: sample_word_entry(),
            audio_urls: vec!["https://example.com/apple.mp3".to_string()],
            image_urls: vec![],
            uuid: "770e8400-e29b-41d4-a716-446655440000".to_string(),
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700100000, 0).unwrap().naive_utc(),
        };
        let json=serde_json::to_string(&card).expect("serialize");
        let back: Card=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(card, back);
    }
    #[test]
    fn card_with_meta_round_trips(){
        let card=Card{
            id: 11,
            deck_id: 1,
            spelling: "apple".to_string(),
            data: sample_word_entry(),
            audio_urls: vec![],
            image_urls: vec![],
            uuid: "880e8400-e29b-41d4-a716-446655440000".to_string(),
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700100000, 0).unwrap().naive_utc(),
        };
        let progress=SkillProgress{
            id: 1,
            card_id: 11,
            profile_id: 1,
            skill: Skill::Recognition,
            ease_factor: 2.3,
            interval_days: 1,
            repetitions: 0,
            next_review: chrono::DateTime::from_timestamp(1700200000, 0).unwrap().naive_utc(),
            last_review: None,
        };
        let meta=CardWithMeta{
            card,
            progress: vec![progress],
        };
        let json=serde_json::to_string(&meta).expect("serialize");
        let back: CardWithMeta=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(meta, back);
    }
}
