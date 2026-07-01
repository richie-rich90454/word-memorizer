//! On-disk audio cache for TTS synthesis results (PLAN.md §4.4, §10).
//!
//! [`AudioCache`] is not a [`TtsEngine`](word_memorizer_core::traits::tts::TtsEngine);
//! it is a helper layer used by other engines (e.g. a future
//! `CachedTtsEngine` decorator, AGENTS.md §5.2) to avoid re-synthesising
//! identical text. Audio bytes are stored as flat files named by a hash of
//! `(text, voice_id)`; entries older than `max_age_days` are pruned on
//! demand via [`AudioCache::evict_expired`]. The in-memory [`HashMap`] is
//! the source of truth for what is cached; on-disk files are best-effort.
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use chrono::{NaiveDateTime, Utc};
use word_memorizer_core::error::CoreError;
/// File extension used for cached audio blobs.
const CACHE_EXT: &str="bin";
/// Seconds per day, used for expiry comparison.
const SECS_PER_DAY: i64=86_400;
/// Metadata for one cached audio entry.
#[derive(Debug, Clone)]
pub struct CachedAudio{
    /// Path of the cached audio file on disk.
    pub path: PathBuf,
    /// When the entry was created (UTC).
    pub created_at: NaiveDateTime,
    /// Size of the cached audio blob in bytes.
    pub size_bytes: u64,
}
/// On-disk cache of synthesised audio bytes with an in-memory index.
///
/// Files are named `<hash>.bin` where `hash` is the 16-char hex
/// [`DefaultHasher`] digest of `(text, voice_id)`. Use [`AudioCache::get`]
/// to fetch a fresh entry, [`AudioCache::store`] to persist bytes, and
/// [`AudioCache::evict_expired`] / [`AudioCache::clear`] to reclaim space.
pub struct AudioCache{
    cache_dir: PathBuf,
    max_age_days: u64,
    entries: HashMap<String, CachedAudio>,
}
impl AudioCache{
    /// Create a new cache rooted at `cache_dir` with the given max age in days.
    pub fn new(cache_dir: PathBuf, max_age_days: u64) -> Self{
        AudioCache{
            cache_dir,
            max_age_days,
            entries: HashMap::new(),
        }
    }
    /// Compute a stable 16-char hex cache key from `text` and `voice_id`.
    pub fn cache_key(text: &str, voice_id: &str) -> String{
        let mut hasher=DefaultHasher::new();
        text.hash(&mut hasher);
        voice_id.hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }
    /// Return the path of a fresh cached entry, or `None` if missing or expired.
    pub fn get(&self, text: &str, voice_id: &str) -> Option<PathBuf>{
        let key=Self::cache_key(text, voice_id);
        let entry=self.entries.get(&key)?;
        if self.is_expired(entry){
            return None;
        }
        Some(entry.path.clone())
    }
    /// Write `audio_bytes` to the cache and return the path.
    ///
    /// Creates `cache_dir` (and any parents) if it does not yet exist.
    /// Replaces any existing entry for the same `(text, voice_id)` pair.
    pub fn store(&mut self, text: &str, voice_id: &str, audio_bytes: &[u8]) -> Result<PathBuf, CoreError>{
        fs::create_dir_all(&self.cache_dir)?;
        let key=Self::cache_key(text, voice_id);
        let path=self.cache_dir.join(format!("{}.{}", key, CACHE_EXT));
        fs::write(&path, audio_bytes)?;
        let cached=CachedAudio{
            path: path.clone(),
            created_at: Utc::now().naive_utc(),
            size_bytes: audio_bytes.len() as u64,
        };
        self.entries.insert(key, cached);
        Ok(path)
    }
    /// Remove entries older than `max_age_days`; returns the count removed.
    ///
    /// Best-effort: file-system errors during deletion are ignored so that a
    /// single missing file does not abort the sweep.
    pub fn evict_expired(&mut self) -> usize{
        let expired_keys: Vec<String>=self.entries
            .iter()
            .filter(|(_, e)| self.is_expired(e))
            .map(|(k, _)| k.clone())
            .collect();
        let count=expired_keys.len();
        for key in expired_keys{
            if let Some(entry)=self.entries.remove(&key){
                let _=fs::remove_file(&entry.path);
            }
        }
        count
    }
    /// Remove all cached entries; returns the count removed.
    pub fn clear(&mut self) -> Result<usize, CoreError>{
        let count=self.entries.len();
        let entries=std::mem::take(&mut self.entries);
        for (_, entry) in entries{
            let _=fs::remove_file(&entry.path);
        }
        Ok(count)
    }
    /// Number of entries currently in the in-memory index.
    pub fn entry_count(&self) -> usize{
        self.entries.len()
    }
    /// Return `true` if `entry` is older than `max_age_days`.
    fn is_expired(&self, entry: &CachedAudio) -> bool{
        let now=Utc::now().naive_utc();
        let age_seconds=now.signed_duration_since(entry.created_at).num_seconds();
        let max_age_seconds=(self.max_age_days as i64).saturating_mul(SECS_PER_DAY);
        age_seconds>max_age_seconds
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use chrono::Duration;
    #[test]
    fn cache_key_is_deterministic(){
        let key1=AudioCache::cache_key("hello", "v1");
        let key2=AudioCache::cache_key("hello", "v1");
        assert_eq!(key1, key2);
        assert!(!key1.is_empty());
    }
    #[test]
    fn cache_key_differs_for_different_inputs(){
        let key1=AudioCache::cache_key("hello", "v1");
        let key2=AudioCache::cache_key("hello", "v2");
        let key3=AudioCache::cache_key("world", "v1");
        assert_ne!(key1, key2);
        assert_ne!(key1, key3);
        assert_ne!(key2, key3);
    }
    #[test]
    fn store_and_get_round_trip(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mut cache=AudioCache::new(dir.path().to_path_buf(), 30);
        let bytes: Vec<u8>=vec![1, 2, 3, 4];
        let path=cache.store("hello", "v1", &bytes).expect("store");
        assert!(path.exists());
        let fetched=cache.get("hello", "v1").expect("get after store");
        let read_back=fs::read(&fetched).expect("read");
        assert_eq!(read_back, bytes);
        assert_eq!(cache.entry_count(), 1);
    }
    #[test]
    fn get_returns_none_when_missing(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().to_path_buf(), 30);
        assert!(cache.get("hello", "v1").is_none());
        assert_eq!(cache.entry_count(), 0);
    }
    #[test]
    fn store_overwrites_existing_entry(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mut cache=AudioCache::new(dir.path().to_path_buf(), 30);
        cache.store("hello", "v1", &[1, 2]).expect("store1");
        assert_eq!(cache.entry_count(), 1);
        cache.store("hello", "v1", &[3, 4, 5]).expect("store2");
        assert_eq!(cache.entry_count(), 1);
        let path=cache.get("hello", "v1").expect("get");
        let read_back=fs::read(&path).expect("read");
        assert_eq!(read_back, vec![3, 4, 5]);
    }
    #[test]
    fn expired_entry_is_evicted(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mut cache=AudioCache::new(dir.path().to_path_buf(), 1);
        cache.store("hello", "v1", &[1, 2, 3]).expect("store");
        assert_eq!(cache.entry_count(), 1);
        let two_days_ago=Utc::now().naive_utc()-Duration::days(2);
        let key=AudioCache::cache_key("hello", "v1");
        if let Some(entry)=cache.entries.get_mut(&key){
            entry.created_at=two_days_ago;
        }
        assert!(cache.get("hello", "v1").is_none());
        let removed=cache.evict_expired();
        assert_eq!(removed, 1);
        assert_eq!(cache.entry_count(), 0);
        assert!(cache.get("hello", "v1").is_none());
    }
    #[test]
    fn evict_expired_keeps_fresh_entries(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mut cache=AudioCache::new(dir.path().to_path_buf(), 30);
        cache.store("hello", "v1", &[1, 2, 3]).expect("store");
        let removed=cache.evict_expired();
        assert_eq!(removed, 0);
        assert_eq!(cache.entry_count(), 1);
        assert!(cache.get("hello", "v1").is_some());
    }
    #[test]
    fn clear_removes_all_entries(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mut cache=AudioCache::new(dir.path().to_path_buf(), 30);
        cache.store("hello", "v1", &[1]).expect("store1");
        cache.store("world", "v2", &[2]).expect("store2");
        assert_eq!(cache.entry_count(), 2);
        let removed=cache.clear().expect("clear");
        assert_eq!(removed, 2);
        assert_eq!(cache.entry_count(), 0);
        assert!(cache.get("hello", "v1").is_none());
        assert!(cache.get("world", "v2").is_none());
    }
    #[test]
    fn entry_count_tracks_stored_entries(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mut cache=AudioCache::new(dir.path().to_path_buf(), 30);
        assert_eq!(cache.entry_count(), 0);
        cache.store("a", "v1", &[1]).expect("store");
        assert_eq!(cache.entry_count(), 1);
        cache.store("b", "v1", &[2]).expect("store");
        assert_eq!(cache.entry_count(), 2);
        cache.store("c", "v1", &[3]).expect("store");
        assert_eq!(cache.entry_count(), 3);
    }
    #[test]
    fn store_creates_cache_dir_if_missing(){
        let dir=tempfile::tempdir().expect("tempdir");
        let nested=dir.path().join("a").join("b");
        let mut cache=AudioCache::new(nested.clone(), 30);
        cache.store("hello", "v1", &[1, 2]).expect("store");
        assert!(nested.exists());
        assert_eq!(cache.entry_count(), 1);
        assert!(cache.get("hello", "v1").is_some());
    }
    #[test]
    fn cached_audio_struct_holds_metadata(){
        let path=PathBuf::from("/tmp/cache/abc.bin");
        let now=Utc::now().naive_utc();
        let audio=CachedAudio{
            path: path.clone(),
            created_at: now,
            size_bytes: 42,
        };
        assert_eq!(audio.path, path);
        assert_eq!(audio.created_at, now);
        assert_eq!(audio.size_bytes, 42);
    }
    #[test]
    fn evict_expired_with_zero_max_age_evicts_everything(){
        let dir=tempfile::tempdir().expect("tempdir");
        let mut cache=AudioCache::new(dir.path().to_path_buf(), 0);
        cache.store("hello", "v1", &[1]).expect("store");
        // Force the entry to be at least 1 second old so num_seconds>0.
        let one_sec_ago=Utc::now().naive_utc()-Duration::seconds(2);
        let key=AudioCache::cache_key("hello", "v1");
        if let Some(entry)=cache.entries.get_mut(&key){
            entry.created_at=one_sec_ago;
        }
        let removed=cache.evict_expired();
        assert_eq!(removed, 1);
        assert_eq!(cache.entry_count(), 0);
    }
}
