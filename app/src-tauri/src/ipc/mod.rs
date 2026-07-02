//! IPC daemon management (PLAN.md §4.4, §10).
//!
//! [`TtsDaemonManager`] owns the Piper daemon process and exposes start/stop
//! lifecycle hooks. The daemon is a separate binary (`piper-daemon`) that
//! listens on a Unix socket or Windows named pipe and serves speech synthesis
//! requests from [`IpcTtsEngine`](word_memorizer_engine::tts::IpcTtsEngine).
pub mod tts_daemon;
pub use tts_daemon::*;
