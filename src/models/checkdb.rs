use serde::{Deserialize, Serialize};

/// Options for DBCC CHECKDB integrity checks.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckdbOptions {
    pub database: Option<String>,
    pub all_databases: bool,
    pub physical_only: bool,
    pub no_infomsgs: bool,
    pub tablock: bool,
    pub estimate_only: bool,
    pub sandbox_verify: bool,
}

/// Individual database corruption or integrity check item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorruptionFinding {
    pub database_name: String,
    pub check_type: String,
    pub is_corrupt: bool,
    pub error_count: usize,
    pub details: String,
    pub recommended_repair: String,
}

/// Overall report of CHECKDB execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckdbReport {
    pub instance_name: String,
    pub databases_checked: usize,
    pub databases_clean: usize,
    pub databases_corrupt: usize,
    pub duration_seconds: f64,
    pub findings: Vec<CorruptionFinding>,
}
