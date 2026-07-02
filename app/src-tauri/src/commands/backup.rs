//! Backup and restore Tauri commands (PLAN.md §5.2, §16).
//!
//! [`BackupManager`] owns the database file path and backup directory. It
//! creates timestamped SQLite snapshots, lists existing backups, and
//! restores from a given file path. The manager is wired as Tauri state in
//! `lib.rs` during `setup`.
use std::path::PathBuf;
/// Backup file metadata returned by [`list_backups`].
#[derive(serde::Serialize)]
pub struct BackupInfo{
    pub file_name: String,
    pub file_path: String,
    pub size_bytes: u64,
}
/// Manages SQLite database snapshots for backup and restore.
///
/// Holds the live database path and the backup destination directory. All
/// operations are synchronous file copies; a later phase may integrate with
/// the engine's [`AutoBackup`](word_memorizer_engine::backup::AutoBackup)
/// for retention management.
pub struct BackupManager{
    db_path: PathBuf,
    backup_dir: PathBuf,
}
impl BackupManager{
    /// Create a new manager pointing at `db_path` with `backup_dir` as the
    /// snapshot destination.
    pub fn new(db_path: PathBuf, backup_dir: PathBuf) -> Self{
        BackupManager{ db_path, backup_dir }
    }
    /// The configured database file path.
    pub fn db_path(&self) -> &PathBuf{
        &self.db_path
    }
    /// The configured backup directory.
    pub fn backup_dir(&self) -> &PathBuf{
        &self.backup_dir
    }
    /// Create a timestamped backup of the database file.
    ///
    /// Returns the path of the newly created backup file.
    pub fn create_backup(&self) -> Result<String, String>{
        std::fs::create_dir_all(&self.backup_dir).map_err(|e| e.to_string())?;
        let timestamp=chrono::Utc::now().format("%Y%m%d-%H%M%S").to_string();
        let backup_file=self.backup_dir.join(format!("word-memorizer-backup-{}.db", timestamp));
        std::fs::copy(&self.db_path, &backup_file).map_err(|e| e.to_string())?;
        Ok(backup_file.to_string_lossy().to_string())
    }
    /// List all backup files in the backup directory.
    pub fn list_backups(&self) -> Result<Vec<BackupInfo>, String>{
        if !self.backup_dir.exists(){
            return Ok(Vec::new());
        }
        let mut backups=Vec::new();
        for entry in std::fs::read_dir(&self.backup_dir).map_err(|e| e.to_string())?{
            let entry=entry.map_err(|e| e.to_string())?;
            let path=entry.path();
            if let Some(name)=path.file_name().and_then(|n| n.to_str()){
                if name.starts_with("word-memorizer-backup-") && name.ends_with(".db"){
                    let metadata=std::fs::metadata(&path).map_err(|e| e.to_string())?;
                    backups.push(BackupInfo{
                        file_name: name.to_string(),
                        file_path: path.to_string_lossy().to_string(),
                        size_bytes: metadata.len(),
                    });
                }
            }
        }
        Ok(backups)
    }
    /// Restore the database from `file_path`.
    pub fn restore_backup(&self, file_path: &str) -> Result<(), String>{
        let source=PathBuf::from(file_path);
        if !source.exists(){
            return Err(format!("backup file not found: {}", file_path));
        }
        std::fs::copy(&source, &self.db_path).map_err(|e| e.to_string())?;
        Ok(())
    }
}
/// Create a timestamped database backup. Returns the backup file path.
#[tauri::command]
pub async fn create_backup(
    manager: tauri::State<'_, BackupManager>,
) -> Result<String, String>{
    manager.create_backup()
}
/// List all available backups in the backup directory.
#[tauri::command]
pub async fn list_backups(
    manager: tauri::State<'_, BackupManager>,
) -> Result<Vec<BackupInfo>, String>{
    manager.list_backups()
}
/// Restore the database from a backup file.
#[tauri::command]
pub async fn restore_backup(
    file_path: String,
    manager: tauri::State<'_, BackupManager>,
) -> Result<(), String>{
    manager.restore_backup(&file_path)
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::path::PathBuf;
    #[test]
    fn backup_manager_new_sets_paths(){
        let mgr=BackupManager::new(PathBuf::from("/data/app.db"), PathBuf::from("/data/backups"));
        assert_eq!(mgr.db_path(), &PathBuf::from("/data/app.db"));
        assert_eq!(mgr.backup_dir(), &PathBuf::from("/data/backups"));
    }
    #[test]
    fn backup_info_serializes(){
        let info=BackupInfo{
            file_name: "word-memorizer-backup-20240101-120000.db".to_string(),
            file_path: "/backups/word-memorizer-backup-20240101-120000.db".to_string(),
            size_bytes: 4096,
        };
        let json=serde_json::to_string(&info).expect("serialize");
        assert!(json.contains("word-memorizer-backup-20240101-120000.db"));
        assert!(json.contains("4096"));
    }
    #[test]
    fn list_backups_empty_dir_returns_empty(){
        let tmp=tempfile::tempdir().expect("tempdir");
        let mgr=BackupManager::new(PathBuf::from("/nonexistent/app.db"), tmp.path().to_path_buf());
        let result=mgr.list_backups();
        assert!(result.is_ok());
        assert!(result.unwrap().is_empty());
    }
    #[test]
    fn restore_backup_nonexistent_file_returns_err(){
        let tmp=tempfile::tempdir().expect("tempdir");
        let mgr=BackupManager::new(
            tmp.path().join("app.db"),
            tmp.path().join("backups"),
        );
        let result=mgr.restore_backup("/nonexistent/backup.db");
        assert!(result.is_err());
    }
}
