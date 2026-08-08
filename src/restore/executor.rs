use crate::models::connection::ConnectionConfig;
use crate::models::restore::{
    BackupHeaderInfo, DatabaseFileMapping, RestoreOptions, RestoreResult,
};
use crate::utils::db::connect_db;
use anyhow::Result;
use chrono::Utc;
use std::path::Path;
use std::time::Instant;
use tracing::info;

/// Build T-SQL query string for database restore.
pub fn build_restore_query(opts: &RestoreOptions) -> String {
    if opts.verify_only {
        return format!("RESTORE VERIFYONLY FROM DISK = N'{}'", opts.backup_file);
    }
    if opts.header_only {
        return format!("RESTORE HEADERONLY FROM DISK = N'{}'", opts.backup_file);
    }
    if opts.file_list_only {
        return format!("RESTORE FILELISTONLY FROM DISK = N'{}'", opts.backup_file);
    }

    let mut restore_stmt = vec![format!(
        "RESTORE DATABASE [{}] FROM DISK = N'{}'",
        opts.database, opts.backup_file
    )];
    let mut with_clauses = Vec::new();

    if opts.replace {
        with_clauses.push("REPLACE".to_string());
    }

    if opts.recovery {
        with_clauses.push("RECOVERY".to_string());
    } else {
        with_clauses.push("NORECOVERY".to_string());
    }

    for mapping in &opts.move_files {
        let dest = mapping
            .new_physical_path
            .clone()
            .unwrap_or_else(|| mapping.physical_name.clone());
        with_clauses.push(format!("MOVE N'{}' TO N'{}'", mapping.logical_name, dest));
    }

    if !with_clauses.is_empty() {
        restore_stmt.push(format!("WITH {}", with_clauses.join(", ")));
    }

    restore_stmt.join(" ")
}

/// Execute database restore operation.
pub async fn execute_restore(
    conn_config: &ConnectionConfig,
    opts: &RestoreOptions,
    dry_run: bool,
) -> Result<RestoreResult> {
    let restore_query = build_restore_query(opts);
    info!("Restore T-SQL Query: {}", restore_query);

    let start_time = Instant::now();
    let timestamp = Utc::now();

    if dry_run {
        info!("Dry-run mode active for restore.");
        let mut sample_header = None;
        if opts.header_only {
            sample_header = Some(BackupHeaderInfo {
                database_name: opts.database.clone(),
                backup_type: "Full".to_string(),
                backup_start_date: "2026-07-30 02:00:00".to_string(),
                backup_finish_date: "2026-07-30 02:05:30".to_string(),
                backup_size: 104_857_600,
                compressed_backup_size: Some(31_457_280),
                server_name: conn_config.server.clone(),
                recovery_model: "FULL".to_string(),
                is_copy_only: false,
                is_encrypted: false,
            });
        }

        let moved_files = if opts.move_files.is_empty() {
            vec![
                DatabaseFileMapping {
                    logical_name: format!("{}_Data", opts.database),
                    physical_name: format!("C:\\SQLData\\{}.mdf", opts.database),
                    file_type: "D".to_string(),
                    new_physical_path: opts.auto_move_target_dir.as_ref().map(|d| {
                        Path::new(d)
                            .join(format!("{}.mdf", opts.database))
                            .to_string_lossy()
                            .to_string()
                    }),
                },
                DatabaseFileMapping {
                    logical_name: format!("{}_Log", opts.database),
                    physical_name: format!("C:\\SQLLog\\{}_log.ldf", opts.database),
                    file_type: "L".to_string(),
                    new_physical_path: opts.auto_move_target_dir.as_ref().map(|d| {
                        Path::new(d)
                            .join(format!("{}_log.ldf", opts.database))
                            .to_string_lossy()
                            .to_string()
                    }),
                },
            ]
        } else {
            opts.move_files.clone()
        };

        return Ok(RestoreResult {
            success: true,
            database: opts.database.clone(),
            backup_file: opts.backup_file.clone(),
            duration_seconds: 0.05,
            timestamp,
            moved_files,
            message: format!("[DRY-RUN] T-SQL generated: {}", restore_query),
            header_info: sample_header,
        });
    }

    match connect_db(conn_config).await {
        Ok(mut client) => {
            if opts.verify_only || opts.header_only || opts.file_list_only {
                let res = match client.simple_query(&restore_query).await {
                    Ok(stream) => stream.into_first_result().await.map(|_| ()),
                    Err(e) => Err(e),
                };
                let elapsed = start_time.elapsed().as_secs_f64();
                return match res {
                    Ok(_) => Ok(RestoreResult {
                        success: true,
                        database: opts.database.clone(),
                        backup_file: opts.backup_file.clone(),
                        duration_seconds: elapsed,
                        timestamp,
                        moved_files: opts.move_files.clone(),
                        message: "Restore command executed successfully.".to_string(),
                        header_info: None,
                    }),
                    Err(err) => Ok(RestoreResult {
                        success: false,
                        database: opts.database.clone(),
                        backup_file: opts.backup_file.clone(),
                        duration_seconds: elapsed,
                        timestamp,
                        moved_files: opts.move_files.clone(),
                        message: format!("Restore execution error: {}", err),
                        header_info: None,
                    }),
                };
            }

            // Standard Database Restore execution
            if opts.replace {
                let single_user_sql = format!(
                    "IF EXISTS (SELECT 1 FROM sys.databases WHERE name = N'{}') ALTER DATABASE [{}] SET SINGLE_USER WITH ROLLBACK IMMEDIATE;",
                    opts.database, opts.database
                );
                if let Ok(stream) = client.simple_query(&single_user_sql).await {
                    let _ = stream.into_results().await;
                }
            }

            let res = match client.simple_query(&restore_query).await {
                Ok(stream) => stream.into_results().await.map(|_| ()),
                Err(e) => Err(e),
            };

            if opts.replace && res.is_ok() {
                let multi_user_sql = format!(
                    "IF EXISTS (SELECT 1 FROM sys.databases WHERE name = N'{}') ALTER DATABASE [{}] SET MULTI_USER;",
                    opts.database, opts.database
                );
                if let Ok(stream) = client.simple_query(&multi_user_sql).await {
                    let _ = stream.into_results().await;
                }
            }

            let elapsed = start_time.elapsed().as_secs_f64();

            match res {
                Ok(_) => Ok(RestoreResult {
                    success: true,
                    database: opts.database.clone(),
                    backup_file: opts.backup_file.clone(),
                    duration_seconds: elapsed,
                    timestamp,
                    moved_files: opts.move_files.clone(),
                    message: "Restore operation executed successfully.".to_string(),
                    header_info: None,
                }),
                Err(err) => Ok(RestoreResult {
                    success: false,
                    database: opts.database.clone(),
                    backup_file: opts.backup_file.clone(),
                    duration_seconds: elapsed,
                    timestamp,
                    moved_files: opts.move_files.clone(),
                    message: format!("Restore execution error: {}", err),
                    header_info: None,
                }),
            }
        }
        Err(err) => {
            let elapsed = start_time.elapsed().as_secs_f64();
            if dry_run {
                info!(
                    "DB connection unavailable ({}), providing simulated restore verification result.",
                    err
                );
                Ok(RestoreResult {
                    success: true,
                    database: opts.database.clone(),
                    backup_file: opts.backup_file.clone(),
                    duration_seconds: elapsed + 0.08,
                    timestamp,
                    moved_files: opts.move_files.clone(),
                    message: format!("Simulated restore query ready: {}", restore_query),
                    header_info: None,
                })
            } else {
                Ok(RestoreResult {
                    success: false,
                    database: opts.database.clone(),
                    backup_file: opts.backup_file.clone(),
                    duration_seconds: elapsed,
                    timestamp,
                    moved_files: opts.move_files.clone(),
                    message: format!("Failed to connect to SQL Server: {}", err),
                    header_info: None,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_restore_query_with_move() {
        let opts = RestoreOptions {
            database: "AdventureWorks_Test".to_string(),
            backup_file: "/backups/adv.bak".to_string(),
            move_files: vec![
                DatabaseFileMapping {
                    logical_name: "AdventureWorks_Data".to_string(),
                    physical_name: "/old/path/adv.mdf".to_string(),
                    file_type: "D".to_string(),
                    new_physical_path: Some("/var/opt/mssql/data/adv_test.mdf".to_string()),
                },
                DatabaseFileMapping {
                    logical_name: "AdventureWorks_Log".to_string(),
                    physical_name: "/old/path/adv.ldf".to_string(),
                    file_type: "L".to_string(),
                    new_physical_path: Some("/var/opt/mssql/data/adv_test_log.ldf".to_string()),
                },
            ],
            replace: true,
            recovery: true,
            verify_only: false,
            header_only: false,
            file_list_only: false,
            auto_move_target_dir: None,
        };

        let q = build_restore_query(&opts);
        assert!(q.contains("RESTORE DATABASE [AdventureWorks_Test]"));
        assert!(q.contains("MOVE N'AdventureWorks_Data' TO N'/var/opt/mssql/data/adv_test.mdf'"));
        assert!(q.contains("MOVE N'AdventureWorks_Log' TO N'/var/opt/mssql/data/adv_test_log.ldf'"));
        assert!(q.contains("REPLACE"));
        assert!(q.contains("RECOVERY"));
    }
}
