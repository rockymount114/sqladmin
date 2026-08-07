use serde::{Deserialize, Serialize};

/// Options for Prometheus metrics exporter.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExporterOptions {
    pub listen_port: u16,
    pub interval_secs: u64,
    pub once: bool,
}

/// A single metric payload item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricValue {
    pub name: String,
    pub help: String,
    pub metric_type: String,
    pub value: f64,
}

/// Complete collection of SQL Server metrics exported.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsReport {
    pub instance_name: String,
    pub metrics: Vec<MetricValue>,
    pub prometheus_text: String,
}
