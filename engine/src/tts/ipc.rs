//! IPC-based TTS engine that communicates with the Piper daemon over a Unix socket / named pipe.
//! Stub implementation; real IPC will be added in the Piper daemon phase.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::traits::tts::{SynthesisRequest, SynthesisResult, TtsEngine, VoiceInfo};
/// [`TtsEngine`] that talks to the Piper daemon over a Unix socket or named pipe.
///
/// This is a stub: `synthesize` always returns a [`CoreError::Tts`] until the
/// Piper daemon IPC protocol is implemented in a later phase. Wiring through
/// `ServiceContainer` is still possible so callers can exercise the fallback
/// chain via [`MockTtsEngine`](super::mock::MockTtsEngine).
pub struct IpcTtsEngine{
    socket_path: String,
}
impl IpcTtsEngine{
    /// Create a new stub IPC engine pointing at `socket_path`.
    pub fn new(socket_path: String) -> Self{
        IpcTtsEngine{ socket_path }
    }
    /// Path of the socket / named pipe the engine would connect to.
    pub fn socket_path(&self) -> &str{
        &self.socket_path
    }
}
impl TtsEngine for IpcTtsEngine{
    fn id(&self) -> &str{
        "ipc_piper"
    }
    fn list_voices(&self) -> Result<Vec<VoiceInfo>, CoreError>{
        Ok(vec![])
    }
    fn synthesize(&self, _request: &SynthesisRequest) -> Result<SynthesisResult, CoreError>{
        Err(CoreError::Tts("IPC TTS engine not yet connected. Ensure piper-daemon is running.".to_string()))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn id_is_ipc_piper(){
        let engine=IpcTtsEngine::new("/tmp/piper.sock".to_string());
        assert_eq!(engine.id(), "ipc_piper");
    }
    #[test]
    fn socket_path_is_stored(){
        let engine=IpcTtsEngine::new("/tmp/piper.sock".to_string());
        assert_eq!(engine.socket_path(), "/tmp/piper.sock");
    }
    #[test]
    fn list_voices_returns_empty_vec(){
        let engine=IpcTtsEngine::new("/tmp/piper.sock".to_string());
        let voices=engine.list_voices().expect("list_voices ok");
        assert!(voices.is_empty());
    }
    #[test]
    fn synthesize_returns_tts_error(){
        let engine=IpcTtsEngine::new("/tmp/piper.sock".to_string());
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
    fn ipc_engine_is_object_safe(){
        let engine: Box<dyn TtsEngine>=Box::new(IpcTtsEngine::new("/tmp/piper.sock".to_string()));
        assert_eq!(engine.id(), "ipc_piper");
        assert!(engine.list_voices().expect("list_voices ok").is_empty());
    }
}
