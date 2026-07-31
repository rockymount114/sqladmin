use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Represents a database data/log file path mapping.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseFileMapping {
    pub logical_name: String,
    pub physical_name: String,
    pub file_type: String,
    pub new_physical_path: Option<String>,
}

/// Options for database restore operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreOptions {
    pub database: String,
    pub backup_file: String,
    pub move_files: Vec<DatabaseFileMapping>,
    pub replace: bool,
    pub recovery: bool,
    pub verify_only: bool,
    pub header_only: bool,
    pub file_list_only: bool,
    pub auto_move_target_dir: Option<String>,
}

impl Default for RestoreOptions {
    fn default() -> Self {
        Self {
            database: String::new(),
            backup_file: String::new(),
            move_files: Vec::new(),
            replace: false,
            recovery: true,
            verify_only: false,
            header_only: false,
            file_list_only: false,
            auto_move_target_dir: None,
        }
    }
}

/// Backup header info returned by RESTORE HEADERONLY.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupHeaderInfo {
    pub database_name: String,
    pub backup_type: String,
    pub backup_start_date: String,
    pub backup_finish_date: String,
    pub backup_size: u64,
    pub compressed_backup_size: Option<u64>,
    pub server_name: String,
    pub recovery_model: String,
    pub is_copy_only: bool,
    pub is_encrypted: bool,
}

/// Restore execution result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestoreResult {
    pub success: bool,
    pub database: String,
    pub backup_file: String,
    pub duration_seconds: f64,
    pub timestamp: DateTime<Utc>,
    pub moved_files: Vec<DatabaseFileMapping>,
    pub message: String,
    pub header_info: Option<BackupHeaderInfo>,
}
