//! Text-to-speech strategy interface (PLAN.md §10, AGENTS.md §5.2).
//!
//! [`TtsEngine`] is the strategy interface for speech synthesis. The default
//! implementations are the Piper IPC daemon and the platform `tts` crate; a
//! `CachedTtsEngine` decorator wraps any [`TtsEngine`] to add on-disk caching
//! (AGENTS.md §5.2 Decorator). Plugins can supply additional engines via
//! `Box<dyn TtsEngine>`.
use crate::error::CoreError;
/// Metadata describing one available voice.
#[derive(Debug, Clone)]
pub struct VoiceInfo{
    /// Stable voice identifier passed back in [`SynthesisRequest::voice_id`].
    pub id: String,
    /// Human-readable name for UI voice pickers.
    pub display_name: String,
    /// BCP-47 language tag (e.g. `"en-US"`).
    pub language: String,
    /// Sample rate in Hz of the synthesised audio.
    pub sample_rate: u32,
}
/// Caller's request to synthesise a chunk of text.
#[derive(Debug, Clone)]
pub struct SynthesisRequest{
    /// The text to speak.
    pub text: String,
    /// Identifier of the voice to use (see [`VoiceInfo::id`]).
    pub voice_id: String,
    /// Speed multiplier (`1.0` = normal).
    pub speed: f32,
    /// Pitch multiplier (`1.0` = normal).
    pub pitch: f32,
}
/// Raw synthesised audio returned by [`TtsEngine::synthesize`].
#[derive(Debug, Clone)]
pub struct SynthesisResult{
    /// Encoded audio bytes (e.g. WAV/Opus).
    pub audio_bytes: Vec<u8>,
    /// MIME type matching `audio_bytes`, e.g. `"audio/wav"`.
    pub mime_type: String,
    /// Duration of the audio in milliseconds.
    pub duration_ms: u32,
}
/// Strategy interface for text-to-speech synthesis.
///
/// Implementations must be `Send+Sync` so they can be shared behind a
/// `Box<dyn TtsEngine>` in the `ServiceContainer`.
pub trait TtsEngine: Send+Sync{
    /// Stable engine identifier (e.g. `"piper"`, `"system"`).
    fn id(&self) -> &str;
    /// List all voices the engine can currently produce.
    fn list_voices(&self) -> Result<Vec<VoiceInfo>, CoreError>;
    /// Synthesise `request.text` to audio bytes.
    fn synthesize(&self, request: &SynthesisRequest) -> Result<SynthesisResult, CoreError>;
}
#[cfg(test)]
mod tests{
    use super::*;
    struct DummyTtsEngine;
    impl TtsEngine for DummyTtsEngine{
        fn id(&self) -> &str{
            "dummy_tts"
        }
        fn list_voices(&self) -> Result<Vec<VoiceInfo>, CoreError>{
            Ok(vec![VoiceInfo{
                id: "v1".to_string(),
                display_name: "Dummy Voice".to_string(),
                language: "en-US".to_string(),
                sample_rate: 22050,
            }])
        }
        fn synthesize(&self, _request: &SynthesisRequest) -> Result<SynthesisResult, CoreError>{
            Ok(SynthesisResult{
                audio_bytes: vec![0u8, 0u8, 0u8, 0u8],
                mime_type: "audio/wav".to_string(),
                duration_ms: 0,
            })
        }
    }
    fn _assert_object_safe(_: Box<dyn TtsEngine>){}
    #[test]
    fn dummy_tts_engine_lists_voice_and_synthesizes(){
        let engine=DummyTtsEngine;
        let voices=engine.list_voices().expect("list_voices ok");
        assert_eq!(voices.len(), 1);
        assert_eq!(voices[0].id, "v1");
        let request=SynthesisRequest{
            text: "hello".to_string(),
            voice_id: "v1".to_string(),
            speed: 1.0,
            pitch: 1.0,
        };
        let result=engine.synthesize(&request).expect("synthesize ok");
        assert_eq!(result.mime_type, "audio/wav");
        assert!(!result.audio_bytes.is_empty());
    }
}
