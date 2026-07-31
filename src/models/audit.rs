use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Severity level of a security finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AuditSeverity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl fmt::Display for AuditSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AuditSeverity::Info => write!(f, "INFO"),
            AuditSeverity::Low => write!(f, "LOW"),
            AuditSeverity::Medium => write!(f, "MEDIUM"),
            AuditSeverity::High => write!(f, "HIGH"),
            AuditSeverity::Critical => write!(f, "CRITICAL"),
        }
    }
}

/// Security audit check item result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditCheckItem {
    pub check_id: String,
    pub title: String,
    pub severity: AuditSeverity,
    pub passed: bool,
    pub current_setting: String,
    pub description: String,
    pub recommendation: String,
    pub remediation_script: Option<String>,
}

/// Security audit report for SQL Server instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditReport {
    pub instance_name: String,
    pub timestamp: DateTime<Utc>,
    pub security_score: u32,
    pub total_checks: usize,
    pub passed_checks: usize,
    pub failed_checks: usize,
    pub findings: Vec<AuditCheckItem>,
}
