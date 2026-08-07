use serde::{Deserialize, Serialize};

/// Options for automated database cloning pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloneOptions {
    pub source_database: String,
    pub target_database: String,
    pub auto_mask: bool,
    pub shrink_log: bool,
    pub fix_owner: bool,
}

/// Individual step result in database clone pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloneStepResult {
    pub step_name: String,
    pub duration_seconds: f64,
    pub success: bool,
    pub details: String,
}

/// Overall report of database cloning workflow.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloneReport {
    pub source_database: String,
    pub target_database: String,
    pub success: bool,
    pub total_duration_seconds: f64,
    pub steps: Vec<CloneStepResult>,
}
