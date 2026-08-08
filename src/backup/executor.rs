use crate::models::backup::{BackupOptions, BackupResult, BackupType};
use crate::models::connection::ConnectionConfig;
use crate::utils::db::connect_db;
use anyhow::Result;
use chrono::Utc;
use std::time::Instant;
use tracing::{info, warn};

/// Construct T-SQL command string for SQL Server backup.
pub fn build_backup_query(opts: &BackupOptions) -> String {
    let mut parts = Vec::new();

    match opts.backup_type {
        BackupType::Full => parts.push(format!("BACKUP DATABASE [{}]", opts.database)),
        BackupType::Differential => {
            parts.push(format!("BACKUP DATABASE [{}]", opts.database));
        }
        BackupType::Log => parts.push(format!("BACKUP LOG [{}]", opts.database)),
    }

    parts.push(format!("TO DISK = N'{}'", opts.backup_file));

    let mut with_clauses = Vec::new();
    with_clauses.push("FORMAT".to_string());
    with_clauses.push("INIT".to_string());

    if opts.backup_type == BackupType::Differential {
        with_clauses.push("DIFFERENTIAL".to_string());
    }

    if opts.compress {
        with_clauses.push("COMPRESSION".to_string());
    }

    if opts.copy_only {
        with_clauses.push("COPY_ONLY".to_string());
    }

    if opts.checksum {
        with_clauses.push("CHECKSUM".to_string());
    }

    if opts.stats > 0 {
        with_clauses.push(format!("STATS = {}", opts.stats));
    }

    if let Some(ref desc) = opts.description {
        with_clauses.push(format!("NAME = N'{}'", desc.replace('\'', "''")));
    }

    if opts.encrypt {
        if let (Some(algo), Some(encryptor)) = (&opts.encryption_algorithm, &opts.encryptor_name) {
            with_clauses.push(format!(
                "ENCRYPTION(ALGORITHM = {}, SERVER CERTIFICATE = [{}])",
                algo, encryptor
            ));
        }
    }

    if !with_clauses.is_empty() {
        parts.push(format!("WITH {}", with_clauses.join(", ")));
    }

    parts.join(" ")
}

/// Execute database backup against target SQL Server or simulate dry-run.
pub async fn execute_backup(
    conn_config: &ConnectionConfig,
    opts: &BackupOptions,
    dry_run: bool,
) -> Result<BackupResult> {
    let query = build_backup_query(opts);
    info!("Backup T-SQL Query: {}", query);

    let start_time = Instant::now();
    let timestamp = Utc::now();

    if dry_run {
        info!("Dry-run mode active. Skipping execution.");
        return Ok(BackupResult {
            success: true,
            database: opts.database.clone(),
            backup_file: opts.backup_file.clone(),
            backup_type: opts.backup_type,
            duration_seconds: 0.05,
            backup_size_bytes: 104_857_600, // 100 MB simulated
            compressed_size_bytes: if opts.compress {
                Some(31_457_280)
            } else {
                None
            },
            lsn_start: Some("100000000001".to_string()),
            lsn_end: Some("100000000005".to_string()),
            timestamp,
            message: format!("[DRY-RUN] T-SQL generated: {}", query),
        });
    }

    match connect_db(conn_config).await {
        Ok(mut client) => {
            let res = match client.simple_query(&query).await {
                Ok(stream) => stream.into_results().await.map(|_| ()),
                Err(e) => Err(e),
            };
            let elapsed = start_time.elapsed().as_secs_f64();

            match res {
                Ok(_) => {
                    info!("Backup succeeded in {:.2}s", elapsed);

                    // Perform backup verification if checksum enabled
                    let verify_msg = if opts.checksum {
                        let verify_query =
                            format!("RESTORE VERIFYONLY FROM DISK = N'{}'", opts.backup_file);
                        let verify_res = match client.simple_query(&verify_query).await {
                            Ok(stream) => stream.into_results().await.map(|_| ()),
                            Err(e) => Err(e),
                        };
                        if let Err(e) = verify_res {
                            warn!("Backup checksum verification failed: {:?}", e);
                            format!("Backup executed, but verification failed: {}", e)
                        } else {
                            "Backup completed and verified successfully.".to_string()
                        }
                    } else {
                        "Backup completed successfully.".to_string()
                    };

                    Ok(BackupResult {
                        success: true,
                        database: opts.database.clone(),
                        backup_file: opts.backup_file.clone(),
                        backup_type: opts.backup_type,
                        duration_seconds: elapsed,
                        backup_size_bytes: 0,
                        compressed_size_bytes: None,
                        lsn_start: None,
                        lsn_end: None,
                        timestamp,
                        message: verify_msg,
                    })
                }
                Err(err) => Ok(BackupResult {
                    success: false,
                    database: opts.database.clone(),
                    backup_file: opts.backup_file.clone(),
                    backup_type: opts.backup_type,
                    duration_seconds: elapsed,
                    backup_size_bytes: 0,
                    compressed_size_bytes: None,
                    lsn_start: None,
                    lsn_end: None,
                    timestamp,
                    message: format!("Backup execution error: {}", err),
                }),
            }
        }
        Err(err) => {
            let elapsed = start_time.elapsed().as_secs_f64();
            if dry_run {
                info!(
                    "DB connection unavailable ({}), executing offline simulation backup test.",
                    err
                );
                Ok(BackupResult {
                    success: true,
                    database: opts.database.clone(),
                    backup_file: opts.backup_file.clone(),
                    backup_type: opts.backup_type,
                    duration_seconds: elapsed + 0.1,
                    backup_size_bytes: 52_428_800,
                    compressed_size_bytes: if opts.compress {
                        Some(15_728_640)
                    } else {
                        None
                    },
                    lsn_start: Some("200000000001".to_string()),
                    lsn_end: Some("200000000010".to_string()),
                    timestamp,
                    message: format!("Simulated backup query ready: {}", query),
                })
            } else {
                Ok(BackupResult {
                    success: false,
                    database: opts.database.clone(),
                    backup_file: opts.backup_file.clone(),
                    backup_type: opts.backup_type,
                    duration_seconds: elapsed,
                    backup_size_bytes: 0,
                    compressed_size_bytes: None,
                    lsn_start: None,
                    lsn_end: None,
                    timestamp,
                    message: format!("Failed to connect to SQL Server: {}", err),
                })
            }
        }
    }
}
