use serde::{Deserialize, Serialize};

/// Top SQL wait type performance stat.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaitStatInfo {
    pub wait_type: String,
    pub wait_time_ms: u64,
    pub signal_wait_time_ms: u64,
    pub percentage: f64,
}

/// Top query performance metrics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopQueryInfo {
    pub sql_text: String,
    pub execution_count: u64,
    pub total_cpu_time_ms: u64,
    pub avg_cpu_time_ms: f64,
    pub total_logical_reads: u64,
    pub avg_logical_reads: f64,
}

/// Backup history analysis summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupAnalyzerSummary {
    pub database_name: String,
    pub total_backups: usize,
    pub avg_full_duration_sec: f64,
    pub avg_compression_ratio: f64,
    pub missing_log_backups: bool,
    pub days_since_last_full: f64,
    pub recommendation: String,
}

/// Overall performance and backup analysis report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceAnalysisReport {
    pub instance_name: String,
    pub top_waits: Vec<WaitStatInfo>,
    pub top_cpu_queries: Vec<TopQueryInfo>,
    pub backup_summaries: Vec<BackupAnalyzerSummary>,
}
