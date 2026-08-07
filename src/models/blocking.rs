use serde::{Deserialize, Serialize};

/// Options for blocking and deadlock chain analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockingOptions {
    pub database: Option<String>,
    pub min_duration_sec: u32,
}

/// A session in a blocking tree.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockingItem {
    pub session_id: i16,
    pub blocking_session_id: i16,
    pub is_head_blocker: bool,
    pub database_name: String,
    pub host_name: String,
    pub program_name: String,
    pub login_name: String,
    pub wait_type: String,
    pub wait_duration_ms: i64,
    pub wait_resource: String,
    pub query_text: String,
}

/// Overall report of active blocking chains.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockingChainReport {
    pub instance_name: String,
    pub total_blocked_sessions: usize,
    pub head_blockers_count: usize,
    pub items: Vec<BlockingItem>,
}
