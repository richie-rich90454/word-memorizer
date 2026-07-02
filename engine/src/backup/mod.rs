//! Backup implementations (PLAN.md §16; AGENTS.md §5.2).
//!
//! Provides [`AutoBackup`](crate::backup::auto_backup::AutoBackup) for
//! timestamped SQLite database snapshots with retention management. The DI
//! container wires the configured `AutoBackup` and exposes it to the Tauri
//! command layer; plugins may supply alternative backup strategies.
pub mod auto_backup;
pub use auto_backup::*;
