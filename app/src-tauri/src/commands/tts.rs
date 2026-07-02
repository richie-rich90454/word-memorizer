//! TTS Tauri commands (PLAN.md §5.2, §10).
//!
//! Bridges the [`TtsEngine`](word_memorizer_core::traits::TtsEngine) strategy
//! in the [`ServiceContainer`] with the frontend. Audio bytes are returned
//! as `Vec<u8>` (serialized as a JSON array); a later phase may stream them
//! via a Tauri channel for efficiency. [`get_tts_health`] also checks the
//! Piper daemon via [`TtsDaemonManager`](crate::ipc::TtsDaemonManager).
use word_memorizer_core::di::ServiceContainer;
use word_memorizer_core::traits::{SynthesisRequest};
use crate::ipc::TtsDaemonManager;
/// Serializable voice metadata for the frontend voice picker.
#[derive(serde::Serialize)]
pub struct VoiceInfoDto{
    pub id: String,
    pub display_name: String,
    pub language: String,
    pub sample_rate: u32,
}
/// Serializable synthesis result for the frontend audio player.
#[derive(serde::Serialize)]
pub struct SynthesisResultDto{
    pub mime_type: String,
    pub duration_ms: u32,
    pub audio_bytes: Vec<u8>,
}
/// Health-check payload describing the TTS subsystem state.
#[derive(serde::Serialize)]
pub struct TtsHealth{
    pub status: String,
    pub engine_id: String,
    pub daemon_running: bool,
}
/// List all available TTS voices from the registered engine.
#[tauri::command]
pub async fn list_tts_voices(
    container: tauri::State<'_, ServiceContainer>,
) -> Result<Vec<VoiceInfoDto>, String>{
    let voices=container.tts_engine().list_voices()
        .map_err(|e| e.to_string())?;
    Ok(voices.into_iter().map(|v| VoiceInfoDto{
        id: v.id,
        display_name: v.display_name,
        language: v.language,
        sample_rate: v.sample_rate,
    }).collect())
}
/// Synthesize `text` with `voice_id` using the registered TTS engine.
#[tauri::command]
pub async fn synthesize_speech(
    text: String,
    voice_id: String,
    container: tauri::State<'_, ServiceContainer>,
) -> Result<SynthesisResultDto, String>{
    let request=SynthesisRequest{
        text,
        voice_id,
        speed: 1.0,
        pitch: 1.0,
    };
    let result=container.tts_engine().synthesize(&request)
        .map_err(|e| e.to_string())?;
    Ok(SynthesisResultDto{
        mime_type: result.mime_type,
        duration_ms: result.duration_ms,
        audio_bytes: result.audio_bytes,
    })
}
/// Return TTS subsystem health: engine ID, daemon status, and overall state.
#[tauri::command]
pub async fn get_tts_health(
    container: tauri::State<'_, ServiceContainer>,
    daemon: tauri::State<'_, TtsDaemonManager>,
) -> Result<TtsHealth, String>{
    let daemon_running=daemon.is_running();
    let engine_id=container.tts_engine().id().to_string();
    let status=if daemon_running{
        "healthy"
    }
    else{
        "fallback"
    };
    Ok(TtsHealth{
        status: status.to_string(),
        engine_id,
        daemon_running,
    })
}
