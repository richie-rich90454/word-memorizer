//! In-process mock [`TtsEngine`] for tests and offline development.
//!
//! [`MockTtsEngine`] returns a tiny fake WAV header (RIFF chunk) so callers
//! can exercise the TTS plumbing without a real synthesiser or daemon. It
//! exposes one voice (`mock-voice`) and is the default TTS implementation
//! wired by `ContainerBuilder` in tests.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::traits::tts::{SynthesisRequest, SynthesisResult, TtsEngine, VoiceInfo};
/// Deterministic, dependency-free [`TtsEngine`] used for tests and fallbacks.
///
/// Construct via [`MockTtsEngine::new`] or [`Default`]. `synthesize` returns
/// a 12-byte fake WAV header (RIFF magic) and a duration of `text.len()*50`
/// ms, which is enough to validate IPC, caching, and wiring without a real
/// Piper daemon.
pub struct MockTtsEngine{
    voice_id: String,
}
impl MockTtsEngine{
    /// Create a mock engine exposing the default mock voice.
    pub fn new() -> Self{
        MockTtsEngine{ voice_id: "mock-voice".to_string() }
    }
}
impl Default for MockTtsEngine{
    fn default() -> Self{
        MockTtsEngine::new()
    }
}
impl TtsEngine for MockTtsEngine{
    fn id(&self) -> &str{
        "mock-tts"
    }
    fn list_voices(&self) -> Result<Vec<VoiceInfo>, CoreError>{
        Ok(vec![VoiceInfo{
            id: self.voice_id.clone(),
            display_name: "Mock Voice".to_string(),
            language: "en-US".to_string(),
            sample_rate: 22050,
        }])
    }
    fn synthesize(&self, request: &SynthesisRequest) -> Result<SynthesisResult, CoreError>{
        // Return a tiny fake WAV header (RIFF chunk) with zero-length data.
        let audio_bytes: Vec<u8>=vec![
            b'R', b'I', b'F', b'F',
            0, 0, 0, 0,
            b'W', b'A', b'V', b'E',
        ];
        let text_len=request.text.len() as u32;
        Ok(SynthesisResult{
            audio_bytes,
            mime_type: "audio/wav".to_string(),
            duration_ms: text_len.saturating_mul(50),
        })
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn list_voices_returns_one_voice(){
        let engine=MockTtsEngine::new();
        let voices=engine.list_voices().expect("list_voices ok");
        assert_eq!(voices.len(), 1);
        assert_eq!(voices[0].id, "mock-voice");
        assert_eq!(voices[0].display_name, "Mock Voice");
        assert_eq!(voices[0].language, "en-US");
        assert_eq!(voices[0].sample_rate, 22050);
    }
    #[test]
    fn synthesize_returns_wav_magic_bytes(){
        let engine=MockTtsEngine::new();
        let request=SynthesisRequest{
            text: "hello".to_string(),
            voice_id: "mock-voice".to_string(),
            speed: 1.0,
            pitch: 1.0,
        };
        let result=engine.synthesize(&request).expect("synthesize ok");
        assert_eq!(result.mime_type, "audio/wav");
        assert_eq!(result.audio_bytes.len(), 12);
        assert!(result.audio_bytes.starts_with(b"RIFF"));
        let tail=&result.audio_bytes[8..];
        assert_eq!(tail, b"WAVE");
        assert_eq!(result.duration_ms, 250);
    }
    #[test]
    fn default_construction_matches_new(){
        let from_new=MockTtsEngine::new();
        let from_default=MockTtsEngine::default();
        assert_eq!(from_new.id(), from_default.id());
        let new_voices=from_new.list_voices().expect("new voices");
        let default_voices=from_default.list_voices().expect("default voices");
        assert_eq!(new_voices.len(), 1);
        assert_eq!(default_voices.len(), 1);
        assert_eq!(new_voices[0].id, default_voices[0].id);
    }
    #[test]
    fn tts_engine_is_object_safe(){
        let engine: Box<dyn TtsEngine>=Box::new(MockTtsEngine::new());
        assert_eq!(engine.id(), "mock-tts");
        let voices=engine.list_voices().expect("list_voices ok");
        assert_eq!(voices.len(), 1);
    }
}
