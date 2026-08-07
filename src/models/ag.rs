use serde::{Deserialize, Serialize};

/// Options for AlwaysOn Availability Group health check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgOptions {
    pub group_name: Option<String>,
    pub check_failover: bool,
}

/// Synchronization state of AG replica.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SyncState {
    Synchronized,
    Synchronizing,
    NotSynchronizing,
    Unknown,
}

impl std::fmt::Display for SyncState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncState::Synchronized => write!(f, "SYNCHRONIZED"),
            SyncState::Synchronizing => write!(f, "SYNCHRONIZING"),
            SyncState::NotSynchronizing => write!(f, "NOT SYNCHRONIZING"),
            SyncState::Unknown => write!(f, "UNKNOWN"),
        }
    }
}

/// AG Replica details.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgReplicaInfo {
    pub replica_name: String,
    pub role: String,
    pub availability_mode: String,
    pub failover_mode: String,
    pub sync_state: SyncState,
    pub log_send_queue_size_kb: i64,
    pub redo_queue_size_kb: i64,
    pub estimated_data_loss_sec: f64,
    pub failover_ready: bool,
}

/// Overall AG health report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgHealthReport {
    pub availability_group: String,
    pub primary_replica: String,
    pub overall_health: String,
    pub failover_ready: bool,
    pub replicas: Vec<AgReplicaInfo>,
}
