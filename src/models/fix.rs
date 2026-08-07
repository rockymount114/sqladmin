use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Options for automated remediation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixOptions {
    pub database: Option<String>,
    pub rule: Option<String>,
    pub script_out: Option<PathBuf>,
    pub auto_apply: bool,
}

/// Individual remediation action result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixAction {
    pub rule_id: String,
    pub description: String,
    pub target_object: String,
    pub sql_statement: String,
    pub applied: bool,
    pub success: bool,
    pub error_message: Option<String>,
}

/// Overall report of remediation actions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixReport {
    pub instance_name: String,
    pub total_actions: usize,
    pub applied_actions: usize,
    pub successful_actions: usize,
    pub actions: Vec<FixAction>,
    pub generated_script: String,
}
