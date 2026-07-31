use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Detailed database overview in inventory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseInventory {
    pub database_id: u32,
    pub name: String,
    pub state: String,
    pub recovery_model: String,
    pub size_mb: f64,
    pub space_used_mb: f64,
    pub compatibility_level: u32,
    pub collation: String,
    pub user_access: String,
    pub is_read_only: bool,
    pub is_auto_close: bool,
    pub is_auto_shrink: bool,
    pub last_full_backup: Option<DateTime<Utc>>,
    pub last_log_backup: Option<DateTime<Utc>>,
}

/// SQL Server Agent Job overview in inventory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentJobInventory {
    pub job_id: String,
    pub name: String,
    pub enabled: bool,
    pub category: String,
    pub last_run_outcome: String,
    pub last_run_time: Option<DateTime<Utc>>,
}

/// SQL Server Instance Inventory details.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceInventory {
    pub server_name: String,
    pub instance_name: String,
    pub product_version: String,
    pub product_level: String,
    pub edition: String,
    pub host_platform: String,
    pub total_cpu_count: u32,
    pub total_memory_gb: f64,
    pub max_server_memory_mb: u64,
    pub min_server_memory_mb: u64,
    pub alwayson_status: String,
    pub databases: Vec<DatabaseInventory>,
    pub agent_jobs: Vec<AgentJobInventory>,
    pub timestamp: DateTime<Utc>,
}
