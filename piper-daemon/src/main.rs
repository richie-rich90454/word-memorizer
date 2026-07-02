//! Piper TTS daemon binary (PLAN.md §3, §10.1).
//!
//! Hosts the out-of-process Piper TTS service. Parses `--socket`,
//! `--voice`, and `--cache-dir` arguments, constructs the appropriate
//! [`TtsEngine`] ([`StubEngine`] by default, [`PiperEngine`] when the
//! `piper` Cargo feature is enabled), and runs the IPC server until
//! Ctrl+C is received.
//!
//! Wire format and protocol are documented in [`protocol`](crate::protocol).
//! The server implementation is in [`server`](crate::server).
mod cache;
mod engine;
mod protocol;
mod server;
mod wav;
use std::path::PathBuf;
use tracing::info;
use tracing::warn;
use tracing_subscriber::EnvFilter;
use crate::engine::TtsEngine;
use crate::server::run;
#[cfg(not(feature="piper"))]
use crate::engine::StubEngine;
#[cfg(feature="piper")]
use crate::engine::PiperEngine;
/// Print usage information to stderr.
fn print_usage(){
    eprintln!("Usage: piper-daemon [OPTIONS]");
    eprintln!();
    eprintln!("Options:");
    eprintln!("  --socket <PATH>     Socket path (Unix socket or Windows named pipe)");
    eprintln!("  --voice <VOICE>     Voice identifier (default: en_US)");
    eprintln!("  --cache-dir <DIR>   Cache directory for synthesised audio");
    eprintln!("  --help              Print this help message");
}
/// Default socket path for the current platform.
///
/// Returns `/tmp/piper-daemon.sock` on Unix and `\\.\pipe\piper-daemon`
/// on Windows.
fn default_socket_path() -> String{
    #[cfg(unix)]
    {
        "/tmp/piper-daemon.sock".to_string()
    }
    #[cfg(windows)]
    {
        "\\\\.\\pipe\\piper-daemon".to_string()
    }
    #[cfg(not(any(unix, windows)))]
    {
        "piper-daemon.sock".to_string()
    }
}
/// Default cache directory for synthesised audio.
///
/// On Windows, uses `%APPDATA%\word-memorizer\tts_cache`. On Unix, uses
/// `$XDG_DATA_HOME/word-memorizer/tts_cache` or
/// `$HOME/.local/share/word-memorizer/tts_cache` as a fallback.
fn default_cache_dir() -> PathBuf{
    #[cfg(windows)]
    {
        if let Ok(appdata)=std::env::var("APPDATA"){
            return PathBuf::from(appdata).join("word-memorizer").join("tts_cache");
        }
        PathBuf::from("word-memorizer").join("tts_cache")
    }
    #[cfg(unix)]
    {
        if let Ok(xdg)=std::env::var("XDG_DATA_HOME"){
            return PathBuf::from(xdg).join("word-memorizer").join("tts_cache");
        }
        if let Ok(home)=std::env::var("HOME"){
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("word-memorizer")
                .join("tts_cache");
        }
        PathBuf::from("word-memorizer").join("tts_cache")
    }
    #[cfg(not(any(unix, windows)))]
    {
        PathBuf::from("word-memorizer").join("tts_cache")
    }
}
/// Parsed command-line arguments.
#[derive(Debug)]
struct Args{
    /// Socket path (Unix socket or Windows named pipe).
    socket: String,
    /// Voice identifier (e.g. `en_US`) or path to voice model (with `piper`).
    voice: String,
    /// Directory for caching synthesised audio files.
    cache_dir: PathBuf,
}
/// Parse command-line arguments from the given iterator of strings.
///
/// Returns [`Args`] with defaults applied for missing values. Returns an
/// error string for invalid input (missing values, unknown arguments).
/// If `--help` is encountered, prints usage and exits the process.
fn parse_args_from<I: Iterator<Item=String>>(mut args: I) -> Result<Args, String>{
    let mut socket: Option<String>=None;
    let mut voice: Option<String>=None;
    let mut cache_dir: Option<PathBuf>=None;
    while let Some(arg)=args.next(){
        match arg.as_str(){
            "--socket" => {
                socket=Some(args.next().ok_or("--socket requires a value")?);
            }
            "--voice" => {
                voice=Some(args.next().ok_or("--voice requires a value")?);
            }
            "--cache-dir" => {
                cache_dir=Some(PathBuf::from(
                    args.next().ok_or("--cache-dir requires a value")?
                ));
            }
            "--help" => {
                print_usage();
                std::process::exit(0);
            }
            _ => {
                return Err(format!("unknown argument: {}", arg));
            }
        }
    }
    Ok(Args{
        socket: socket.unwrap_or_else(default_socket_path),
        voice: voice.unwrap_or_else(|| "en_US".to_string()),
        cache_dir: cache_dir.unwrap_or_else(default_cache_dir),
    })
}
/// Parse command-line arguments from `std::env::args`.
fn parse_args() -> Result<Args, String>{
    parse_args_from(std::env::args().skip(1))
}
/// Construct the TTS engine based on the `piper` Cargo feature.
///
/// When `piper` is enabled, returns a [`PiperEngine`] loaded from
/// `args.voice` (treated as a path to the voice model). Otherwise,
/// returns a [`StubEngine`] that emits silent WAV files.
fn build_engine(args: &Args) -> Box<dyn TtsEngine>{
    #[cfg(feature="piper")]
    {
        let voice_path=PathBuf::from(&args.voice);
        Box::new(PiperEngine::new(voice_path, args.cache_dir.clone()))
    }
    #[cfg(not(feature="piper"))]
    {
        Box::new(StubEngine::new(args.cache_dir.clone()))
    }
}
#[tokio::main]
async fn main(){
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    let args=match parse_args(){
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {}", e);
            print_usage();
            std::process::exit(1);
        }
    };
    info!(socket=%args.socket, voice=%args.voice, cache_dir=%args.cache_dir.display(), "piper-daemon starting");
    if let Err(e)=std::fs::create_dir_all(&args.cache_dir){
        eprintln!("error: failed to create cache directory {}: {}", args.cache_dir.display(), e);
        std::process::exit(1);
    }
    let engine: Box<dyn TtsEngine>=build_engine(&args);
    info!("piper-daemon ready, press Ctrl+C to shut down");
    match run(&args.socket, engine).await{
        Ok(()) => {
            info!("piper-daemon shut down cleanly");
        }
        Err(e) => {
            warn!("piper-daemon exited with error: {}", e);
            std::process::exit(1);
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn default_socket_path_is_non_empty(){
        let path=default_socket_path();
        assert!(!path.is_empty());
    }
    #[test]
    fn default_cache_dir_ends_with_tts_cache(){
        let dir=default_cache_dir();
        assert!(dir.ends_with("tts_cache"));
    }
    #[test]
    fn parse_args_from_returns_defaults_when_empty(){
        let args=parse_args_from(std::iter::empty()).expect("parse");
        assert_eq!(args.socket, default_socket_path());
        assert_eq!(args.voice, "en_US");
        assert!(args.cache_dir.ends_with("tts_cache"));
    }
    #[test]
    fn parse_args_from_parses_socket(){
        let input: Vec<String>=vec!["--socket".to_string(), "/tmp/test.sock".to_string()];
        let args=parse_args_from(input.into_iter()).expect("parse");
        assert_eq!(args.socket, "/tmp/test.sock");
    }
    #[test]
    fn parse_args_from_parses_voice(){
        let input: Vec<String>=vec!["--voice".to_string(), "en_GB".to_string()];
        let args=parse_args_from(input.into_iter()).expect("parse");
        assert_eq!(args.voice, "en_GB");
    }
    #[test]
    fn parse_args_from_parses_cache_dir(){
        let input: Vec<String>=vec!["--cache-dir".to_string(), "/tmp/cache".to_string()];
        let args=parse_args_from(input.into_iter()).expect("parse");
        assert_eq!(args.cache_dir, PathBuf::from("/tmp/cache"));
    }
    #[test]
    fn parse_args_from_parses_all_args(){
        let input: Vec<String>=vec![
            "--socket".to_string(),
            "/tmp/test.sock".to_string(),
            "--voice".to_string(),
            "en_GB".to_string(),
            "--cache-dir".to_string(),
            "/tmp/cache".to_string(),
        ];
        let args=parse_args_from(input.into_iter()).expect("parse");
        assert_eq!(args.socket, "/tmp/test.sock");
        assert_eq!(args.voice, "en_GB");
        assert_eq!(args.cache_dir, PathBuf::from("/tmp/cache"));
    }
    #[test]
    fn parse_args_from_returns_error_for_unknown_arg(){
        let input: Vec<String>=vec!["--unknown".to_string()];
        let result=parse_args_from(input.into_iter());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unknown argument"));
    }
    #[test]
    fn parse_args_from_returns_error_for_missing_socket_value(){
        let input: Vec<String>=vec!["--socket".to_string()];
        let result=parse_args_from(input.into_iter());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("--socket requires a value"));
    }
    #[test]
    fn parse_args_from_returns_error_for_missing_voice_value(){
        let input: Vec<String>=vec!["--voice".to_string()];
        let result=parse_args_from(input.into_iter());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("--voice requires a value"));
    }
    #[test]
    fn parse_args_from_returns_error_for_missing_cache_dir_value(){
        let input: Vec<String>=vec!["--cache-dir".to_string()];
        let result=parse_args_from(input.into_iter());
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("--cache-dir requires a value"));
    }
    #[cfg(not(feature="piper"))]
    #[test]
    fn build_engine_returns_working_stub_engine(){
        let dir=tempfile::tempdir().expect("tempdir");
        let args=Args{
            socket: default_socket_path(),
            voice: "en_US".to_string(),
            cache_dir: dir.path().to_path_buf(),
        };
        let engine=build_engine(&args);
        let result=engine.synthesize("hello", "en_US", 1.0);
        assert!(result.is_ok());
    }
    #[cfg(feature="piper")]
    #[test]
    fn build_engine_returns_piper_engine(){
        let dir=tempfile::tempdir().expect("tempdir");
        let voice=dir.path().join("voice.onnx");
        let args=Args{
            socket: default_socket_path(),
            voice: voice.to_string_lossy().to_string(),
            cache_dir: dir.path().join("cache"),
        };
        let engine=build_engine(&args);
        let result=engine.synthesize("hello", "en_US", 1.0);
        assert!(result.is_err());
    }
}
