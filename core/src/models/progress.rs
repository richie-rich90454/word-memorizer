use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Skill{
    Reading,
    Listening,
    Writing,
    Recognition,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SkillProgress{
    pub id: i64,
    pub card_id: i64,
    pub profile_id: i64,
    pub skill: Skill,
    pub ease_factor: f64,
    pub interval_days: i32,
    pub repetitions: i32,
    pub next_review: chrono::NaiveDateTime,
    pub last_review: Option<chrono::NaiveDateTime>,
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn skill_progress_round_trips(){
        let progress=SkillProgress{
            id: 1,
            card_id: 42,
            profile_id: 7,
            skill: Skill::Reading,
            ease_factor: 2.5,
            interval_days: 6,
            repetitions: 2,
            next_review: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            last_review: Some(chrono::DateTime::from_timestamp(1699900000, 0).unwrap().naive_utc()),
        };
        let json=serde_json::to_string(&progress).expect("serialize");
        let back: SkillProgress=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(progress, back);
    }
}
