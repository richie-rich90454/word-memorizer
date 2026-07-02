//! IPC protocol types for the Piper daemon (PLAN.md §10.1).
//!
//! The daemon speaks JSON over a Unix domain socket (Unix) or named pipe
//! (Windows). Each request is a single line of JSON terminated by `\n`
//! containing a [`TtsRequest`]; the daemon replies with a single line of
//! JSON containing either a [`TtsResponse`] (success) or a [`TtsError`]
//! (failure).
//!
//! Wire format example:
//! ```text
//! -> {"text":"hello","voice":"en_US","speed":1.0}
//! <- {"audio_path":"/cache/abc.wav","duration_ms":1200}
//! ```
use serde::{Deserialize, Serialize};
/// Client request: synthesize `text` with `voice` at `speed` multiplier.
///
/// `voice` is the voice identifier (e.g. `"en_US"`); `speed` is a multiplier
/// where `1.0` is normal speed. Both fields are required.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TtsRequest{
    /// The text to synthesise.
    pub text: String,
    /// Voice identifier (e.g. `"en_US"`).
    pub voice: String,
    /// Speed multiplier (`1.0` = normal).
    pub speed: f32,
}
/// Successful response: path to the synthesised audio file and its duration.
///
/// The `audio_path` points to a file on disk owned by the daemon's cache;
/// the client should read and cache the bytes locally if needed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TtsResponse{
    /// Absolute path to the cached WAV file.
    pub audio_path: String,
    /// Duration of the audio in milliseconds.
    pub duration_ms: u32,
}
/// Error response: human-readable description of what went wrong.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TtsError{
    /// Human-readable error message.
    pub error: String,
}
impl TtsError{
    /// Construct a new error response with the given message.
    pub fn new(message: String) -> Self{
        TtsError{ error: message }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn tts_request_serializes_to_json(){
        let request=TtsRequest{
            text: "hello".to_string(),
            voice: "en_US".to_string(),
            speed: 1.0,
        };
        let json=serde_json::to_string(&request).expect("serialize");
        assert!(json.contains("\"text\":\"hello\""));
        assert!(json.contains("\"voice\":\"en_US\""));
        assert!(json.contains("\"speed\":1.0"));
    }
    #[test]
    fn tts_request_round_trips(){
        let request=TtsRequest{
            text: "hello world".to_string(),
            voice: "en_US".to_string(),
            speed: 1.5,
        };
        let json=serde_json::to_string(&request).expect("serialize");
        let back: TtsRequest=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, request);
    }
    #[test]
    fn tts_request_deserializes_from_spec_example(){
        let raw=r#"{"text":"hello","voice":"en_US","speed":1.0}"#;
        let req: TtsRequest=serde_json::from_str(raw).expect("deserialize");
        assert_eq!(req.text, "hello");
        assert_eq!(req.voice, "en_US");
        assert!((req.speed-1.0).abs()<f32::EPSILON);
    }
    #[test]
    fn tts_response_serializes_to_json(){
        let response=TtsResponse{
            audio_path: "/cache/abc.wav".to_string(),
            duration_ms: 1200,
        };
        let json=serde_json::to_string(&response).expect("serialize");
        assert!(json.contains("\"audio_path\":\"/cache/abc.wav\""));
        assert!(json.contains("\"duration_ms\":1200"));
    }
    #[test]
    fn tts_response_round_trips(){
        let response=TtsResponse{
            audio_path: "/cache/xyz.wav".to_string(),
            duration_ms: 999,
        };
        let json=serde_json::to_string(&response).expect("serialize");
        let back: TtsResponse=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, response);
    }
    #[test]
    fn tts_response_deserializes_from_spec_example(){
        let raw=r#"{"audio_path":"/cache/abc.wav","duration_ms":1200}"#;
        let resp: TtsResponse=serde_json::from_str(raw).expect("deserialize");
        assert_eq!(resp.audio_path, "/cache/abc.wav");
        assert_eq!(resp.duration_ms, 1200);
    }
    #[test]
    fn tts_error_serializes_with_error_field(){
        let err=TtsError::new("synthesis failed".to_string());
        let json=serde_json::to_string(&err).expect("serialize");
        assert!(json.contains("\"error\":\"synthesis failed\""));
    }
    #[test]
    fn tts_error_round_trips(){
        let err=TtsError::new("voice not found".to_string());
        let json=serde_json::to_string(&err).expect("serialize");
        let back: TtsError=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, err);
    }
    #[test]
    fn tts_error_new_stores_message(){
        let err=TtsError::new("oops".to_string());
        assert_eq!(err.error, "oops");
    }
    #[test]
    fn tts_request_supports_empty_text(){
        let request=TtsRequest{
            text: String::new(),
            voice: "en_US".to_string(),
            speed: 1.0,
        };
        let json=serde_json::to_string(&request).expect("serialize");
        let back: TtsRequest=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.text, "");
    }
    #[test]
    fn tts_request_supports_zero_speed(){
        let request=TtsRequest{
            text: "pause".to_string(),
            voice: "en_US".to_string(),
            speed: 0.0,
        };
        let json=serde_json::to_string(&request).expect("serialize");
        let back: TtsRequest=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.speed, 0.0);
    }
    #[test]
    fn tts_response_supports_large_duration(){
        let response=TtsResponse{
            audio_path: "/cache/big.wav".to_string(),
            duration_ms: u32::MAX,
        };
        let json=serde_json::to_string(&response).expect("serialize");
        let back: TtsResponse=serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.duration_ms, u32::MAX);
    }
}
