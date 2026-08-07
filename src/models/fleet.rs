use serde::{Deserialize, Serialize};

/// Options for concurrent multi-instance fleet execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetOptions {
    pub command_name: String,
    pub profiles: Vec<String>,
    pub max_concurrency: usize,
}

/// Execution status of a command on a single server instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceResult {
    pub profile_name: String,
    pub server_name: String,
    pub success: bool,
    pub duration_seconds: f64,
    pub summary: String,
}

/// Overall multi-instance fleet execution report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetReport {
    pub command_executed: String,
    pub total_servers: usize,
    pub successful_servers: usize,
    pub failed_servers: usize,
    pub duration_seconds: f64,
    pub instances: Vec<InstanceResult>,
}
