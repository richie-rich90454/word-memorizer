//! Piper TTS daemon binary (PLAN.md §3, §10.1).
//!
//! Hosts the out-of-process Piper TTS service. Phase 0/5 ships a stub
//! that initialises the tracing subscriber, exposes the protocol module
//! and exits cleanly so the workspace builds end-to-end. Phase 5 wires
//! in the IPC server, audio cache, and TTS engine (commit 5).
// Temporary: the protocol/wav/cache/engine modules are not yet wired into
// `main`. Removed in commit 5 when the server consumes the request/response
// types directly.
#[allow(dead_code)]
mod cache;
#[allow(dead_code)]
mod engine;
#[allow(dead_code)]
mod protocol;
#[allow(dead_code)]
mod server;
#[allow(dead_code)]
mod wav;
use tracing::info;
use tracing_subscriber::EnvFilter;
fn main(){
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();
    info!("piper-daemon starting (stub)");
    info!("piper-daemon shutting down");
}
