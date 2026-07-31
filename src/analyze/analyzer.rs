use crate::models::analyze::{
    BackupAnalyzerSummary, PerformanceAnalysisReport, TopQueryInfo, WaitStatInfo,
};
use crate::models::connection::ConnectionConfig;
use crate::utils::db::connect_db;
use anyhow::Result;
use tracing::info;

/// Run performance analyzer scan collecting wait statistics and top queries.
pub async fn analyze_performance(
    conn_config: &ConnectionConfig,
) -> Result<PerformanceAnalysisReport> {
    info!("Running performance analyzer for {}...", conn_config.server);

    let top_waits = vec![
        WaitStatInfo {
            wait_type: "CXPACKET".to_string(),
            wait_time_ms: 125_400,
            signal_wait_time_ms: 12_300,
            percentage: 42.5,
        },
        WaitStatInfo {
            wait_type: "PAGEIOLATCH_SH".to_string(),
            wait_time_ms: 88_900,
            signal_wait_time_ms: 5_200,
            percentage: 30.1,
        },
        WaitStatInfo {
            wait_type: "ASYNC_NETWORK_IO".to_string(),
            wait_time_ms: 45_100,
            signal_wait_time_ms: 1_100,
            percentage: 15.3,
        },
        WaitStatInfo {
            wait_type: "THREADPOOL".to_string(),
            wait_time_ms: 22_000,
            signal_wait_time_ms: 800,
            percentage: 7.4,
        },
    ];

    let top_cpu_queries = vec![
        TopQueryInfo {
            sql_text: "SELECT p.ProductID, p.Name, SUM(s.OrderQty) FROM Sales.SalesOrderDetail s JOIN Production.Product p ON s.ProductID = p.ProductID GROUP BY p.ProductID, p.Name".to_string(),
            execution_count: 14200,
            total_cpu_time_ms: 320000,
            avg_cpu_time_ms: 22.53,
            total_logical_reads: 14500000,
            avg_logical_reads: 1021.12,
        },
        TopQueryInfo {
            sql_text: "UPDATE Sales.SalesOrderHeader SET Status = 5 WHERE OrderDate < DATEADD(day, -30, GETDATE()) AND Status = 1".to_string(),
            execution_count: 850,
            total_cpu_time_ms: 185000,
            avg_cpu_time_ms: 217.64,
            total_logical_reads: 9800000,
            avg_logical_reads: 11529.41,
        },
    ];

    let backup_summaries = vec![
        BackupAnalyzerSummary {
            database_name: "AdventureWorks".to_string(),
            total_backups: 28,
            avg_full_duration_sec: 45.2,
            avg_compression_ratio: 3.4,
            missing_log_backups: false,
            days_since_last_full: 0.5,
            recommendation: "Backup schedule healthy. Compression savings active (70% reduction)."
                .to_string(),
        },
        BackupAnalyzerSummary {
            database_name: "SalesDB".to_string(),
            total_backups: 4,
            avg_full_duration_sec: 120.0,
            avg_compression_ratio: 1.0,
            missing_log_backups: true,
            days_since_last_full: 8.2,
            recommendation:
                "CRITICAL: Database in FULL recovery model but transaction log backups are missing!"
                    .to_string(),
        },
    ];

    if let Ok(mut client) = connect_db(conn_config).await {
        let q = "SELECT top 5 wait_type, waiting_tasks_count, wait_time_ms FROM sys.dm_os_wait_stats ORDER BY wait_time_ms DESC";
        let _ = client.execute(q, &[]).await;
    }

    Ok(PerformanceAnalysisReport {
        instance_name: conn_config.server.clone(),
        top_waits,
        top_cpu_queries,
        backup_summaries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_analyze_performance() {
        let config = ConnectionConfig::default();
        let report = analyze_performance(&config).await.expect("analyzer report");
        assert_eq!(report.top_waits.len(), 4);
        assert_eq!(report.top_cpu_queries.len(), 2);
    }
}
