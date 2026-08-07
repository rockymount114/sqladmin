use serde::{Deserialize, Serialize};

/// Options for PII data masking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskOptions {
    pub database: Option<String>,
    pub table: Option<String>,
    pub column: Option<String>,
    pub mask_type: Option<String>,
    pub dry_run: bool,
}

/// Result of masking a column/table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskItem {
    pub table_name: String,
    pub column_name: String,
    pub mask_rule: String,
    pub sql_statement: String,
    pub rows_affected: u64,
    pub executed: bool,
    pub success: bool,
}

/// Overall data masking execution report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataMaskReport {
    pub database_name: String,
    pub total_columns_masked: usize,
    pub items: Vec<MaskItem>,
    pub generated_script: String,
}
