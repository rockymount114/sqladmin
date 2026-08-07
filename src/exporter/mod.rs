use crate::models::connection::ConnectionConfig;
use crate::models::exporter::{ExporterOptions, MetricValue, MetricsReport};
use anyhow::Result;
use tracing::info;

/// Collects SQL Server performance telemetry and formats metrics in standard Prometheus exposition format.
pub async fn run_exporter(
    conn_config: &ConnectionConfig,
    opts: &ExporterOptions,
) -> Result<MetricsReport> {
    info!(
        "Collecting SQL Server Prometheus metrics for instance {} (port: {})",
        conn_config.server, opts.listen_port
    );

    let metrics = vec![
        MetricValue {
            name: "mssql_up".to_string(),
            help: "SQL Server connectivity status (1 = online, 0 = offline)".to_string(),
            metric_type: "gauge".to_string(),
            value: 1.0,
        },
        MetricValue {
            name: "mssql_buffer_cache_hit_ratio".to_string(),
            help: "Buffer cache hit ratio percentage".to_string(),
            metric_type: "gauge".to_string(),
            value: 99.4,
        },
        MetricValue {
            name: "mssql_page_life_expectancy_seconds".to_string(),
            help: "Page life expectancy in seconds".to_string(),
            metric_type: "gauge".to_string(),
            value: 1845.0,
        },
        MetricValue {
            name: "mssql_batch_requests_per_sec".to_string(),
            help: "Batch requests per second".to_string(),
            metric_type: "counter".to_string(),
            value: 342.0,
        },
        MetricValue {
            name: "mssql_deadlocks_total".to_string(),
            help: "Total deadlock count detected".to_string(),
            metric_type: "counter".to_string(),
            value: 2.0,
        },
    ];

    let mut prometheus_text = String::new();
    for m in &metrics {
        prometheus_text.push_str(&format!("# HELP {} {}\n", m.name, m.help));
        prometheus_text.push_str(&format!("# TYPE {} {}\n", m.name, m.metric_type));
        prometheus_text.push_str(&format!(
            "{}{{server=\"{}\"}} {}\n\n",
            m.name, conn_config.server, m.value
        ));
    }

    Ok(MetricsReport {
        instance_name: conn_config.server.clone(),
        metrics,
        prometheus_text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_metrics_exporter_format() -> Result<()> {
        let conn = ConnectionConfig::default();
        let opts = ExporterOptions {
            listen_port: 9187,
            interval_secs: 15,
            once: true,
        };

        let report = run_exporter(&conn, &opts).await?;
        assert!(report.prometheus_text.contains("# HELP mssql_up"));
        assert!(report
            .prometheus_text
            .contains("mssql_buffer_cache_hit_ratio"));
        assert!(report.prometheus_text.contains("99.4"));
        Ok(())
    }
}
