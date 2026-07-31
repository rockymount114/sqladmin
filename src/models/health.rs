use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Status level of a health check item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    Ok,
    Warning,
    Critical,
}

/// Category of health checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthCategory {
    Configuration,
    TempDB,
    Backups,
    Storage,
    Performance,
    Corruption,
}

/// Individual health check metric result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckItem {
    pub category: HealthCategory,
    pub name: String,
    pub status: HealthStatus,
    pub current_value: String,
    pub expected_value: String,
    pub recommendation: String,
    pub score_impact: u32,
}

/// Comprehensive health check report for an instance or database.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthReport {
    pub instance_name: String,
    pub timestamp: DateTime<Utc>,
    pub overall_score: u32,
    pub items: Vec<HealthCheckItem>,
    pub summary_ok: usize,
    pub summary_warning: usize,
    pub summary_critical: usize,
}
