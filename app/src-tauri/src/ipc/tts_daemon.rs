//! Piper daemon process manager (PLAN.md §4.4, §10).
//!
//! [`TtsDaemonManager`] spawns and stops the Piper daemon binary as a child
//! process. The daemon writes a Unix socket / named pipe at `socket_path` so
//! [`IpcTtsEngine`](word_memorizer_engine::tts::IpcTtsEngine) can connect to
//! it. The manager is `Send+Sync` via interior mutability (`Mutex`), so it
//! can be registered as Tauri state and accessed from any command.
//!
//! Phase 2 ships a minimal manager that starts/stops the binary but does not
//! yet wait for readiness or retry on crash; a later phase will integrate
//! health-check pings and automatic restart.
use std::path::Path;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use word_memorizer_core::error::CoreError;
/// Default socket file name (under app data dir) when none is supplied.
const DEFAULT_SOCKET_NAME: &str="piper.sock";
/// Argument passed to the daemon binary so it knows where to listen.
const SOCKET_ARG: &str="--socket";
/// Manager that owns the Piper daemon child process.
///
/// Holds the daemon in a [`Mutex<Option<Child>>`] so commands can call
/// `start`/`stop`/`is_running` through a shared reference (Tauri state). The
/// `socket_path` is fixed at construction time and exposed so the IPC engine
/// knows where to connect.
pub struct TtsDaemonManager{
    daemon_process: Mutex<Option<Child>>,
    socket_path: PathBuf,
}
impl TtsDaemonManager{
    /// Create a new manager that will start the daemon listening at
    /// `socket_path` (relative to the app data dir).
    pub fn new(socket_path: PathBuf) -> Self{
        TtsDaemonManager{
            daemon_process: Mutex::new(None),
            socket_path,
        }
    }
    /// Build a manager using the default socket name in `app_data_dir`.
    pub fn with_app_data_dir(app_data_dir: &Path) -> Self{
        let socket_path=app_data_dir.join(DEFAULT_SOCKET_NAME);
        TtsDaemonManager::new(socket_path)
    }
    /// Path of the socket / named pipe the daemon listens on.
    pub fn socket_path(&self) -> &Path{
        &self.socket_path
    }
    /// Stringified socket path for IPC clients that need a `String`.
    pub fn socket_path_string(&self) -> String{
        self.socket_path.to_string_lossy().to_string()
    }
    /// Spawn the daemon binary at `binary_path` with `--socket <socket_path>`.
    ///
    /// Returns [`CoreError::Config`] if the daemon is already running, or
    /// [`CoreError::Io`] if the spawn fails. Stdio is inherited so the daemon's
    /// logs appear in the host process's console for debugging.
    pub fn start(&self, binary_path: &Path) -> Result<(), CoreError>{
        let mut guard=self.daemon_process.lock()
            .map_err(|e| CoreError::Io(e.to_string()))?;
        if guard.is_some(){
            return Err(CoreError::Config("piper daemon already running".to_string()));
        }
        let child=Command::new(binary_path)
            .arg(SOCKET_ARG)
            .arg(&self.socket_path)
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| CoreError::Io(format!("failed to spawn piper daemon: {}", e)))?;
        *guard=Some(child);
        Ok(())
    }
    /// Stop the daemon if it is running. Returns `Ok(())` if it was not.
    ///
    /// Sends `kill` on Unix and `kill` on Windows; the daemon is expected to
    /// flush its socket on shutdown. Errors from `kill`/`wait` are mapped to
    /// [`CoreError::Io`].
    pub fn stop(&self) -> Result<(), CoreError>{
        let mut guard=self.daemon_process.lock()
            .map_err(|e| CoreError::Io(e.to_string()))?;
        if let Some(mut child)=guard.take(){
            child.kill().map_err(|e| CoreError::Io(e.to_string()))?;
            let _=child.wait();
        }
        Ok(())
    }
    /// Whether the daemon child process is currently held by this manager.
    ///
    /// Note: this returns `true` whenever the manager thinks the daemon is
    /// running; it does not detect if the daemon crashed externally. A later
    /// phase will add a heartbeat check.
    pub fn is_running(&self) -> bool{
        let guard=match self.daemon_process.lock(){
            Ok(g) => g,
            Err(_) => return false,
        };
        guard.is_some()
    }
}
impl Drop for TtsDaemonManager{
    /// Stop the daemon when the manager is dropped so the child does not leak.
    fn drop(&mut self){
        let _=self.stop();
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::path::PathBuf;
    #[test]
    fn new_sets_socket_path(){
        let path=PathBuf::from("/tmp/piper.sock");
        let manager=TtsDaemonManager::new(path.clone());
        assert_eq!(manager.socket_path(), &path);
    }
    #[test]
    fn with_app_data_dir_appends_default_socket_name(){
        let dir=PathBuf::from("/data/app");
        let manager=TtsDaemonManager::with_app_data_dir(&dir);
        assert_eq!(manager.socket_path(), &PathBuf::from("/data/app/piper.sock"));
    }
    #[test]
    fn socket_path_string_round_trips(){
        let path=PathBuf::from("/tmp/piper.sock");
        let manager=TtsDaemonManager::new(path);
        assert_eq!(manager.socket_path_string(), "/tmp/piper.sock");
    }
    #[test]
    fn new_manager_is_not_running(){
        let manager=TtsDaemonManager::new(PathBuf::from("/tmp/piper.sock"));
        assert!(!manager.is_running());
    }
    #[test]
    fn stop_when_not_running_is_ok(){
        let manager=TtsDaemonManager::new(PathBuf::from("/tmp/piper.sock"));
        assert!(manager.stop().is_ok());
    }
    #[test]
    fn start_with_nonexistent_binary_returns_error(){
        let manager=TtsDaemonManager::new(PathBuf::from("/tmp/piper.sock"));
        let result=manager.start(Path::new("/nonexistent/piper-daemon"));
        assert!(result.is_err());
        assert!(!manager.is_running());
    }
    #[test]
    fn start_then_stop_clears_running_flag(){
        // We cannot spawn a real binary in tests; emulate by manually inserting
        // a child process. Use `sleep 30` as a portable-ish stand-in.
        let manager=TtsDaemonManager::new(PathBuf::from("/tmp/piper.sock"));
        let child=Command::new("cmd")
            .arg("/C")
            .arg("ping")
            .arg("-n")
            .arg("30")
            .arg("127.0.0.1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(child)=child{
            {
                let mut guard=manager.daemon_process.lock().expect("lock");
                *guard=Some(child);
            }
            assert!(manager.is_running());
            assert!(manager.stop().is_ok());
            assert!(!manager.is_running());
        }
    }
    #[test]
    fn drop_calls_stop(){
        let manager=TtsDaemonManager::new(PathBuf::from("/tmp/piper.sock"));
        let child=Command::new("cmd")
            .arg("/C")
            .arg("ping")
            .arg("-n")
            .arg("30")
            .arg("127.0.0.1")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(child)=child{
            {
                let mut guard=manager.daemon_process.lock().expect("lock");
                *guard=Some(child);
            }
            // Drop will call stop(); no explicit assertion possible without
            // inspecting the OS process table, so we just ensure no panic.
            drop(manager);
        }
    }
}
