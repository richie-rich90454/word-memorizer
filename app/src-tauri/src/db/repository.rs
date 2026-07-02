//! SQLite repository for `word-memorizer` (PLAN.md §5, §8; AGENTS.md §5).
//!
//! [`DatabaseRepository`] is the concrete persistence implementation behind
//! the Tauri command layer. It owns a [`sqlx::SqlitePool`] created from the
//! app data directory and exposes async CRUD methods for every domain entity.
//!
//! ## ID strategy
//!
//! The DB schema uses `TEXT PRIMARY KEY` for `id` columns (PLAN.md §20:
//! SaaS reservation) while the core models use `id: i64`. The repository
//! generates string domain IDs of the form `"{entity}-{uuid}"` (e.g.
//! `"profile-550e8400..."`) for DB operations. When constructing models,
//! the numeric `id` is set to `0` (placeholder) and the model's `uuid`
//! field carries the TEXT domain identifier so commands can round-trip
//! entities without exposing the numeric/double ID mismatch.
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::Row;
use uuid::Uuid;
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::card::{Card, CardWithMeta};
use word_memorizer_core::models::deck::Deck;
use word_memorizer_core::models::gamification::Achievement;
use word_memorizer_core::models::progress::{Skill, SkillProgress};
use word_memorizer_core::models::profile::Profile;
use word_memorizer_core::models::word::WordEntry;
/// Gamification aggregate stats DTO for one profile.
///
/// Mirrors the `gamification_stats` table; there is no equivalent model in
/// the core crate so the repository exposes its own serializable struct.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GamificationStats{
    /// Domain ID of the profile these stats belong to.
    pub profile_id: String,
    /// Cumulative XP earned by the profile.
    pub total_xp: i64,
    /// Current consecutive-day review streak.
    pub current_streak: i64,
    /// Longest streak ever achieved by the profile.
    pub longest_streak: i64,
    /// ISO date string of the most recent review day, if any.
    pub last_review_date: Option<String>,
}
/// SQLite-backed repository for all domain entities.
///
/// Construct via [`DatabaseRepository::new`] which creates the connection
/// pool and runs embedded migrations. Every method maps `sqlx::Error` to
/// [`CoreError::Database`] so callers stay within the core error type.
pub struct DatabaseRepository{
    pool: sqlx::SqlitePool,
}
impl DatabaseRepository{
    /// Create a pool against `database_url`, run migrations, and return a
    /// ready repository. `database_url` should be a SQLite connection string
    /// like `sqlite://app_data.db?mode=rwc`.
    pub async fn new(database_url: &str) -> Result<Self, CoreError>{
        let pool=sqlx::SqlitePool::connect(database_url).await
            .map_err(|e| CoreError::Database(e.to_string()))?;
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .map_err(|e| CoreError::Database(e.to_string()))?;
        Ok(DatabaseRepository{ pool })
    }
    /// Borrow the underlying pool for direct queries when needed.
    pub fn pool(&self) -> &sqlx::SqlitePool{
        &self.pool
    }
    /// Generate a string domain ID with the given `prefix`.
    fn new_id(prefix: &str) -> String{
        format!("{}-{}", prefix, Uuid::new_v4())
    }
    /// Map a [`sqlx::Error`] to [`CoreError::Database`].
    fn db_err(e: sqlx::Error) -> CoreError{
        CoreError::Database(e.to_string())
    }
    /// Map a [`serde_json::Error`] to [`CoreError::Serialization`].
    fn ser_err(e: serde_json::Error) -> CoreError{
        CoreError::Serialization(e.to_string())
    }
    // ---------------------------------------------------------------- Profile
    /// Create a new profile and return the persisted row.
    pub async fn create_profile(&self, display_name: &str, native_lang: &str, target_lang: &str) -> Result<Profile, CoreError>{
        let id=Self::new_id("profile");
        sqlx::query(
            "INSERT INTO profile (id, display_name, native_language, target_language) VALUES (?, ?, ?, ?)"
        )
        .bind(&id)
        .bind(display_name)
        .bind(native_lang)
        .bind(target_lang)
        .execute(&self.pool)
        .await
        .map_err(Self::db_err)?;
        self.get_profile(&id).await?
            .ok_or_else(|| CoreError::NotFound(format!("profile {}", id)))
    }
    /// List every profile in creation order.
    pub async fn list_profiles(&self) -> Result<Vec<Profile>, CoreError>{
        let rows=sqlx::query("SELECT id, display_name, target_language, daily_goal, created_at, updated_at FROM profile ORDER BY created_at")
            .fetch_all(&self.pool)
            .await
            .map_err(Self::db_err)?;
        let mut out=Vec::with_capacity(rows.len());
        for row in rows{
            out.push(Self::row_to_profile(&row));
        }
        Ok(out)
    }
    /// Fetch a single profile by its domain ID.
    pub async fn get_profile(&self, id: &str) -> Result<Option<Profile>, CoreError>{
        let row=sqlx::query("SELECT id, display_name, target_language, daily_goal, created_at, updated_at FROM profile WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::db_err)?;
        Ok(row.as_ref().map(Self::row_to_profile))
    }
    /// Update a profile's display name.
    pub async fn update_profile(&self, id: &str, display_name: &str) -> Result<(), CoreError>{
        sqlx::query("UPDATE profile SET display_name = ?, updated_at = datetime('now') WHERE id = ?")
            .bind(display_name)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::db_err)?;
        Ok(())
    }
    /// Delete a profile by ID (cascades to decks, cards, etc.).
    pub async fn delete_profile(&self, id: &str) -> Result<(), CoreError>{
        sqlx::query("DELETE FROM profile WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::db_err)?;
        Ok(())
    }
    fn row_to_profile(row: &sqlx::sqlite::SqliteRow) -> Profile{
        Profile{
            id: 0,
            name: row.get("display_name"),
            uuid: row.get("id"),
            locale: row.get("target_language"),
            daily_goal_xp: row.get::<i64, _>("daily_goal") as i32,
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }
    // ------------------------------------------------------------------ Deck
    /// Create a new deck under `profile_id`.
    pub async fn create_deck(&self, profile_id: &str, name: &str, source_lang: &str, target_lang: &str) -> Result<Deck, CoreError>{
        let id=Self::new_id("deck");
        sqlx::query(
            "INSERT INTO deck (id, profile_id, name, source_language, target_language) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(&id)
        .bind(profile_id)
        .bind(name)
        .bind(source_lang)
        .bind(target_lang)
        .execute(&self.pool)
        .await
        .map_err(Self::db_err)?;
        self.get_deck(&id).await?
            .ok_or_else(|| CoreError::NotFound(format!("deck {}", id)))
    }
    /// List decks owned by `profile_id`.
    pub async fn list_decks(&self, profile_id: &str) -> Result<Vec<Deck>, CoreError>{
        let rows=sqlx::query("SELECT id, profile_id, name, description, is_public, created_at, updated_at FROM deck WHERE profile_id = ? ORDER BY created_at")
            .bind(profile_id)
            .fetch_all(&self.pool)
            .await
            .map_err(Self::db_err)?;
        let mut out=Vec::with_capacity(rows.len());
        for row in rows{
            out.push(Self::row_to_deck(&row));
        }
        Ok(out)
    }
    /// Fetch a single deck by ID.
    pub async fn get_deck(&self, id: &str) -> Result<Option<Deck>, CoreError>{
        let row=sqlx::query("SELECT id, profile_id, name, description, is_public, created_at, updated_at FROM deck WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::db_err)?;
        Ok(row.as_ref().map(Self::row_to_deck))
    }
    /// Update a deck's name.
    pub async fn update_deck(&self, id: &str, name: &str) -> Result<(), CoreError>{
        sqlx::query("UPDATE deck SET name = ?, updated_at = datetime('now') WHERE id = ?")
            .bind(name)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::db_err)?;
        Ok(())
    }
    /// Delete a deck by ID (cascades to cards).
    pub async fn delete_deck(&self, id: &str) -> Result<(), CoreError>{
        sqlx::query("DELETE FROM deck WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::db_err)?;
        Ok(())
    }
    fn row_to_deck(row: &sqlx::sqlite::SqliteRow) -> Deck{
        let desc: Option<String>=row.get("description");
        Deck{
            id: 0,
            profile_id: 0,
            name: row.get("name"),
            description: desc,
            uuid: row.get("id"),
            is_public: row.get::<i64, _>("is_public")!=0,
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        }
    }
    // ------------------------------------------------------------------ Card
    /// Create a new card under `deck_id`. `data` is a JSON-serialized
    /// [`WordEntry`]; `audio_urls` and `image_urls` are JSON arrays.
    pub async fn create_card(&self, deck_id: &str, spelling: &str, data: &str, audio_urls: &str, image_urls: &str) -> Result<Card, CoreError>{
        let id=Self::new_id("card");
        sqlx::query(
            "INSERT INTO card (id, deck_id, term, data, audio_urls, image_urls) VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind(&id)
        .bind(deck_id)
        .bind(spelling)
        .bind(data)
        .bind(audio_urls)
        .bind(image_urls)
        .execute(&self.pool)
        .await
        .map_err(Self::db_err)?;
        self.get_card(&id).await?
            .ok_or_else(|| CoreError::NotFound(format!("card {}", id)))
    }
    /// List all cards in `deck_id`.
    pub async fn list_cards(&self, deck_id: &str) -> Result<Vec<Card>, CoreError>{
        let rows=sqlx::query("SELECT id, deck_id, term, data, audio_urls, image_urls, created_at, updated_at FROM card WHERE deck_id = ? ORDER BY created_at")
            .bind(deck_id)
            .fetch_all(&self.pool)
            .await
            .map_err(Self::db_err)?;
        let mut out=Vec::with_capacity(rows.len());
        for row in rows{
            out.push(Self::row_to_card(&row)?);
        }
        Ok(out)
    }
    /// Fetch a single card by ID.
    pub async fn get_card(&self, id: &str) -> Result<Option<Card>, CoreError>{
        let row=sqlx::query("SELECT id, deck_id, term, data, audio_urls, image_urls, created_at, updated_at FROM card WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(Self::db_err)?;
        match row{
            Some(r) => Ok(Some(Self::row_to_card(&r)?)),
            None => Ok(None),
        }
    }
    /// Update a card's spelling and JSON data.
    pub async fn update_card(&self, id: &str, spelling: &str, data: &str) -> Result<(), CoreError>{
        sqlx::query("UPDATE card SET term = ?, data = ?, updated_at = datetime('now') WHERE id = ?")
            .bind(spelling)
            .bind(data)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::db_err)?;
        Ok(())
    }
    /// Delete a card by ID (cascades to skill_progress).
    pub async fn delete_card(&self, id: &str) -> Result<(), CoreError>{
        sqlx::query("DELETE FROM card WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(Self::db_err)?;
        Ok(())
    }
    fn row_to_card(row: &sqlx::sqlite::SqliteRow) -> Result<Card, CoreError>{
        let data_str: String=row.get("data");
        let word: WordEntry=serde_json::from_str(&data_str).map_err(Self::ser_err)?;
        let audio_str: String=row.get("audio_urls");
        let image_str: String=row.get("image_urls");
        let audio: Vec<String>=if audio_str.is_empty(){
            Vec::new()
        }
        else{
            serde_json::from_str(&audio_str).map_err(Self::ser_err)?
        };
        let images: Vec<String>=if image_str.is_empty(){
            Vec::new()
        }
        else{
            serde_json::from_str(&image_str).map_err(Self::ser_err)?
        };
        Ok(Card{
            id: 0,
            deck_id: 0,
            spelling: row.get("term"),
            data: word,
            audio_urls: audio,
            image_urls: images,
            uuid: row.get("id"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }
    // ----------------------------------------------------------- Due cards
    /// Return up to `limit` cards whose next review is due for `profile_id`,
    /// each with its full [`SkillProgress`] history.
    pub async fn get_due_cards(&self, profile_id: &str, limit: i64) -> Result<Vec<CardWithMeta>, CoreError>{
        let due_rows=sqlx::query(
            "SELECT DISTINCT c.id FROM card c \
             JOIN skill_progress sp ON sp.card_id = c.id \
             WHERE sp.profile_id = ? AND sp.next_review <= datetime('now') \
             LIMIT ?"
        )
        .bind(profile_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::db_err)?;
        let mut out=Vec::with_capacity(due_rows.len());
        for row in due_rows{
            let card_id: String=row.get("id");
            if let Some(card)=self.get_card(&card_id).await?{
                let progress=self.get_skill_progress(&card_id, profile_id).await?;
                out.push(CardWithMeta{ card, progress });
            }
        }
        Ok(out)
    }
    // ------------------------------------------------------- Skill progress
    /// Return all [`SkillProgress`] rows for `card_id`/`profile_id`.
    pub async fn get_skill_progress(&self, card_id: &str, profile_id: &str) -> Result<Vec<SkillProgress>, CoreError>{
        let rows=sqlx::query(
            "SELECT ease_factor, interval_days, repetitions, next_review, last_review, skill \
             FROM skill_progress WHERE card_id = ? AND profile_id = ?"
        )
        .bind(card_id)
        .bind(profile_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::db_err)?;
        let mut out=Vec::with_capacity(rows.len());
        for row in rows{
            let skill_str: String=row.get("skill");
            let skill=Self::str_to_skill(&skill_str)?;
            out.push(SkillProgress{
                id: 0,
                card_id: 0,
                profile_id: 0,
                skill,
                ease_factor: row.get("ease_factor"),
                interval_days: row.get::<i64, _>("interval_days") as i32,
                repetitions: row.get::<i64, _>("repetitions") as i32,
                next_review: row.get("next_review"),
                last_review: row.get("last_review"),
            });
        }
        Ok(out)
    }
    /// Insert or update a [`SkillProgress`] row identified by
    /// `card_id`/`profile_id`/`skill`. Uses SQLite UPSERT semantics.
    pub async fn upsert_skill_progress(&self, card_id: &str, profile_id: &str, progress: &SkillProgress) -> Result<(), CoreError>{
        let id=Self::new_id("skill_progress");
        let skill_str=Self::skill_to_str(&progress.skill);
        sqlx::query(
            "INSERT INTO skill_progress (id, card_id, profile_id, skill, ease_factor, interval_days, repetitions, next_review, last_review) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(card_id, profile_id, skill) DO UPDATE SET \
                 ease_factor = excluded.ease_factor, \
                 interval_days = excluded.interval_days, \
                 repetitions = excluded.repetitions, \
                 next_review = excluded.next_review, \
                 last_review = excluded.last_review, \
                 updated_at = datetime('now')"
        )
        .bind(&id)
        .bind(card_id)
        .bind(profile_id)
        .bind(&skill_str)
        .bind(progress.ease_factor)
        .bind(progress.interval_days as i64)
        .bind(progress.repetitions as i64)
        .bind(progress.next_review)
        .bind(progress.last_review)
        .execute(&self.pool)
        .await
        .map_err(Self::db_err)?;
        Ok(())
    }
    fn skill_to_str(skill: &Skill) -> String{
        match skill{
            Skill::Reading => "Reading".to_string(),
            Skill::Listening => "Listening".to_string(),
            Skill::Writing => "Writing".to_string(),
            Skill::Recognition => "Recognition".to_string(),
        }
    }
    fn str_to_skill(s: &str) -> Result<Skill, CoreError>{
        match s{
            "Reading" => Ok(Skill::Reading),
            "Listening" => Ok(Skill::Listening),
            "Writing" => Ok(Skill::Writing),
            "Recognition" => Ok(Skill::Recognition),
            other => Err(CoreError::Serialization(format!("unknown skill: {}", other))),
        }
    }
    // ----------------------------------------------------- Gamification
    /// Return gamification stats for `profile_id`, if any.
    pub async fn get_gamification_stats(&self, profile_id: &str) -> Result<Option<GamificationStats>, CoreError>{
        let row=sqlx::query(
            "SELECT profile_id, total_xp, current_streak, longest_streak, last_review_date \
             FROM gamification_stats WHERE profile_id = ?"
        )
        .bind(profile_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::db_err)?;
        Ok(row.as_ref().map(Self::row_to_stats))
    }
    /// Insert or update gamification stats for `profile_id`.
    pub async fn upsert_gamification_stats(&self, profile_id: &str, total_xp: i64, current_streak: i64, longest_streak: i64) -> Result<(), CoreError>{
        let id=Self::new_id("gamification_stats");
        sqlx::query(
            "INSERT INTO gamification_stats (id, profile_id, total_xp, current_streak, longest_streak) \
             VALUES (?, ?, ?, ?, ?) \
             ON CONFLICT(profile_id) DO UPDATE SET \
                 total_xp = excluded.total_xp, \
                 current_streak = excluded.current_streak, \
                 longest_streak = excluded.longest_streak, \
                 updated_at = datetime('now')"
        )
        .bind(&id)
        .bind(profile_id)
        .bind(total_xp)
        .bind(current_streak)
        .bind(longest_streak)
        .execute(&self.pool)
        .await
        .map_err(Self::db_err)?;
        Ok(())
    }
    fn row_to_stats(row: &sqlx::sqlite::SqliteRow) -> GamificationStats{
        GamificationStats{
            profile_id: row.get("profile_id"),
            total_xp: row.get("total_xp"),
            current_streak: row.get("current_streak"),
            longest_streak: row.get("longest_streak"),
            last_review_date: row.get("last_review_date"),
        }
    }
    // --------------------------------------------------------- Achievement
    /// Unlock an achievement for `profile_id` if not already unlocked.
    pub async fn unlock_achievement(&self, profile_id: &str, key: &str, name: &str, description: &str) -> Result<(), CoreError>{
        let id=Self::new_id("achievement");
        sqlx::query(
            "INSERT INTO achievement (id, profile_id, achievement_key, name, description) \
             VALUES (?, ?, ?, ?, ?) \
             ON CONFLICT(profile_id, achievement_key) DO NOTHING"
        )
        .bind(&id)
        .bind(profile_id)
        .bind(key)
        .bind(name)
        .bind(description)
        .execute(&self.pool)
        .await
        .map_err(Self::db_err)?;
        Ok(())
    }
    /// List all unlocked achievements for `profile_id`.
    pub async fn list_achievements(&self, profile_id: &str) -> Result<Vec<Achievement>, CoreError>{
        let rows=sqlx::query(
            "SELECT achievement_key, name, description, unlocked_at \
             FROM achievement WHERE profile_id = ? ORDER BY unlocked_at"
        )
        .bind(profile_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::db_err)?;
        let mut out=Vec::with_capacity(rows.len());
        for row in rows{
            out.push(Achievement{
                id: row.get("achievement_key"),
                name: row.get("name"),
                description: row.get("description"),
                unlocked_at: Some(row.get("unlocked_at")),
            });
        }
        Ok(out)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn make_skill(skill: Skill) -> SkillProgress{
        SkillProgress{
            id: 0,
            card_id: 0,
            profile_id: 0,
            skill,
            ease_factor: 2.5,
            interval_days: 6,
            repetitions: 2,
            next_review: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            last_review: Some(chrono::DateTime::from_timestamp(1699900000, 0).unwrap().naive_utc()),
        }
    }
    #[test]
    fn skill_to_str_round_trips(){
        let skills=vec![Skill::Reading, Skill::Listening, Skill::Writing, Skill::Recognition];
        for skill in skills{
            let s=DatabaseRepository::skill_to_str(&skill);
            let back=DatabaseRepository::str_to_skill(&s).expect("round trip");
            assert_eq!(back, skill);
        }
    }
    #[test]
    fn str_to_skill_rejects_unknown(){
        let result=DatabaseRepository::str_to_skill("Bogus");
        assert!(result.is_err());
    }
    #[test]
    fn new_id_has_prefix(){
        let id=DatabaseRepository::new_id("profile");
        assert!(id.starts_with("profile-"));
        assert!(id.len()>"profile-".len());
    }
    #[test]
    fn new_id_is_unique(){
        let a=DatabaseRepository::new_id("deck");
        let b=DatabaseRepository::new_id("deck");
        assert_ne!(a, b);
    }
    #[test]
    fn gamification_stats_round_trips(){
        let stats=GamificationStats{
            profile_id: "profile-1".to_string(),
            total_xp: 250,
            current_streak: 5,
            longest_streak: 12,
            last_review_date: Some("2024-01-15".to_string()),
        };
        let json=serde_json::to_string(&stats).expect("serialize");
        let back: GamificationStats=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(stats, back);
    }
    #[test]
    fn skill_to_str_matches_enum_names(){
        assert_eq!(DatabaseRepository::skill_to_str(&Skill::Reading), "Reading");
        assert_eq!(DatabaseRepository::skill_to_str(&Skill::Listening), "Listening");
        assert_eq!(DatabaseRepository::skill_to_str(&Skill::Writing), "Writing");
        assert_eq!(DatabaseRepository::skill_to_str(&Skill::Recognition), "Recognition");
    }
    #[test]
    fn skill_progress_skill_field_preserves_through_str(){
        let p=make_skill(Skill::Writing);
        let s=DatabaseRepository::skill_to_str(&p.skill);
        let back=DatabaseRepository::str_to_skill(&s).expect("parse");
        assert_eq!(back, p.skill);
    }
}
