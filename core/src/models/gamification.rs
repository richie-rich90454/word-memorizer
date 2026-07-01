use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct XpRecord{
    pub id: i64,
    pub profile_id: i64,
    pub amount: i32,
    pub reason: String,
    pub created_at: chrono::NaiveDateTime,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Achievement{
    pub id: String,
    pub name: String,
    pub description: String,
    pub unlocked_at: Option<chrono::NaiveDateTime>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StreakData{
    pub profile_id: i64,
    pub current_streak: i32,
    pub longest_streak: i32,
    pub last_review_date: Option<chrono::NaiveDate>,
    pub freezes_available: i32,
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn xp_record_round_trips(){
        let record=XpRecord{
            id: 1,
            profile_id: 1,
            amount: 15,
            reason: "correct_answer".to_string(),
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
        };
        let json=serde_json::to_string(&record).expect("serialize");
        let back: XpRecord=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(record, back);
    }
    #[test]
    fn achievement_round_trips(){
        let achievement=Achievement{
            id: "first_review".to_string(),
            name: "First Review".to_string(),
            description: "Complete your first review".to_string(),
            unlocked_at: Some(chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc()),
        };
        let json=serde_json::to_string(&achievement).expect("serialize");
        let back: Achievement=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(achievement, back);
    }
    #[test]
    fn streak_data_round_trips(){
        let streak=StreakData{
            profile_id: 1,
            current_streak: 5,
            longest_streak: 12,
            last_review_date: Some(chrono::NaiveDate::from_ymd_opt(2023, 11, 14).unwrap()),
            freezes_available: 2,
        };
        let json=serde_json::to_string(&streak).expect("serialize");
        let back: StreakData=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(streak, back);
    }
}
