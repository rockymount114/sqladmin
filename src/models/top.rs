use serde::{Deserialize, Serialize};

/// Options for live session monitoring (DBA top/htop tool).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopOptions {
    pub watch: bool,
    pub interval_secs: u64,
    pub limit: usize,
}

/// Active session resource usage info.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub session_id: i16,
    pub cpu_time_ms: i64,
    pub logical_reads: i64,
    pub writes: i64,
    pub memory_mb: f64,
    pub elapsed_time_ms: i64,
    pub status: String,
    pub database_name: String,
    pub host_name: String,
    pub program_name: String,
    pub login_name: String,
    pub wait_type: String,
    pub query_text: String,
}

/// Overall report of active sessions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopReport {
    pub instance_name: String,
    pub total_active_sessions: usize,
    pub total_idle_sessions: usize,
    pub sessions: Vec<SessionInfo>,
}
