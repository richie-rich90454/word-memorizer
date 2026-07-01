use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Profile{
    pub id: i64,
    pub name: String,
    pub uuid: String,
    pub locale: String,
    pub daily_goal_xp: i32,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn profile_round_trips(){
        let profile=Profile{
            id: 1,
            name: "Jane".to_string(),
            uuid: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            locale: "en".to_string(),
            daily_goal_xp: 50,
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700100000, 0).unwrap().naive_utc(),
        };
        let json=serde_json::to_string(&profile).expect("serialize");
        let back: Profile=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(profile, back);
    }
}
