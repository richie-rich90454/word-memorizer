//! Platform text-to-speech engine backed by the host OS speech synthesizer.
//!
//! Future implementation will route through the `tts` crate, which wraps
//! macOS `say`, Windows SAPI, and Linux speech-dispatcher. This is a stub:
//! `synthesize` returns [`CoreError::Tts`] until the platform bindings are
//! wired in; callers should fall back to [`MockTtsEngine`](super::mock::MockTtsEngine).
use word_memorizer_core::error::CoreError;
use word_memorizer_core::traits::tts::{SynthesisRequest, SynthesisResult, TtsEngine, VoiceInfo};
/// [`TtsEngine`] backed by the operating system's native speech synthesizer.
///
/// This is a stub: `synthesize` always returns a [`CoreError::Tts`] until the
/// `tts` crate (macOS `say`, Windows SAPI, Linux speech-dispatcher) is wired
/// in. Construct via [`SystemTtsEngine::new`] or [`Default`].
pub struct SystemTtsEngine;
impl SystemTtsEngine{
    /// Create a new stub system TTS engine.
    pub fn new() -> Self{
        SystemTtsEngine
    }
}
impl Default for SystemTtsEngine{
    fn default() -> Self{
        SystemTtsEngine::new()
    }
}
impl TtsEngine for SystemTtsEngine{
    fn id(&self) -> &str{
        "system"
    }
    fn list_voices(&self) -> Result<Vec<VoiceInfo>, CoreError>{
        Ok(vec![])
    }
    fn synthesize(&self, _request: &SynthesisRequest) -> Result<SynthesisResult, CoreError>{
        Err(CoreError::Tts("System TTS not yet implemented. Using MockTtsEngine as fallback.".to_string()))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn id_is_system(){
        let engine=SystemTtsEngine::new();
        assert_eq!(engine.id(), "system");
    }
    #[test]
    fn list_voices_returns_empty_vec(){
        let engine=SystemTtsEngine::new();
        let voices=engine.list_voices().expect("list_voices ok");
        assert!(voices.is_empty());
    }
    #[test]
    fn synthesize_returns_tts_error(){
        let engine=SystemTtsEngine::new();
        let request=SynthesisRequest{
            text: "hello".to_string(),
            voice_id: "v1".to_string(),
            speed: 1.0,
            pitch: 1.0,
        };
        let result=engine.synthesize(&request);
        assert!(result.is_err());
        match result{
            Err(CoreError::Tts(_))=>{},
            _=>panic!("expected CoreError::Tts"),
        }
    }
    #[test]
    fn system_engine_is_object_safe(){
        let engine: Box<dyn TtsEngine>=Box::new(SystemTtsEngine::new());
        assert_eq!(engine.id(), "system");
        assert!(engine.list_voices().expect("list_voices ok").is_empty());
    }
}