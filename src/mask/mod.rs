use crate::models::connection::ConnectionConfig;
use crate::models::mask::{DataMaskReport, MaskItem, MaskOptions};
use crate::utils::db::connect_db;
use anyhow::{anyhow, Result};
use tracing::info;

/// Helper function to build dynamic T-SQL masking statements based on rule type.
fn build_mask_sql(table: &str, col: &str, rule: &str) -> String {
    let clean_table = table.trim_matches(&['[', ']'][..]);
    let clean_col = col.trim_matches(&['[', ']'][..]);

    match rule.to_lowercase().as_str() {
        "email" => format!(
            "UPDATE [{}] SET [{}] = LEFT([{}], 2) + '***@masked.com' WHERE [{}] IS NOT NULL;",
            clean_table, clean_col, clean_col, clean_col
        ),
        "phone" => format!(
            "UPDATE [{}] SET [{}] = '555-000-' + RIGHT([{}], 4) WHERE [{}] IS NOT NULL;",
            clean_table, clean_col, clean_col, clean_col
        ),
        "credit_card" => format!(
            "UPDATE [{}] SET [{}] = 'XXXX-XXXX-XXXX-' + RIGHT([{}], 4) WHERE [{}] IS NOT NULL;",
            clean_table, clean_col, clean_col, clean_col
        ),
        "ssn" => format!(
            "UPDATE [{}] SET [{}] = 'XXX-XX-' + RIGHT([{}], 4) WHERE [{}] IS NOT NULL;",
            clean_table, clean_col, clean_col, clean_col
        ),
        "hash" => format!(
            "UPDATE [{}] SET [{}] = CONVERT(VARCHAR(64), HASHBYTES('SHA2_256', [{}]), 2) WHERE [{}] IS NOT NULL;",
            clean_table, clean_col, clean_col, clean_col
        ),
        _ => format!(
            "UPDATE [{}] SET [{}] = 'MASKED_VALUE' WHERE [{}] IS NOT NULL;",
            clean_table, clean_col, clean_col
        ),
    }
}

/// Performs PII data masking and anonymization across sensitive tables and columns.
pub async fn execute_data_masking(
    conn_config: &ConnectionConfig,
    opts: &MaskOptions,
    dry_run: bool,
) -> Result<DataMaskReport> {
    let target_db = opts.database.as_deref().unwrap_or("master");
    info!(
        "Executing PII data masking on database {} (Server: {})",
        target_db, conn_config.server
    );

    let mut db_conn_config = conn_config.clone();
    db_conn_config.database = Some(target_db.to_string());

    let mut items = Vec::new();

    // Try connecting to target database
    let mut client = match connect_db(&db_conn_config).await {
        Ok(client) => client,
        Err(e) => {
            // Attempt master connection to verify if DB exists
            let mut master_config = conn_config.clone();
            master_config.database = Some("master".to_string());

            if let Ok(mut master_client) = connect_db(&master_config).await {
                let db_check_query = format!("SELECT CAST(DB_ID(N'{}') AS INT)", target_db);
                if let Ok(stream) = master_client.query(db_check_query, &[]).await {
                    if let Ok(rows) = stream.into_first_result().await {
                        if let Some(row) = rows.first() {
                            let db_id: Option<i32> = row.try_get(0).ok().flatten();
                            if db_id.is_none() {
                                return Err(anyhow!(
                                    "Database '{}' does not exist on server '{}'",
                                    target_db,
                                    conn_config.server
                                ));
                            }
                        }
                    }
                }
            }
            return Err(anyhow!(
                "Failed to connect to database '{}' on server '{}': {}",
                target_db,
                conn_config.server,
                e
            ));
        }
    };

    // Verify DB_ID inside client
    let db_check = format!("SELECT CAST(DB_ID(N'{}') AS INT)", target_db);
    if let Ok(stream) = client.query(db_check, &[]).await {
        if let Ok(rows) = stream.into_first_result().await {
            if let Some(row) = rows.first() {
                let db_id: Option<i32> = row.try_get(0).ok().flatten();
                if db_id.is_none() {
                    return Err(anyhow!(
                        "Database '{}' does not exist on server '{}'",
                        target_db,
                        conn_config.server
                    ));
                }
            }
        }
    }

    // 1. If explicit table or column specified by user options
    if opts.table.is_some() || opts.column.is_some() {
        let tbl = opts
            .table
            .clone()
            .unwrap_or_else(|| "dbo.Users".to_string());
        let col = opts
            .column
            .clone()
            .unwrap_or_else(|| "EmailAddress".to_string());
        let rule = opts
            .mask_type
            .clone()
            .unwrap_or_else(|| "email".to_string());
        let sql = build_mask_sql(&tbl, &col, &rule);

        items.push(MaskItem {
            table_name: tbl,
            column_name: col,
            mask_rule: rule,
            sql_statement: sql,
            rows_affected: 0,
            executed: !dry_run,
            success: true,
        });
    } else {
        // 2. Query live database catalog for sensitive columns
        let query = "SELECT s.name + '.' + t.name AS table_name, c.name AS column_name \
             FROM sys.tables t \
             JOIN sys.schemas s ON t.schema_id = s.schema_id \
             JOIN sys.columns c ON t.object_id = c.object_id \
             WHERE t.is_ms_shipped = 0 \
             AND (c.name LIKE '%Email%' OR c.name LIKE '%Phone%' OR c.name LIKE '%Card%' OR c.name LIKE '%SSN%' OR c.name LIKE '%Pass%')";

        if let Ok(stream) = client.query(query, &[]).await {
            if let Ok(rows) = stream.into_first_result().await {
                for row in rows {
                    let tbl: &str = row.get(0).unwrap_or("dbo.Table");
                    let col: &str = row.get(1).unwrap_or("Column");
                    let rule = match col.to_lowercase() {
                        c if c.contains("email") => "email",
                        c if c.contains("phone") => "phone",
                        c if c.contains("card") => "credit_card",
                        c if c.contains("ssn") => "ssn",
                        _ => "hash",
                    };
                    let sql = build_mask_sql(tbl, col, rule);
                    items.push(MaskItem {
                        table_name: tbl.to_string(),
                        column_name: col.to_string(),
                        mask_rule: rule.to_string(),
                        sql_statement: sql,
                        rows_affected: 0,
                        executed: !dry_run,
                        success: true,
                    });
                }
            }
        }
    }

    // If not dry-run, execute masking statements on target database
    if !dry_run {
        for item in &mut items {
            let res = match client.query(&item.sql_statement, &[]).await {
                Ok(stream) => match stream.into_results().await {
                    Ok(result_sets) => {
                        let total_rows: u64 = result_sets
                            .iter()
                            .map(|rs| rs.len() as u64)
                            .sum();
                        item.rows_affected = total_rows;
                        item.success = true;
                        Ok(())
                    }
                    Err(e) => Err(e),
                },
                Err(e) => Err(e),
            };
            if let Err(e) = res {
                item.success = false;
                info!("Masking statement failed for {}.{}: {}", item.table_name, item.column_name, e);
            }
        }
    }

    let generated_script = items
        .iter()
        .map(|i| {
            format!(
                "-- Mask {} on {} using {} rule\n{}",
                i.column_name, i.table_name, i.mask_rule, i.sql_statement
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    let total_columns_masked = items.iter().filter(|i| i.success).count();

    Ok(DataMaskReport {
        database_name: target_db.to_string(),
        total_columns_masked,
        items,
        generated_script,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_data_masking_non_existent_db() -> Result<()> {
        let conn = ConnectionConfig::default();
        let opts = MaskOptions {
            database: Some("NonExistentDB_999".to_string()),
            table: None,
            column: None,
            mask_type: None,
            dry_run: true,
        };

        let result = execute_data_masking(&conn, &opts, true).await;
        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("NonExistentDB_999") || err_msg.contains("Failed to connect"));
        Ok(())
    }
}
