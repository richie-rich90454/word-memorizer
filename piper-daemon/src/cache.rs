//! On-disk audio cache for the Piper daemon (PLAN.md §10.1).
//!
//! [`AudioCache`] is a stateless filesystem-backed cache of synthesised WAV
//! files. Each entry is named `<hash>.wav` where `hash` is the 16-char hex
//! digest of `(text, voice)` produced by [`AudioCache::cache_key`]. Entries
//! older than `max_age_days` are pruned on demand via
//! [`AudioCache::evict_expired`].
//!
//! Unlike [`word_memorizer_engine::tts::cache::AudioCache`], this cache keeps
//! no in-memory index: every lookup hits the filesystem. That lets the daemon
//! serve multiple clients without synchronising an in-process `HashMap`.
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
/// Extension used for cached audio files.
const CACHE_EXT: &str="wav";
/// Seconds per day, used for expiry comparison.
const SECS_PER_DAY: u64=86_400;
/// Filesystem-backed cache of synthesised audio bytes.
///
/// Construct via [`AudioCache::new`]. Lookups via [`AudioCache::get`] return
/// the path of a fresh cached file (or `None`); writes via
/// [`AudioCache::store`] persist bytes and return the path. Use
/// [`AudioCache::evict_expired`] to prune stale entries.
pub struct AudioCache{
    cache_dir: PathBuf,
    max_age_days: u64,
}
impl AudioCache{
    /// Create a new cache rooted at `cache_dir` with the given max age.
    pub fn new(cache_dir: PathBuf, max_age_days: u64) -> Self{
        AudioCache{ cache_dir, max_age_days }
    }
    /// Directory where cached WAV files are stored.
    #[allow(dead_code)]
    pub fn cache_dir(&self) -> &Path{
        &self.cache_dir
    }
    /// Configured maximum age in days for cached entries.
    #[allow(dead_code)]
    pub fn max_age_days(&self) -> u64{
        self.max_age_days
    }
    /// Compute a stable 16-char hex cache key from `text` and `voice`.
    pub fn cache_key(text: &str, voice: &str) -> String{
        let mut hasher=DefaultHasher::new();
        text.hash(&mut hasher);
        voice.hash(&mut hasher);
        format!("{:016x}", hasher.finish())
    }
    /// Return the path of a fresh cached entry, or `None` if missing or expired.
    ///
    /// Missing files and filesystem errors are both treated as "no entry";
    /// callers should fall through to synthesis in either case.
    pub fn get(&self, text: &str, voice: &str) -> Option<PathBuf>{
        let path=self.path_for(text, voice);
        if !path.exists(){
            return None;
        }
        if self.is_expired(&path){
            return None;
        }
        Some(path)
    }
    /// Write `audio_bytes` to the cache and return the path.
    ///
    /// Creates `cache_dir` (and any parents) if it does not yet exist.
    /// Replaces any existing entry for the same `(text, voice)` pair.
    pub fn store(&self, text: &str, voice: &str, audio_bytes: &[u8]) -> Result<PathBuf, std::io::Error>{
        fs::create_dir_all(&self.cache_dir)?;
        let path=self.path_for(text, voice);
        fs::write(&path, audio_bytes)?;
        Ok(path)
    }
    /// Remove entries older than `max_age_days`; returns the count removed.
    ///
    /// Best-effort: file-system errors during deletion are ignored so that a
    /// single missing file does not abort the sweep. Returns `Ok(0)` if the
    /// cache directory does not exist.
    #[allow(dead_code)]
    pub fn evict_expired(&self) -> Result<usize, std::io::Error>{
        if !self.cache_dir.exists(){
            return Ok(0);
        }
        let mut removed=0;
        for entry in fs::read_dir(&self.cache_dir)?{
            let entry=match entry{
                Ok(e) => e,
                Err(_) => continue,
            };
            let path=entry.path();
            if !is_cache_file(&path){
                continue;
            }
            if self.is_expired(&path)
                && fs::remove_file(&path).is_ok(){
                removed+=1;
            }
        }
        Ok(removed)
    }
    /// Compute the on-disk path for the entry keyed by `(text, voice)`.
    fn path_for(&self, text: &str, voice: &str) -> PathBuf{
        let key=Self::cache_key(text, voice);
        self.cache_dir.join(format!("{}.{}", key, CACHE_EXT))
    }
    /// Return `true` if `path` was last modified more than `max_age_days` ago.
    ///
    /// Missing files are treated as expired so a subsequent store can replace
    /// them. If the modification time cannot be read, the entry is kept (a
    /// missing mtime is not itself a reason to evict).
    fn is_expired(&self, path: &Path) -> bool{
        let metadata=match fs::metadata(path){
            Ok(m) => m,
            Err(_) => return true,
        };
        let modified=match metadata.modified(){
            Ok(t) => t,
            Err(_) => return false,
        };
        let age=match SystemTime::now().duration_since(modified){
            Ok(d) => d,
            Err(_) => return false,
        };
        let max_age=self.max_age_seconds();
        age>Duration::from_secs(max_age)
    }
    /// Saturating computation of `max_age_days * SECS_PER_DAY`.
    fn max_age_seconds(&self) -> u64{
        self.max_age_days.saturating_mul(SECS_PER_DAY)
    }
}
/// Return `true` if `path` ends with the cache extension.
#[allow(dead_code)]
fn is_cache_file(path: &Path) -> bool{
    path.extension().and_then(|e| e.to_str())==Some(CACHE_EXT)
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::fs::FileTimes;
    #[test]
    fn cache_key_is_deterministic(){
        let k1=AudioCache::cache_key("hello", "en_US");
        let k2=AudioCache::cache_key("hello", "en_US");
        assert_eq!(k1, k2);
        assert_eq!(k1.len(), 16);
    }
    #[test]
    fn cache_key_differs_for_different_text(){
        let k1=AudioCache::cache_key("hello", "en_US");
        let k2=AudioCache::cache_key("world", "en_US");
        assert_ne!(k1, k2);
    }
    #[test]
    fn cache_key_differs_for_different_voice(){
        let k1=AudioCache::cache_key("hello", "en_US");
        let k2=AudioCache::cache_key("hello", "en_GB");
        assert_ne!(k1, k2);
    }
    #[test]
    fn cache_key_handles_empty_strings(){
        let k=AudioCache::cache_key("", "");
        assert_eq!(k.len(), 16);
    }
    #[test]
    fn get_returns_none_when_missing(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().to_path_buf(), 30);
        assert!(cache.get("hello", "en_US").is_none());
    }
    #[test]
    fn store_writes_file_and_returns_path(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().to_path_buf(), 30);
        let bytes: Vec<u8>=vec![1, 2, 3, 4];
        let path=cache.store("hello", "en_US", &bytes).expect("store");
        assert!(path.exists());
        assert_eq!(path.extension().unwrap(), "wav");
    }
    #[test]
    fn store_then_get_round_trips(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().to_path_buf(), 30);
        let bytes: Vec<u8>=vec![10, 20, 30];
        cache.store("hello", "en_US", &bytes).expect("store");
        let path=cache.get("hello", "en_US").expect("get");
        let read_back=fs::read(&path).expect("read");
        assert_eq!(read_back, bytes);
    }
    #[test]
    fn store_overwrites_existing_entry(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().to_path_buf(), 30);
        cache.store("hello", "en_US", &[1, 2]).expect("store1");
        cache.store("hello", "en_US", &[3, 4, 5]).expect("store2");
        let path=cache.get("hello", "en_US").expect("get");
        let read_back=fs::read(&path).expect("read");
        assert_eq!(read_back, vec![3, 4, 5]);
    }
    #[test]
    fn store_creates_cache_dir_if_missing(){
        let dir=tempfile::tempdir().expect("tempdir");
        let nested=dir.path().join("a").join("b");
        let cache=AudioCache::new(nested.clone(), 30);
        cache.store("hello", "en_US", &[1, 2]).expect("store");
        assert!(nested.exists());
    }
    #[test]
    fn evict_expired_returns_zero_when_dir_missing(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().join("nope"), 30);
        let removed=cache.evict_expired().expect("evict");
        assert_eq!(removed, 0);
    }
    #[test]
    fn evict_expired_keeps_fresh_entries(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().to_path_buf(), 30);
        cache.store("hello", "en_US", &[1, 2, 3]).expect("store");
        let removed=cache.evict_expired().expect("evict");
        assert_eq!(removed, 0);
        assert!(cache.get("hello", "en_US").is_some());
    }
    #[test]
    fn evict_expired_removes_old_entries(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().to_path_buf(), 1);
        cache.store("hello", "en_US", &[1, 2, 3]).expect("store");
        // Force the file's mtime to 31 days ago.
        let path=cache.get("hello", "en_US").expect("get before");
        let old=SystemTime::now()-Duration::from_secs(31*SECS_PER_DAY);
        let times=FileTimes::new().set_modified(old);
        let f=fs::OpenOptions::new().write(true).open(&path).expect("open");
        f.set_times(times).expect("set_times");
        // Now expired; get should not return it.
        assert!(cache.get("hello", "en_US").is_none());
        let removed=cache.evict_expired().expect("evict");
        assert_eq!(removed, 1);
        assert!(cache.get("hello", "en_US").is_none());
    }
    #[test]
    fn evict_expired_ignores_non_wav_files(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().to_path_buf(), 0);
        // Write a non-cache file with an old mtime.
        let other=dir.path().join("readme.txt");
        fs::write(&other, b"hi").expect("write");
        let old=SystemTime::now()-Duration::from_secs(365*SECS_PER_DAY);
        let times=FileTimes::new().set_modified(old);
        let f=fs::OpenOptions::new().write(true).open(&other).expect("open");
        f.set_times(times).expect("set_times");
        let removed=cache.evict_expired().expect("evict");
        assert_eq!(removed, 0);
        assert!(other.exists());
    }
    #[test]
    fn cache_dir_returns_configured_path(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().to_path_buf(), 30);
        assert_eq!(cache.cache_dir(), dir.path());
    }
    #[test]
    fn max_age_days_returns_configured_value(){
        let cache=AudioCache::new(PathBuf::from("/tmp/cache"), 42);
        assert_eq!(cache.max_age_days(), 42);
    }
    #[test]
    fn path_for_uses_cache_key_and_extension(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().to_path_buf(), 30);
        let path=cache.path_for("hello", "en_US");
        let file_name=path.file_name().unwrap().to_str().unwrap();
        assert!(file_name.ends_with(".wav"));
        assert_eq!(file_name.len(), 16+4);
    }
    #[test]
    fn is_cache_file_recognises_wav_extension(){
        assert!(is_cache_file(Path::new("/tmp/abc.wav")));
        assert!(!is_cache_file(Path::new("/tmp/abc.txt")));
        assert!(!is_cache_file(Path::new("/tmp/abc")));
    }
    #[test]
    fn max_age_seconds_saturates_on_overflow(){
        let cache=AudioCache::new(PathBuf::from("/tmp/cache"), u64::MAX);
        let secs=cache.max_age_seconds();
        assert_eq!(secs, u64::MAX);
    }
    #[test]
    fn zero_max_age_treats_any_old_entry_as_expired(){
        let dir=tempfile::tempdir().expect("tempdir");
        let cache=AudioCache::new(dir.path().to_path_buf(), 0);
        let path=cache.store("hello", "en_US", &[1, 2, 3]).expect("store");
        // Force mtime to 2 seconds ago so duration_since > 0.
        let old=SystemTime::now()-Duration::from_secs(2);
        let times=FileTimes::new().set_modified(old);
        let f=fs::OpenOptions::new().write(true).open(&path).expect("open");
        f.set_times(times).expect("set_times");
        assert!(cache.get("hello", "en_US").is_none());
    }
}
