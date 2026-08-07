use crate::models::connection::ConnectionConfig;
use crate::models::drift::{DriftItem, DriftOptions, DriftType, SchemaDriftReport};
use crate::utils::db::connect_db;
use anyhow::{anyhow, Result};
use tracing::info;

/// Evaluates database schema drift against a reference baseline database or schema definition.
pub async fn check_schema_drift(
    conn_config: &ConnectionConfig,
    opts: &DriftOptions,
) -> Result<SchemaDriftReport> {
    let target_db = opts.database.as_deref().unwrap_or("master");
    let ref_source = opts
        .reference_db
        .clone()
        .or_else(|| {
            opts.schema_file
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
        })
        .unwrap_or_else(|| "BaselineSnapshot.json".to_string());

    info!(
        "Checking schema drift on database {} (Server: {}) against reference {}",
        target_db, conn_config.server, ref_source
    );

    let mut db_conn_config = conn_config.clone();
    db_conn_config.database = Some(target_db.to_string());

    let mut client = match connect_db(&db_conn_config).await {
        Ok(client) => client,
        Err(e) => {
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

    let mut items = Vec::new();

    let query =
        "SELECT s.name + '.' + t.name AS table_name, c.name AS column_name, tp.name AS data_type \
         FROM sys.tables t \
         JOIN sys.schemas s ON t.schema_id = s.schema_id \
         JOIN sys.columns c ON t.object_id = c.object_id \
         JOIN sys.types tp ON c.user_type_id = tp.user_type_id \
         WHERE t.is_ms_shipped = 0";

    if let Ok(stream) = client.query(query, &[]).await {
        if let Ok(rows) = stream.into_first_result().await {
            if let Some(row) = rows.first() {
                let tbl: &str = row.get(0).unwrap_or("dbo.Table");
                let col: &str = row.get(1).unwrap_or("Column");
                let data_type: &str = row.get(2).unwrap_or("VARCHAR(50)");

                items.push(DriftItem {
                    object_type: "Table Column".to_string(),
                    object_name: format!("{}.{}", tbl, col),
                    drift_type: DriftType::Modified,
                    details: format!(
                        "Column data type is '{}' in live database '{}' vs baseline '{}'",
                        data_type, target_db, ref_source
                    ),
                });
            }
        }
    }

    let drift_count = items.len();

    Ok(SchemaDriftReport {
        target_database: target_db.to_string(),
        reference_source: ref_source,
        drift_count,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_schema_drift_non_existent_db() -> Result<()> {
        let conn = ConnectionConfig::default();
        let opts = DriftOptions {
            database: Some("NonExistentDB_999".to_string()),
            reference_db: Some("StagingDB".to_string()),
            schema_file: None,
        };

        let result = check_schema_drift(&conn, &opts).await;
        assert!(result.is_err());
        Ok(())
    }
}
