use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Options for running a workflow sequence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowOptions {
    pub name: String,
    pub file: Option<PathBuf>,
}

/// Result of an individual step within a workflow.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    pub step_number: usize,
    pub step_name: String,
    pub duration_seconds: f64,
    pub success: bool,
    pub details: String,
}

/// Overall report of workflow execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowReport {
    pub workflow_name: String,
    pub total_steps: usize,
    pub passed_steps: usize,
    pub total_duration_seconds: f64,
    pub success: bool,
    pub steps: Vec<StepResult>,
}
