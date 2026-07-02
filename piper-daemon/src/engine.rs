//! TTS engine abstraction for the Piper daemon (PLAN.md §10.1).
//!
//! [`TtsEngine`] is the strategy interface used by the IPC server to
//! synthesise speech. The default implementation is [`StubEngine`], which
//! emits silent WAV files (sufficient to exercise the daemon without a
//! real Piper binary). The optional `piper` Cargo feature unlocks
//! [`PiperEngine`], a placeholder that integrates with `piper-rs`; when the
//! feature is off, only [`StubEngine`] is compiled.
//!
//! Errors reuse [`crate::protocol::TtsError`] so the server can forward
//! them to the client as the wire-level error response without conversion.
use crate::cache::AudioCache;
use crate::protocol::TtsError;
use crate::wav::generate_silent_wav;
use std::path::Path;
use std::path::PathBuf;
/// Default sample rate (Hz) used by [`StubEngine`] when synthesising audio.
pub const DEFAULT_SAMPLE_RATE: u32=22050;
/// Default cache expiry in days (PLAN.md §10.1: "default 30").
pub const DEFAULT_MAX_AGE_DAYS: u64=30;
/// Duration per character in milliseconds for [`StubEngine`] output.
pub const MS_PER_CHAR: u32=100;
/// Result of a successful synthesis: path to the cached audio file and
/// its duration in milliseconds.
///
/// `audio_path` points to a file owned by the daemon's cache; the client
/// should read it before the entry expires.
#[derive(Debug, Clone)]
pub struct SynthesisResult{
    /// Absolute path to the cached WAV file.
    pub audio_path: PathBuf,
    /// Duration of the audio in milliseconds.
    pub duration_ms: u32,
}
/// Strategy interface for speech synthesis (AGENTS.md §5.2).
///
/// Implementations must be `Send+Sync` so they can be shared behind
/// `Arc<dyn TtsEngine>` across multiple IPC connections.
pub trait TtsEngine: Send+Sync{
    /// Synthesise `text` with `voice` at `speed` multiplier.
    ///
    /// On success, returns a [`SynthesisResult`] pointing at the cached
    /// audio file. On failure, returns a [`TtsError`] whose `error` field
    /// is forwarded verbatim to the client over the wire.
    fn synthesize(&self, text: &str, voice: &str, speed: f32) -> Result<SynthesisResult, TtsError>;
}
/// Stateless fallback engine that emits silent WAV files.
///
/// Construct via [`StubEngine::new`] with the daemon's cache directory.
/// Each synthesis computes `duration_ms=text.chars().count()*100`, generates
/// a 16-bit PCM mono WAV at [`DEFAULT_SAMPLE_RATE`], and writes it to the
/// cache keyed by `(text, voice)`. Subsequent requests with the same
/// `(text, voice)` return the cached file directly. The `speed` argument
/// is intentionally ignored: the stub exists to exercise the IPC and cache
/// plumbing, not to model Piper's exact timing.
pub struct StubEngine{
    cache_dir: PathBuf,
}
impl StubEngine{
    /// Create a new stub engine writing to `cache_dir`.
    pub fn new(cache_dir: PathBuf) -> Self{
        StubEngine{ cache_dir }
    }
    /// Directory where cached WAV files are stored.
    #[allow(dead_code)]
    pub fn cache_dir(&self) -> &Path{
        &self.cache_dir
    }
    /// Compute the duration (ms) for the given text per [`MS_PER_CHAR`].
    fn duration_for(text: &str) -> u32{
        let chars=text.chars().count() as u32;
        chars.saturating_mul(MS_PER_CHAR)
    }
    /// Build the on-disk cache used by this engine.
    fn cache(&self) -> AudioCache{
        AudioCache::new(self.cache_dir.clone(), DEFAULT_MAX_AGE_DAYS)
    }
}
impl TtsEngine for StubEngine{
    fn synthesize(&self, text: &str, voice: &str, _speed: f32) -> Result<SynthesisResult, TtsError>{
        let duration_ms=Self::duration_for(text);
        let cache=self.cache();
        if let Some(path)=cache.get(text, voice){
            return Ok(SynthesisResult{ audio_path: path, duration_ms });
        }
        let wav_bytes=generate_silent_wav(duration_ms, DEFAULT_SAMPLE_RATE);
        let path=cache.store(text, voice, &wav_bytes).map_err(|e| TtsError::new(e.to_string()))?;
        Ok(SynthesisResult{ audio_path: path, duration_ms })
    }
}
/// Real Piper synthesis engine (PLAN.md §10.1).
///
/// Only compiled when the `piper` Cargo feature is enabled. The default
/// build does not enable `piper`, so [`StubEngine`] is used instead.
///
/// When `piper` is enabled, this struct loads the voice model at
/// `voice_model_path` on construction and writes synthesised audio to
/// `cache_dir`. The actual `piper-rs` integration is left as a placeholder
/// returning an error; see the TODO in [`PiperEngine::synthesize`].
#[cfg(feature="piper")]
pub struct PiperEngine{
    voice_model_path: PathBuf,
    cache_dir: PathBuf,
}
#[cfg(feature="piper")]
impl PiperEngine{
    /// Create a new Piper engine loading `voice_model_path` and writing
    /// to `cache_dir`.
    pub fn new(voice_model_path: PathBuf, cache_dir: PathBuf) -> Self{
        PiperEngine{ voice_model_path, cache_dir }
    }
    /// Path of the voice model loaded at construction time.
    pub fn voice_model_path(&self) -> &Path{
        &self.voice_model_path
    }
    /// Directory where synthesised audio is cached.
    pub fn cache_dir(&self) -> &Path{
        &self.cache_dir
    }
}
#[cfg(feature="piper")]
impl TtsEngine for PiperEngine{
    fn synthesize(&self, _text: &str, _voice: &str, _speed: f32) -> Result<SynthesisResult, TtsError>{
        // TODO: integrate with piper-rs once the dependency is added. For
        // now, signal that the integration is not yet implemented so the
        // caller can fall back to StubEngine or surface the message.
        Err(TtsError::new("piper-rs integration not implemented".to_string()))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::wav::parse_wav_header;
    use crate::wav::WAV_HEADER_SIZE;
    use std::fs;
    #[test]
    fn stub_engine_synthesize_returns_ok(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        let result=engine.synthesize("hello", "en_US", 1.0);
        assert!(result.is_ok());
    }
    #[test]
    fn stub_engine_writes_wav_file(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        let result=engine.synthesize("hello", "en_US", 1.0).expect("synthesize");
        assert!(result.audio_path.exists());
        let bytes=fs::read(&result.audio_path).expect("read");
        assert!(bytes.len()>WAV_HEADER_SIZE as usize);
    }
    #[test]
    fn stub_engine_duration_is_100ms_per_char(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        let result=engine.synthesize("hello", "en_US", 1.0).expect("synthesize");
        assert_eq!(result.duration_ms, 500);
    }
    #[test]
    fn stub_engine_duration_for_empty_text(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        let result=engine.synthesize("", "en_US", 1.0).expect("synthesize");
        assert_eq!(result.duration_ms, 0);
    }
    #[test]
    fn stub_engine_duration_counts_chars_not_bytes(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        // "héllo" is 5 chars but 6 bytes (é is 2 bytes in UTF-8).
        let result=engine.synthesize("héllo", "en_US", 1.0).expect("synthesize");
        assert_eq!(result.duration_ms, 500);
    }
    #[test]
    fn stub_engine_ignores_speed_for_duration(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        let slow=engine.synthesize("hello", "en_US", 0.5).expect("slow");
        let fast=engine.synthesize("hello", "en_US", 2.0).expect("fast");
        assert_eq!(slow.duration_ms, fast.duration_ms);
    }
    #[test]
    fn stub_engine_writes_valid_wav_header(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        let result=engine.synthesize("hello", "en_US", 1.0).expect("synthesize");
        let bytes=fs::read(&result.audio_path).expect("read");
        let header=parse_wav_header(&bytes).expect("valid header");
        assert_eq!(header.sample_rate, DEFAULT_SAMPLE_RATE);
        assert_eq!(header.channels, 1);
        assert_eq!(header.bits_per_sample, 16);
    }
    #[test]
    fn stub_engine_data_size_matches_duration(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        let result=engine.synthesize("hello", "en_US", 1.0).expect("synthesize");
        let bytes=fs::read(&result.audio_path).expect("read");
        let header=parse_wav_header(&bytes).expect("parse");
        // duration_ms=500, sample_rate=22050 -> 11025 samples * 2 bytes = 22050 bytes.
        assert_eq!(header.data_size, 22050);
    }
    #[test]
    fn stub_engine_caches_repeated_requests(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        let first=engine.synthesize("hello", "en_US", 1.0).expect("first");
        let second=engine.synthesize("hello", "en_US", 1.0).expect("second");
        assert_eq!(first.audio_path, second.audio_path);
    }
    #[test]
    fn stub_engine_separates_different_text(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        let first=engine.synthesize("hello", "en_US", 1.0).expect("first");
        let second=engine.synthesize("world", "en_US", 1.0).expect("second");
        assert_ne!(first.audio_path, second.audio_path);
    }
    #[test]
    fn stub_engine_separates_different_voice(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        let first=engine.synthesize("hello", "en_US", 1.0).expect("first");
        let second=engine.synthesize("hello", "en_GB", 1.0).expect("second");
        assert_ne!(first.audio_path, second.audio_path);
    }
    #[test]
    fn stub_engine_creates_cache_dir_if_missing(){
        let dir=tempfile::tempdir().expect("tempdir");
        let nested=dir.path().join("a").join("b");
        let engine=StubEngine::new(nested.clone());
        engine.synthesize("hello", "en_US", 1.0).expect("synthesize");
        assert!(nested.exists());
    }
    #[test]
    fn stub_engine_cache_dir_returns_configured_path(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine=StubEngine::new(dir.path().to_path_buf());
        assert_eq!(engine.cache_dir(), dir.path());
    }
    #[test]
    fn stub_engine_is_object_safe(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine: Box<dyn TtsEngine>=Box::new(StubEngine::new(dir.path().to_path_buf()));
        let result=engine.synthesize("hello", "en_US", 1.0);
        assert!(result.is_ok());
    }
    #[test]
    fn stub_engine_arc_safe(){
        let dir=tempfile::tempdir().expect("tempdir");
        let engine: std::sync::Arc<dyn TtsEngine>=std::sync::Arc::new(StubEngine::new(dir.path().to_path_buf()));
        let cloned=engine.clone();
        let result=cloned.synthesize("hello", "en_US", 1.0);
        assert!(result.is_ok());
    }
    #[test]
    fn duration_for_handles_long_text(){
        let long="a".repeat(10_000);
        let duration=StubEngine::duration_for(&long);
        assert_eq!(duration, 1_000_000);
    }
    #[test]
    fn synthesis_result_holds_path_and_duration(){
        let path=PathBuf::from("/tmp/cache/abc.wav");
        let result=SynthesisResult{
            audio_path: path.clone(),
            duration_ms: 1200,
        };
        assert_eq!(result.audio_path, path);
        assert_eq!(result.duration_ms, 1200);
    }
    #[test]
    fn default_constants_have_expected_values(){
        assert_eq!(DEFAULT_SAMPLE_RATE, 22050);
        assert_eq!(DEFAULT_MAX_AGE_DAYS, 30);
        assert_eq!(MS_PER_CHAR, 100);
    }
    #[cfg(feature="piper")]
    mod piper_tests{
        use super::*;
        #[test]
        fn piper_engine_new_stores_paths(){
            let voice=PathBuf::from("/voices/en_US.onnx");
            let cache=PathBuf::from("/cache");
            let engine=PiperEngine::new(voice.clone(), cache.clone());
            assert_eq!(engine.voice_model_path(), &voice);
            assert_eq!(engine.cache_dir(), &cache);
        }
        #[test]
        fn piper_engine_synthesize_returns_not_implemented(){
            let voice=PathBuf::from("/voices/en_US.onnx");
            let cache=PathBuf::from("/cache");
            let engine=PiperEngine::new(voice, cache);
            let result=engine.synthesize("hello", "en_US", 1.0);
            assert!(result.is_err());
            assert_eq!(result.unwrap_err().error, "piper-rs integration not implemented");
        }
        #[test]
        fn piper_engine_is_object_safe(){
            let voice=PathBuf::from("/voices/en_US.onnx");
            let cache=PathBuf::from("/cache");
            let engine: Box<dyn TtsEngine>=Box::new(PiperEngine::new(voice, cache));
            let result=engine.synthesize("hello", "en_US", 1.0);
            assert!(result.is_err());
        }
    }
}
