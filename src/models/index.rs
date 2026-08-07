use serde::{Deserialize, Serialize};

/// Options for index and statistics maintenance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexOptions {
    pub database: Option<String>,
    pub table: Option<String>,
    pub reorganize_threshold: f64,
    pub rebuild_threshold: f64,
    pub update_stats: bool,
    pub online: bool,
}

/// Action type for index maintenance.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum IndexActionType {
    Reorganize,
    Rebuild,
    UpdateStats,
}

impl std::fmt::Display for IndexActionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IndexActionType::Reorganize => write!(f, "REORGANIZE"),
            IndexActionType::Rebuild => write!(f, "REBUILD"),
            IndexActionType::UpdateStats => write!(f, "UPDATE STATISTICS"),
        }
    }
}

/// Individual index maintenance item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexItem {
    pub schema_name: String,
    pub table_name: String,
    pub index_name: String,
    pub fragmentation_percent: f64,
    pub page_count: i64,
    pub recommended_action: IndexActionType,
    pub sql_statement: String,
    pub executed: bool,
    pub success: bool,
}

/// Overall report of index maintenance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexMaintenanceReport {
    pub database_name: String,
    pub total_indexes_analyzed: usize,
    pub total_actions_recommended: usize,
    pub items: Vec<IndexItem>,
}
