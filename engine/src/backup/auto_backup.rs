//! Automatic database backup (PLAN.md §16; AGENTS.md §5.2).
//!
//! [`AutoBackup`] manages timestamped SQLite database snapshots in a configured
//! directory. Each backup is a byte-for-byte copy of the live database file
//! named `word-memorizer-backup-YYYYMMDD-HHMMSS.db`. [`AutoBackup::create_backup`]
//! performs the copy and stamps `last_backup`; [`AutoBackup::should_backup`]
//! gates the call on a configurable interval. [`AutoBackup::cleanup_old_backups`]
//! trims the directory to the most recent `max_backups` snapshots (oldest first).
use std::path::{Path, PathBuf};
use chrono::NaiveDateTime;
use word_memorizer_core::error::CoreError;
/// File-name prefix shared by every backup snapshot.
const BACKUP_PREFIX: &str="word-memorizer-backup-";
/// File-name extension for backup snapshots.
const BACKUP_EXT: &str=".db";
/// Automatic database backup manager.
///
/// Holds the destination directory, retention limit (`max_backups`), minimum
/// interval between backups (`interval_hours`), and the timestamp of the most
/// recent successful backup. All filesystem operations map failures to
/// [`CoreError::Io`]; a missing source database maps to [`CoreError::NotFound`].
#[derive(Default)]
pub struct AutoBackup{
    backup_dir: PathBuf,
    max_backups: usize,
    interval_hours: u64,
    last_backup: Option<NaiveDateTime>,
}
impl AutoBackup{
    /// Create a new manager writing snapshots to `backup_dir`, retaining at
    /// most `max_backups` files, and requiring `interval_hours` hours between
    /// successive backups.
    pub fn new(backup_dir: PathBuf, max_backups: usize, interval_hours: u64) -> Self{
        AutoBackup{
            backup_dir,
            max_backups,
            interval_hours,
            last_backup: None,
        }
    }
    /// The configured backup destination directory.
    pub fn backup_dir(&self) -> &Path{
        &self.backup_dir
    }
    /// The maximum number of snapshots retained by [`cleanup_old_backups`](Self::cleanup_old_backups).
    pub fn max_backups(&self) -> usize{
        self.max_backups
    }
    /// The minimum number of hours that must elapse between backups.
    pub fn interval_hours(&self) -> u64{
        self.interval_hours
    }
    /// The timestamp of the most recent successful backup, or `None` when no
    /// backup has been taken yet.
    pub fn last_backup(&self) -> Option<NaiveDateTime>{
        self.last_backup
    }
    /// Return `true` when a backup should be taken at `now`.
    ///
    /// Returns `true` if no backup has ever been taken, or if at least
    /// `interval_hours` hours have elapsed since `last_backup`. With
    /// `interval_hours=0` the result is `true` whenever `now>=last_backup`.
    pub fn should_backup(&self, now: NaiveDateTime) -> bool{
        match self.last_backup{
            None=>true,
            Some(last)=>{
                let elapsed=now.signed_duration_since(last);
                let threshold=i64::try_from(self.interval_hours).unwrap_or(i64::MAX);
                elapsed.num_hours()>=threshold
            }
        }
    }
    /// Build the snapshot file name for `now`:
    /// `word-memorizer-backup-YYYYMMDD-HHMMSS.db`.
    pub fn backup_file_name(&self, now: NaiveDateTime) -> String{
        format!("{}{}{}", BACKUP_PREFIX, now.format("%Y%m%d-%H%M%S"), BACKUP_EXT)
    }
    /// Copy `source_db` into the backup directory under the timestamped name
    /// derived from `now`, creating parent directories as needed, then record
    /// `now` as `last_backup`. Returns the destination path.
    ///
    /// Returns [`CoreError::NotFound`] if `source_db` does not exist.
    pub fn create_backup(&mut self, source_db: &Path, now: NaiveDateTime) -> Result<PathBuf, CoreError>{
        if !source_db.exists(){
            return Err(CoreError::NotFound(source_db.display().to_string()));
        }
        let file_name=self.backup_file_name(now);
        let dest=self.backup_dir.join(file_name);
        if let Some(parent)=dest.parent(){
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(source_db, &dest)?;
        self.last_backup=Some(now);
        Ok(dest)
    }
    /// List existing backup snapshots in the backup directory, oldest first.
    ///
    /// Returns an empty `Vec` when the directory does not exist or contains no
    /// matching files. Only entries whose name starts with [`BACKUP_PREFIX`] and
    /// ends with [`BACKUP_EXT`] are returned.
    pub fn list_backups(&self) -> Result<Vec<PathBuf>, CoreError>{
        if !self.backup_dir.exists(){
            return Ok(vec![]);
        }
        let mut backups: Vec<PathBuf>=std::fs::read_dir(&self.backup_dir)?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p|{
                p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.starts_with(BACKUP_PREFIX) && s.ends_with(BACKUP_EXT))
                    .unwrap_or(false)
            })
            .collect();
        backups.sort();
        Ok(backups)
    }
    /// Number of backup snapshots currently in the backup directory.
    pub fn backup_count(&self) -> Result<usize, CoreError>{
        Ok(self.list_backups()?.len())
    }
    /// Remove the oldest snapshots until at most [`max_backups`](Self::max_backups)
    /// remain. Returns the number of files actually removed. No-op when the
    /// count is already within the limit; with `max_backups=0` every existing
    /// snapshot is removed.
    pub fn cleanup_old_backups(&self) -> Result<usize, CoreError>{
        let mut backups=self.list_backups()?;
        if backups.len()<=self.max_backups{
            return Ok(0);
        }
        let to_remove=backups.len().saturating_sub(self.max_backups);
        let mut removed=0;
        for path in backups.drain(..to_remove){
            if std::fs::remove_file(&path).is_ok(){
                removed+=1;
            }
        }
        Ok(removed)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use chrono::NaiveDate;
    use std::fs;
    use tempfile::tempdir;
    fn make_db(dir: &Path, name: &str) -> PathBuf{
        let path=dir.join(name);
        fs::write(&path, b"fake-db-content").expect("write db");
        path
    }
    fn dt(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32) -> NaiveDateTime{
        NaiveDate::from_ymd_opt(y, m, d)
            .expect("valid date")
            .and_hms_opt(h, mi, s)
            .expect("valid time")
    }
    #[test]
    fn new_sets_fields(){
        let dir=PathBuf::from("/tmp/backups");
        let ab=AutoBackup::new(dir.clone(), 5, 24);
        assert_eq!(ab.backup_dir(), dir.as_path());
        assert_eq!(ab.max_backups(), 5);
        assert_eq!(ab.interval_hours(), 24);
        assert!(ab.last_backup().is_none());
    }
    #[test]
    fn default_is_degenerate(){
        let ab=AutoBackup::default();
        assert!(ab.backup_dir().as_os_str().is_empty());
        assert_eq!(ab.max_backups(), 0);
        assert_eq!(ab.interval_hours(), 0);
        assert!(ab.last_backup().is_none());
    }
    #[test]
    fn should_backup_true_when_no_last_backup(){
        let ab=AutoBackup::new(PathBuf::from("/tmp"), 5, 24);
        assert!(ab.should_backup(dt(2024, 1, 1, 0, 0, 0)));
    }
    #[test]
    fn should_backup_true_when_interval_elapsed(){
        let mut ab=AutoBackup::new(PathBuf::from("/tmp"), 5, 24);
        ab.last_backup=Some(dt(2024, 1, 1, 0, 0, 0));
        assert!(ab.should_backup(dt(2024, 1, 2, 0, 0, 0)));
    }
    #[test]
    fn should_backup_false_when_interval_not_elapsed(){
        let mut ab=AutoBackup::new(PathBuf::from("/tmp"), 5, 24);
        ab.last_backup=Some(dt(2024, 1, 1, 0, 0, 0));
        assert!(!ab.should_backup(dt(2024, 1, 1, 12, 0, 0)));
        assert!(!ab.should_backup(dt(2024, 1, 1, 23, 59, 59)));
    }
    #[test]
    fn should_backup_zero_interval_always_true(){
        let mut ab=AutoBackup::new(PathBuf::from("/tmp"), 5, 0);
        ab.last_backup=Some(dt(2024, 1, 1, 0, 0, 0));
        assert!(ab.should_backup(dt(2024, 1, 1, 0, 0, 0)));
        assert!(ab.should_backup(dt(2024, 1, 1, 1, 0, 0)));
    }
    #[test]
    fn backup_file_name_format(){
        let ab=AutoBackup::new(PathBuf::from("/tmp"), 5, 24);
        assert_eq!(
            ab.backup_file_name(dt(2024, 3, 5, 14, 30, 45)),
            "word-memorizer-backup-20240305-143045.db"
        );
    }
    #[test]
    fn create_backup_copies_file_and_updates_last_backup(){
        let tmp=tempdir().expect("tempdir");
        let db=make_db(tmp.path(), "app.db");
        let backup_dir=tmp.path().join("backups");
        let mut ab=AutoBackup::new(backup_dir.clone(), 5, 24);
        let now=dt(2024, 3, 5, 14, 30, 45);
        let dest=ab.create_backup(&db, now).expect("create backup");
        assert_eq!(dest, backup_dir.join("word-memorizer-backup-20240305-143045.db"));
        assert_eq!(ab.last_backup(), Some(now));
        let content=fs::read(&dest).expect("read dest");
        assert_eq!(content, b"fake-db-content");
    }
    #[test]
    fn create_backup_returns_not_found_for_missing_source(){
        let tmp=tempdir().expect("tempdir");
        let backup_dir=tmp.path().join("backups");
        let mut ab=AutoBackup::new(backup_dir, 5, 24);
        let result=ab.create_backup(Path::new("/nonexistent/db.sqlite"), dt(2024, 1, 1, 0, 0, 0));
        assert!(matches!(result, Err(CoreError::NotFound(_))));
    }
    #[test]
    fn create_backup_creates_backup_dir_if_missing(){
        let tmp=tempdir().expect("tempdir");
        let db=make_db(tmp.path(), "app.db");
        let backup_dir=tmp.path().join("nested").join("backups");
        let mut ab=AutoBackup::new(backup_dir.clone(), 5, 24);
        let dest=ab.create_backup(&db, dt(2024, 1, 1, 0, 0, 0)).expect("create backup");
        assert!(dest.exists());
        assert!(backup_dir.exists());
    }
    #[test]
    fn list_backups_empty_dir_returns_empty(){
        let tmp=tempdir().expect("tempdir");
        let backup_dir=tmp.path().join("backups");
        fs::create_dir(&backup_dir).expect("create dir");
        let ab=AutoBackup::new(backup_dir, 5, 24);
        assert!(ab.list_backups().expect("list").is_empty());
    }
    #[test]
    fn list_backups_missing_dir_returns_empty(){
        let tmp=tempdir().expect("tempdir");
        let backup_dir=tmp.path().join("nonexistent");
        let ab=AutoBackup::new(backup_dir, 5, 24);
        assert!(ab.list_backups().expect("list").is_empty());
    }
    #[test]
    fn list_backups_returns_only_db_files(){
        let tmp=tempdir().expect("tempdir");
        let backup_dir=tmp.path().join("backups");
        fs::create_dir(&backup_dir).expect("create dir");
        fs::write(backup_dir.join("word-memorizer-backup-20240101-000000.db"), b"a").expect("write");
        fs::write(backup_dir.join("word-memorizer-backup-20240102-000000.db"), b"b").expect("write");
        fs::write(backup_dir.join("random-file.txt"), b"c").expect("write");
        fs::write(backup_dir.join("not-a-backup.db"), b"d").expect("write");
        let ab=AutoBackup::new(backup_dir, 5, 24);
        let list=ab.list_backups().expect("list");
        assert_eq!(list.len(), 2);
    }
    #[test]
    fn list_backups_returns_sorted_oldest_first(){
        let tmp=tempdir().expect("tempdir");
        let backup_dir=tmp.path().join("backups");
        fs::create_dir(&backup_dir).expect("create dir");
        fs::write(backup_dir.join("word-memorizer-backup-20240305-143045.db"), b"a").expect("write");
        fs::write(backup_dir.join("word-memorizer-backup-20240101-000000.db"), b"b").expect("write");
        fs::write(backup_dir.join("word-memorizer-backup-20240201-120000.db"), b"c").expect("write");
        let ab=AutoBackup::new(backup_dir, 5, 24);
        let list=ab.list_backups().expect("list");
        assert_eq!(list.len(), 3);
        let names: Vec<String>=list.iter()
            .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(String::from))
            .collect();
        assert_eq!(names[0], "word-memorizer-backup-20240101-000000.db");
        assert_eq!(names[1], "word-memorizer-backup-20240201-120000.db");
        assert_eq!(names[2], "word-memorizer-backup-20240305-143045.db");
    }
    #[test]
    fn cleanup_old_backups_removes_excess(){
        let tmp=tempdir().expect("tempdir");
        let backup_dir=tmp.path().join("backups");
        fs::create_dir(&backup_dir).expect("create dir");
        fs::write(backup_dir.join("word-memorizer-backup-20240101-000000.db"), b"a").expect("write");
        fs::write(backup_dir.join("word-memorizer-backup-20240102-000000.db"), b"b").expect("write");
        fs::write(backup_dir.join("word-memorizer-backup-20240103-000000.db"), b"c").expect("write");
        fs::write(backup_dir.join("word-memorizer-backup-20240104-000000.db"), b"d").expect("write");
        fs::write(backup_dir.join("word-memorizer-backup-20240105-000000.db"), b"e").expect("write");
        let ab=AutoBackup::new(backup_dir, 3, 24);
        let removed=ab.cleanup_old_backups().expect("cleanup");
        assert_eq!(removed, 2);
        assert_eq!(ab.backup_count().expect("count"), 3);
    }
    #[test]
    fn cleanup_old_backups_under_max_returns_zero(){
        let tmp=tempdir().expect("tempdir");
        let backup_dir=tmp.path().join("backups");
        fs::create_dir(&backup_dir).expect("create dir");
        fs::write(backup_dir.join("word-memorizer-backup-20240101-000000.db"), b"a").expect("write");
        let ab=AutoBackup::new(backup_dir, 5, 24);
        let removed=ab.cleanup_old_backups().expect("cleanup");
        assert_eq!(removed, 0);
        assert_eq!(ab.backup_count().expect("count"), 1);
    }
    #[test]
    fn cleanup_old_backups_zero_max_removes_all(){
        let tmp=tempdir().expect("tempdir");
        let backup_dir=tmp.path().join("backups");
        fs::create_dir(&backup_dir).expect("create dir");
        fs::write(backup_dir.join("word-memorizer-backup-20240101-000000.db"), b"a").expect("write");
        fs::write(backup_dir.join("word-memorizer-backup-20240102-000000.db"), b"b").expect("write");
        let ab=AutoBackup::new(backup_dir, 0, 24);
        let removed=ab.cleanup_old_backups().expect("cleanup");
        assert_eq!(removed, 2);
        assert_eq!(ab.backup_count().expect("count"), 0);
    }
    #[test]
    fn backup_count_returns_count(){
        let tmp=tempdir().expect("tempdir");
        let backup_dir=tmp.path().join("backups");
        fs::create_dir(&backup_dir).expect("create dir");
        fs::write(backup_dir.join("word-memorizer-backup-20240101-000000.db"), b"a").expect("write");
        fs::write(backup_dir.join("word-memorizer-backup-20240102-000000.db"), b"b").expect("write");
        let ab=AutoBackup::new(backup_dir, 5, 24);
        assert_eq!(ab.backup_count().expect("count"), 2);
    }
    #[test]
    fn backup_count_missing_dir_returns_zero(){
        let tmp=tempdir().expect("tempdir");
        let ab=AutoBackup::new(tmp.path().join("nonexistent"), 5, 24);
        assert_eq!(ab.backup_count().expect("count"), 0);
    }
    #[test]
    fn create_backup_then_cleanup_keeps_latest(){
        let tmp=tempdir().expect("tempdir");
        let db=make_db(tmp.path(), "app.db");
        let backup_dir=tmp.path().join("backups");
        let mut ab=AutoBackup::new(backup_dir.clone(), 2, 24);
        ab.create_backup(&db, dt(2024, 1, 1, 0, 0, 0)).expect("backup1");
        ab.create_backup(&db, dt(2024, 1, 2, 0, 0, 0)).expect("backup2");
        ab.create_backup(&db, dt(2024, 1, 3, 0, 0, 0)).expect("backup3");
        assert_eq!(ab.backup_count().expect("count"), 3);
        let removed=ab.cleanup_old_backups().expect("cleanup");
        assert_eq!(removed, 1);
        let list=ab.list_backups().expect("list");
        assert_eq!(list.len(), 2);
        let names: Vec<String>=list.iter()
            .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(String::from))
            .collect();
        assert_eq!(names[0], "word-memorizer-backup-20240102-000000.db");
        assert_eq!(names[1], "word-memorizer-backup-20240103-000000.db");
    }
}
