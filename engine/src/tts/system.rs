//! Platform text-to-speech engine stub backed by the host OS speech synthesizer.
//!
//! [`SystemTtsEngine`] is the strategy implementation that will eventually use
//! the `tts` crate to route through macOS `say`, Windows SAPI, and Linux
//! speech-dispatcher.
//!
//! This is a stub: `synthesize` returns a [`SynthesisResult`] with empty
//! `audio_bytes` (the real platform bindings will fill in raw PCM samples)
//! and `mime_type: "audio/L16"`. The duration is approximated at 100ms per
//! character so callers can exercise timing-dependent code paths. Wiring
//! through the `ServiceContainer` is possible as a fallback when the Piper
//! IPC daemon is unavailable.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::traits::tts::{SynthesisRequest, SynthesisResult, TtsEngine, VoiceInfo};
/// [`TtsEngine`] backed by the operating system's native speech synthesizer.
///
/// Real implementation will use the `tts` crate (macOS `say`, Windows SAPI,
/// Linux speech-dispatcher). Until then, [`synthesize`] returns an empty
/// `audio_bytes` stub with `mime_type: "audio/L16"` and a duration of
/// `text.len()*100` ms. Construct via [`SystemTtsEngine::new`] or [`Default`].
pub struct SystemTtsEngine;
impl SystemTtsEngine{
    /// Create a new stub system TTS engine.
    pub fn new() -> Self{
        SystemTtsEngine
    }
}
impl Default for SystemTtsEngine{
    fn default() -> Self{
        SystemTtsEngine
    }
}
impl TtsEngine for SystemTtsEngine{
    fn id(&self) -> &str{
        "system_tts"
    }
    fn list_voices(&self) -> Result<Vec<VoiceInfo>, CoreError>{
        Ok(vec![VoiceInfo{
            id: "system-default".to_string(),
            display_name: "System Default Voice".to_string(),
            language: "en-US".to_string(),
            sample_rate: 22050,
        }])
    }
    fn synthesize(&self, request: &SynthesisRequest) -> Result<SynthesisResult, CoreError>{
        let text_len=request.text.len() as u32;
        Ok(SynthesisResult{
            audio_bytes: Vec::new(),
            mime_type: "audio/L16".to_string(),
            duration_ms: text_len.saturating_mul(100),
        })
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn id_is_system_tts(){
        let engine=SystemTtsEngine::new();
        assert_eq!(engine.id(), "system_tts");
    }
    #[test]
    fn list_voices_returns_default_voice(){
        let engine=SystemTtsEngine::new();
        let voices=engine.list_voices().expect("list_voices ok");
        assert_eq!(voices.len(), 1);
        assert_eq!(voices[0].id, "system-default");
        assert_eq!(voices[0].display_name, "System Default Voice");
        assert_eq!(voices[0].language, "en-US");
        assert_eq!(voices[0].sample_rate, 22050);
    }
    #[test]
    fn synthesize_returns_result_with_l16_mime(){
        let engine=SystemTtsEngine::new();
        let request=SynthesisRequest{
            text: "hello".to_string(),
            voice_id: "system-default".to_string(),
            speed: 1.0,
            pitch: 1.0,
        };
        let result=engine.synthesize(&request).expect("synthesize ok");
        assert_eq!(result.mime_type, "audio/L16");
        assert!(result.audio_bytes.is_empty());
        assert_eq!(result.duration_ms, 500);
    }
    #[test]
    fn synthesize_duration_scales_with_text_length(){
        let engine=SystemTtsEngine::new();
        let short=SynthesisRequest{
            text: "hi".to_string(),
            voice_id: "system-default".to_string(),
            speed: 1.0,
            pitch: 1.0,
        };
        let long=SynthesisRequest{
            text: "hello world".to_string(),
            voice_id: "system-default".to_string(),
            speed: 1.0,
            pitch: 1.0,
        };
        let short_result=engine.synthesize(&short).expect("short ok");
        let long_result=engine.synthesize(&long).expect("long ok");
        assert_eq!(short_result.duration_ms, 200);
        assert_eq!(long_result.duration_ms, 1100);
    }
    #[test]
    fn system_engine_is_object_safe(){
        let engine: Box<dyn TtsEngine>=Box::new(SystemTtsEngine::new());
        assert_eq!(engine.id(), "system_tts");
        let voices=engine.list_voices().expect("list_voices ok");
        assert_eq!(voices.len(), 1);
    }
}
