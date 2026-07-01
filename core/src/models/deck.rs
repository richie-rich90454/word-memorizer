use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Deck{
    pub id: i64,
    pub profile_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub uuid: String,
    pub is_public: bool,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn deck_round_trips(){
        let deck=Deck{
            id: 1,
            profile_id: 1,
            name: "TOEFL Core".to_string(),
            description: Some("High-frequency TOEFL words".to_string()),
            uuid: "660e8400-e29b-41d4-a716-446655440000".to_string(),
            is_public: false,
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700100000, 0).unwrap().naive_utc(),
        };
        let json=serde_json::to_string(&deck).expect("serialize");
        let back: Deck=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(deck, back);
    }
}
