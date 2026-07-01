//! IPC-based TTS engine stub (PLAN.md §4.4, §10).
//!
//! [`IpcTtsEngine`] is the strategy implementation that will eventually talk
//! to the Piper daemon over a Unix socket / Windows named pipe. The real
//! implementation will send a JSON request containing the text and voice id
//! and receive the path of a synthesised audio file in response.
//!
//! This is a stub: `synthesize` always returns [`CoreError::Config`] so that
//! the caller can detect the unavailability and fall back to
//! [`SystemTtsEngine`](super::system::SystemTtsEngine) or
//! [`MockTtsEngine`](super::mock::MockTtsEngine). Wiring through the
//! `ServiceContainer` is still possible to exercise the fallback chain.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::traits::tts::{SynthesisRequest, SynthesisResult, TtsEngine, VoiceInfo};
/// [`TtsEngine`] that talks to the Piper daemon over a Unix socket or named pipe.
///
/// Real implementation will send JSON over the socket:
/// `{"text":"...","voice_id":"...","speed":1.0,"pitch":1.0}` and receive the
/// path of an audio file produced by the daemon. Until then, [`synthesize`]
/// signals failure via [`CoreError::Config`] so callers can fall back.
pub struct IpcTtsEngine{
    socket_path: String,
    voice_id: String,
}
impl IpcTtsEngine{
    /// Create a new stub IPC engine pointing at `socket_path` for `voice_id`.
    pub fn new(socket_path: String, voice_id: String) -> Self{
        IpcTtsEngine{ socket_path, voice_id }
    }
    /// Path of the socket / named pipe the engine would connect to.
    pub fn socket_path(&self) -> &str{
        &self.socket_path
    }
    /// Identifier of the voice this engine is configured to use.
    pub fn voice_id(&self) -> &str{
        &self.voice_id
    }
}
impl TtsEngine for IpcTtsEngine{
    fn id(&self) -> &str{
        "ipc_tts"
    }
    fn list_voices(&self) -> Result<Vec<VoiceInfo>, CoreError>{
        Ok(vec![])
    }
    fn synthesize(&self, _request: &SynthesisRequest) -> Result<SynthesisResult, CoreError>{
        Err(CoreError::Config("IPC TTS daemon not connected. Using fallback.".to_string()))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn id_is_ipc_tts(){
        let engine=IpcTtsEngine::new("/tmp/piper.sock".to_string(), "v1".to_string());
        assert_eq!(engine.id(), "ipc_tts");
    }
    #[test]
    fn list_voices_returns_empty_vec(){
        let engine=IpcTtsEngine::new("/tmp/piper.sock".to_string(), "v1".to_string());
        let voices=engine.list_voices().expect("list_voices ok");
        assert!(voices.is_empty());
    }
    #[test]
    fn synthesize_returns_config_error(){
        let engine=IpcTtsEngine::new("/tmp/piper.sock".to_string(), "v1".to_string());
        let request=SynthesisRequest{
            text: "hello".to_string(),
            voice_id: "v1".to_string(),
            speed: 1.0,
            pitch: 1.0,
        };
        let result=engine.synthesize(&request);
        assert!(result.is_err());
        match result{
            Err(CoreError::Config(msg))=>{
                assert!(msg.contains("IPC TTS daemon not connected"));
            }
            _=>{
                panic!("expected CoreError::Config, got: {:?}", result);
            }
        }
    }
    #[test]
    fn new_stores_socket_path_and_voice_id(){
        let engine=IpcTtsEngine::new("/tmp/piper.sock".to_string(), "voice-1".to_string());
        assert_eq!(engine.socket_path(), "/tmp/piper.sock");
        assert_eq!(engine.voice_id(), "voice-1");
    }
    #[test]
    fn ipc_engine_is_object_safe(){
        let engine: Box<dyn TtsEngine>=Box::new(IpcTtsEngine::new("/tmp/piper.sock".to_string(), "v1".to_string()));
        assert_eq!(engine.id(), "ipc_tts");
        assert!(engine.list_voices().expect("list_voices ok").is_empty());
    }
}
