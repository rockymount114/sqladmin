use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Backup type enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackupType {
    Full,
    Differential,
    Log,
}

impl fmt::Display for BackupType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BackupType::Full => write!(f, "FULL"),
            BackupType::Differential => write!(f, "DIFFERENTIAL"),
            BackupType::Log => write!(f, "LOG"),
        }
    }
}

/// Backup execution options.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupOptions {
    pub database: String,
    pub backup_file: String,
    pub backup_type: BackupType,
    pub compress: bool,
    pub copy_only: bool,
    pub checksum: bool,
    pub description: Option<String>,
    pub encrypt: bool,
    pub encryption_algorithm: Option<String>,
    pub encryptor_name: Option<String>,
    pub stats: usize,
}

impl Default for BackupOptions {
    fn default() -> Self {
        Self {
            database: String::new(),
            backup_file: String::new(),
            backup_type: BackupType::Full,
            compress: true,
            copy_only: false,
            checksum: true,
            description: None,
            encrypt: false,
            encryption_algorithm: None,
            encryptor_name: None,
            stats: 10,
        }
    }
}

/// Backup operation execution result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupResult {
    pub success: bool,
    pub database: String,
    pub backup_file: String,
    pub backup_type: BackupType,
    pub duration_seconds: f64,
    pub backup_size_bytes: u64,
    pub compressed_size_bytes: Option<u64>,
    pub lsn_start: Option<String>,
    pub lsn_end: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub message: String,
}
