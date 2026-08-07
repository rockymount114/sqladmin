use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Action filter for SQL Agent job management.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum JobAction {
    List,
    Failed,
    Disabled,
    History,
    Run,
    Stop,
}

/// Options for SQL Agent job management.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobOptions {
    pub action: JobAction,
    pub job_name: Option<String>,
    pub hours: Option<u32>,
}

/// Details of a SQL Agent job.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobInfo {
    pub job_id: String,
    pub job_name: String,
    pub enabled: bool,
    pub owner: String,
    pub category: String,
    pub last_run_outcome: String,
    pub last_run_time: Option<DateTime<Utc>>,
    pub next_run_time: Option<DateTime<Utc>>,
}

/// Report of SQL Agent job operations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobReport {
    pub instance_name: String,
    pub total_jobs: usize,
    pub failed_jobs: usize,
    pub disabled_jobs: usize,
    pub jobs: Vec<JobInfo>,
    pub message: String,
}
