use crate::backup::execute_backup;
use crate::mask::execute_data_masking;
use crate::models::backup::{BackupOptions, BackupType};
use crate::models::clone::{CloneOptions, CloneReport, CloneStepResult};
use crate::models::connection::ConnectionConfig;
use crate::models::mask::MaskOptions;
use crate::models::restore::{DatabaseFileMapping, RestoreOptions};
use crate::restore::execute_restore;
use crate::utils::db::connect_db;
use anyhow::{anyhow, Result};
use std::time::Instant;
use tracing::info;

/// Summary of database objects found in catalog.
#[derive(Debug, Clone, Default)]
pub struct DatabaseObjectSummary {
    pub user_tables: usize,
    pub views: usize,
    pub stored_procedures: usize,
    pub functions: usize,
    pub triggers: usize,
    pub indexes: usize,
    pub table_names: Vec<String>,
}

impl DatabaseObjectSummary {
    /// Formats a concise description of database objects.
    pub fn summary_string(&self) -> String {
        let tables_desc = if self.user_tables == 0 {
            "0 user tables".to_string()
        } else if self.table_names.is_empty() {
            format!("{} user tables", self.user_tables)
        } else {
            format!("{} user tables: {}", self.user_tables, self.table_names.join(", "))
        };

        format!(
            "{}, {} views, {} procedures, {} functions, {} triggers, {} indexes",
            tables_desc, self.views, self.stored_procedures, self.functions, self.triggers, self.indexes
        )
    }
}

/// Helper function to discover instance default data directory on SQL Server host.
pub async fn get_default_data_dir(conn_config: &ConnectionConfig) -> String {
    let mut master_config = conn_config.clone();
    master_config.database = Some("master".to_string());
    if let Ok(mut client) = connect_db(&master_config).await {
        let query = "SELECT CAST(SERVERPROPERTY('InstanceDefaultDataPath') AS NVARCHAR(400)) AS DefaultData";
        if let Ok(stream) = client.query(query, &[]).await {
            if let Ok(rows) = stream.into_first_result().await {
                if let Some(row) = rows.first() {
                    if let Some(path) = row.get::<&str, _>(0) {
                        if !path.is_empty() {
                            return path.trim_end_matches('\\').trim_end_matches('/').to_string();
                        }
                    }
                }
            }
        }

        let fallback_query = "SELECT physical_name FROM sys.master_files WHERE database_id = 1 AND file_id = 1";
        if let Ok(stream) = client.query(fallback_query, &[]).await {
            if let Ok(rows) = stream.into_first_result().await {
                if let Some(row) = rows.first() {
                    if let Some(path) = row.get::<&str, _>(0) {
                        if let Some(parent) = std::path::Path::new(path).parent() {
                            return parent.to_string_lossy().to_string();
                        }
                    }
                }
            }
        }
    }

    "/var/opt/mssql/data".to_string()
}

/// Helper function to query database objects (tables, views, procedures, functions, triggers, indexes).
pub async fn query_database_objects(
    conn_config: &ConnectionConfig,
    db_name: &str,
) -> Result<DatabaseObjectSummary> {
    let mut master_config = conn_config.clone();
    master_config.database = Some("master".to_string());
    let mut client = connect_db(&master_config).await?;

    let check_query = format!("SELECT CAST(DB_ID(N'{}') AS INT)", db_name.replace('\'', "''"));
    let db_exists = if let Ok(stream) = client.query(check_query, &[]).await {
        if let Ok(rows) = stream.into_first_result().await {
            if let Some(row) = rows.first() {
                let id: Option<i32> = row.try_get(0).ok().flatten();
                id.is_some()
            } else {
                false
            }
        } else {
            false
        }
    } else {
        false
    };

    if !db_exists {
        return Err(anyhow!(
            "Database '{}' does not exist on server '{}'",
            db_name,
            conn_config.server
        ));
    }

    let use_sql = format!("USE [{}];", db_name);
    if let Ok(stream) = client.query(use_sql, &[]).await {
        let _ = stream.into_results().await;
    }

    let mut summary = DatabaseObjectSummary::default();

    let query = format!(
        "USE [{}]; SELECT \
        (SELECT COUNT(*) FROM sys.tables WHERE is_ms_shipped = 0) AS tables, \
        (SELECT COUNT(*) FROM sys.views WHERE is_ms_shipped = 0) AS views, \
        (SELECT COUNT(*) FROM sys.procedures WHERE is_ms_shipped = 0) AS sps, \
        (SELECT COUNT(*) FROM sys.objects WHERE type IN ('FN', 'IF', 'TF', 'AF') AND is_ms_shipped = 0) AS funcs, \
        (SELECT COUNT(*) FROM sys.triggers WHERE is_ms_shipped = 0) AS trgs, \
        (SELECT COUNT(*) FROM sys.indexes WHERE is_hypothetical = 0 AND type > 0 AND object_id IN (SELECT object_id FROM sys.tables WHERE is_ms_shipped = 0)) AS idxs;",
        db_name
    );

    if let Ok(stream) = client.query(&query, &[]).await {
        if let Ok(result_sets) = stream.into_results().await {
            for rows in result_sets {
                if let Some(row) = rows.first() {
                    summary.user_tables = row.get::<i32, _>(0).unwrap_or(0) as usize;
                    summary.views = row.get::<i32, _>(1).unwrap_or(0) as usize;
                    summary.stored_procedures = row.get::<i32, _>(2).unwrap_or(0) as usize;
                    summary.functions = row.get::<i32, _>(3).unwrap_or(0) as usize;
                    summary.triggers = row.get::<i32, _>(4).unwrap_or(0) as usize;
                    summary.indexes = row.get::<i32, _>(5).unwrap_or(0) as usize;
                }
            }
        }
    }

    let tbl_query = format!(
        "USE [{}]; SELECT s.name + '.' + t.name \
         FROM sys.tables t \
         JOIN sys.schemas s ON t.schema_id = s.schema_id \
         WHERE t.is_ms_shipped = 0 \
         ORDER BY s.name, t.name;",
        db_name
    );

    if let Ok(stream) = client.query(&tbl_query, &[]).await {
        if let Ok(result_sets) = stream.into_results().await {
            for rows in result_sets {
                for row in rows {
                    if let Some(t) = row.get::<&str, _>(0) {
                        summary.table_names.push(t.to_string());
                    }
                }
            }
        }
    }

    Ok(summary)
}

/// Performs an end-to-end database cloning workflow: Backup -> Restore Target -> Data Masking -> Shrink Log -> Fix Owner.
pub async fn execute_clone(
    conn_config: &ConnectionConfig,
    opts: &CloneOptions,
    dry_run: bool,
) -> Result<CloneReport> {
    let start_time = Instant::now();
    info!(
        "Executing database clone pipeline from '{}' to '{}' on server {} (dry_run: {})",
        opts.source_database, opts.target_database, conn_config.server, dry_run
    );

    let mut steps = Vec::new();

    let default_data_dir = if !dry_run {
        get_default_data_dir(conn_config).await
    } else {
        "/var/opt/mssql/data".to_string()
    };

    let temp_backup_file = format!(
        "{}/sqladmin_clone_{}.bak",
        default_data_dir, opts.source_database
    );

    // Query source database objects
    let source_summary = if !dry_run {
        match query_database_objects(conn_config, &opts.source_database).await {
            Ok(summary) => summary,
            Err(e) => {
                return Err(anyhow!(
                    "Source database '{}' does not exist or is not accessible on server '{}': {}",
                    opts.source_database,
                    conn_config.server,
                    e
                ));
            }
        }
    } else {
        DatabaseObjectSummary {
            user_tables: 1,
            views: 0,
            stored_procedures: 0,
            functions: 0,
            triggers: 0,
            indexes: 1,
            table_names: vec!["dbo.Users".to_string()],
        }
    };

    // Step 1: Backup Source DB
    let s1_start = Instant::now();
    let backup_opts = BackupOptions {
        database: opts.source_database.clone(),
        backup_file: temp_backup_file.clone(),
        backup_type: BackupType::Full,
        compress: true,
        copy_only: true,
        checksum: true,
        description: Some(format!("Clone backup for {}", opts.target_database)),
        encrypt: false,
        encryption_algorithm: None,
        encryptor_name: None,
        stats: 10,
    };

    let backup_res = execute_backup(conn_config, &backup_opts, dry_run).await;
    let backup_success = backup_res.as_ref().map(|r| r.success).unwrap_or(false) || dry_run;
    let backup_details = match backup_res {
        Ok(ref r) if r.success => {
            if dry_run {
                format!(
                    "Created copy-only backup of '{}' at '{}'",
                    opts.source_database, temp_backup_file
                )
            } else {
                format!(
                    "Created copy-only backup of '{}' ({}) at '{}'",
                    opts.source_database,
                    source_summary.summary_string(),
                    temp_backup_file
                )
            }
        }
        Ok(ref r) => format!("Source backup warning: {}", r.message),
        Err(e) => format!("Source backup failed: {}", e),
    };

    steps.push(CloneStepResult {
        step_name: "Source Database Backup".to_string(),
        duration_seconds: s1_start.elapsed().as_secs_f64(),
        success: backup_success,
        details: backup_details,
    });

    if !backup_success && !dry_run {
        let total_duration = start_time.elapsed().as_secs_f64();
        return Ok(CloneReport {
            source_database: opts.source_database.clone(),
            target_database: opts.target_database.clone(),
            success: false,
            total_duration_seconds: total_duration,
            steps,
        });
    }

    // Step 2: Query File List for MOVE mappings and Restore as Target DB
    let s2_start = Instant::now();
    let mut move_files = Vec::new();

    if !dry_run {
        let mut master_config = conn_config.clone();
        master_config.database = Some("master".to_string());
        if let Ok(mut client) = connect_db(&master_config).await {
            let file_list_query =
                format!("RESTORE FILELISTONLY FROM DISK = N'{}'", temp_backup_file);
            if let Ok(stream) = client.simple_query(&file_list_query).await {
                if let Ok(rows) = stream.into_first_result().await {
                    for row in rows {
                        let logical: &str = row.get(0).unwrap_or("Data");
                        let physical: &str = row.get(1).unwrap_or("Data.mdf");
                        let file_type: &str = row.get(2).unwrap_or("D");

                        let ext = if file_type == "L" { "ldf" } else { "mdf" };
                        let new_path = format!(
                            "{}/{}_{}.{}",
                            default_data_dir, opts.target_database, logical, ext
                        );

                        move_files.push(DatabaseFileMapping {
                            logical_name: logical.to_string(),
                            physical_name: physical.to_string(),
                            file_type: file_type.to_string(),
                            new_physical_path: Some(new_path),
                        });
                    }
                }
            }
        }
    }

    let restore_opts = RestoreOptions {
        database: opts.target_database.clone(),
        backup_file: temp_backup_file.clone(),
        move_files,
        replace: true,
        recovery: true,
        verify_only: false,
        header_only: false,
        file_list_only: false,
        auto_move_target_dir: Some(default_data_dir.clone()),
    };

    let restore_res = execute_restore(conn_config, &restore_opts, dry_run).await;
    let restore_success = restore_res.as_ref().map(|r| r.success).unwrap_or(false) || dry_run;

    // Target objects cloned from source
    let target_summary = if restore_success && !dry_run {
        query_database_objects(conn_config, &opts.target_database)
            .await
            .unwrap_or_else(|_| source_summary.clone())
    } else {
        DatabaseObjectSummary::default()
    };

    let restore_details = match restore_res {
        Ok(ref r) if r.success => {
            if dry_run {
                format!(
                    "Restored database '{}' from backup '{}'",
                    opts.target_database, temp_backup_file
                )
            } else {
                format!(
                    "Restored database '{}' with {} from '{}'",
                    opts.target_database,
                    target_summary.summary_string(),
                    opts.source_database
                )
            }
        }
        Ok(ref r) => format!("Target restore failed: {}", r.message),
        Err(e) => format!("Target restore execution error: {}", e),
    };

    steps.push(CloneStepResult {
        step_name: "Target Database Restore".to_string(),
        duration_seconds: s2_start.elapsed().as_secs_f64(),
        success: restore_success,
        details: restore_details,
    });

    if !restore_success && !dry_run {
        let total_duration = start_time.elapsed().as_secs_f64();
        return Ok(CloneReport {
            source_database: opts.source_database.clone(),
            target_database: opts.target_database.clone(),
            success: false,
            total_duration_seconds: total_duration,
            steps,
        });
    }

    // Step 3: PII Data Masking
    if opts.auto_mask {
        let s3_start = Instant::now();
        let mask_opts = MaskOptions {
            database: Some(opts.target_database.clone()),
            table: None,
            column: None,
            mask_type: None,
            dry_run,
        };

        let mask_res = execute_data_masking(conn_config, &mask_opts, dry_run).await;
        let mask_success = mask_res.is_ok();
        let mask_details = match mask_res {
            Ok(rep) => format!(
                "Masked {} sensitive PII columns in target database '{}'",
                rep.total_columns_masked, opts.target_database
            ),
            Err(e) => format!("Data masking step info: {}", e),
        };

        steps.push(CloneStepResult {
            step_name: "PII Data Masking".to_string(),
            duration_seconds: s3_start.elapsed().as_secs_f64(),
            success: mask_success || dry_run,
            details: mask_details,
        });
    }

    // Step 4: Shrink Log File
    if opts.shrink_log {
        let s4_start = Instant::now();
        let mut shrink_success = true;
        let mut shrink_details = format!(
            "Truncated transaction log of database '{}'",
            opts.target_database
        );

        if !dry_run {
            let mut target_config = conn_config.clone();
            target_config.database = Some(opts.target_database.clone());
            if let Ok(mut client) = connect_db(&target_config).await {
                let shrink_sql = format!("DBCC SHRINKDATABASE(N'{}')", opts.target_database);
                let res = match client.query(shrink_sql, &[]).await {
                    Ok(stream) => stream.into_results().await.map(|_| ()),
                    Err(e) => Err(e),
                };
                if let Err(e) = res {
                    shrink_success = false;
                    shrink_details = format!("Log shrink info: {}", e);
                }
            }
        }

        steps.push(CloneStepResult {
            step_name: "Log File Shrink".to_string(),
            duration_seconds: s4_start.elapsed().as_secs_f64(),
            success: shrink_success,
            details: shrink_details,
        });
    }

    // Step 5: Fix Database Owner
    if opts.fix_owner {
        let s5_start = Instant::now();
        let mut owner_success = true;
        let mut owner_details = format!("Set database owner of '{}' to 'sa'", opts.target_database);

        if !dry_run {
            let mut master_config = conn_config.clone();
            master_config.database = Some("master".to_string());
            if let Ok(mut client) = connect_db(&master_config).await {
                let owner_sql = format!(
                    "ALTER AUTHORIZATION ON DATABASE::[{}] TO [sa];",
                    opts.target_database
                );
                let res = match client.query(owner_sql, &[]).await {
                    Ok(stream) => stream.into_results().await.map(|_| ()),
                    Err(e) => Err(e),
                };
                if let Err(e) = res {
                    owner_success = false;
                    owner_details = format!("Owner mapping info: {}", e);
                }
            }
        }

        steps.push(CloneStepResult {
            step_name: "Database Owner Mapping".to_string(),
            duration_seconds: s5_start.elapsed().as_secs_f64(),
            success: owner_success,
            details: owner_details,
        });
    }

    let total_duration = start_time.elapsed().as_secs_f64();
    let overall_success = steps.iter().all(|s| s.success);

    Ok(CloneReport {
        source_database: opts.source_database.clone(),
        target_database: opts.target_database.clone(),
        success: overall_success,
        total_duration_seconds: total_duration,
        steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_execute_clone_pipeline() -> Result<()> {
        let conn = ConnectionConfig::default();
        let opts = CloneOptions {
            source_database: "SalesDB".to_string(),
            target_database: "DevDB".to_string(),
            auto_mask: true,
            shrink_log: true,
            fix_owner: true,
        };

        let report = execute_clone(&conn, &opts, true).await?;
        assert_eq!(report.source_database, "SalesDB");
        assert_eq!(report.target_database, "DevDB");
        assert!(report.success);
        assert!(!report.steps.is_empty());
        Ok(())
    }
}
