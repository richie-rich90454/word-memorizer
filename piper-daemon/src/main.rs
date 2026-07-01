//! Piper TTS daemon binary (Phase 0 stub).
//!
//! This binary will eventually host the out-of-process Piper TTS service
//! described in PLAN.md §3 ("piper-daemon/ – separate TTS daemon binary").
//! Phase 0 ships only a compilable stub that initialises the tracing
//! subscriber, logs a startup message, and exits cleanly so the workspace
//! builds end-to-end.
use tracing::info;
use tracing_subscriber::EnvFilter;
fn main(){
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    info!("piper-daemon starting (stub)");
    info!("piper-daemon shutting down");
}
