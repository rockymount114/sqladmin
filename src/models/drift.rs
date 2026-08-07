use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Options for schema drift detection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftOptions {
    pub database: Option<String>,
    pub reference_db: Option<String>,
    pub schema_file: Option<PathBuf>,
}

/// Type of schema change detected.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DriftType {
    Added,
    Removed,
    Modified,
}

impl std::fmt::Display for DriftType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DriftType::Added => write!(f, "ADDED"),
            DriftType::Removed => write!(f, "REMOVED"),
            DriftType::Modified => write!(f, "MODIFIED"),
        }
    }
}

/// Individual schema drift item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriftItem {
    pub object_type: String,
    pub object_name: String,
    pub drift_type: DriftType,
    pub details: String,
}

/// Overall report for schema drift comparison.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaDriftReport {
    pub target_database: String,
    pub reference_source: String,
    pub drift_count: usize,
    pub items: Vec<DriftItem>,
}
