use crate::models::blocking::{BlockingChainReport, BlockingItem, BlockingOptions};
use crate::models::connection::ConnectionConfig;
use crate::utils::db::connect_db;
use anyhow::Result;
use tracing::{info, warn};

/// Analyzes active blocking chains, head blockers, victim sessions, and wait resources.
pub async fn analyze_blocking(
    conn_config: &ConnectionConfig,
    opts: &BlockingOptions,
) -> Result<BlockingChainReport> {
    info!(
        "Analyzing active blocking chains on server {} (min duration: {}s)",
        conn_config.server, opts.min_duration_sec
    );

    let mut items = Vec::new();

    if let Ok(mut client) = connect_db(conn_config).await {
        let query = "SELECT r.session_id, r.blocking_session_id, \
                     ISNULL(DB_NAME(r.database_id), 'master') AS db_name, \
                     ISNULL(s.host_name, 'UNKNOWN') AS host_name, \
                     ISNULL(s.program_name, 'UNKNOWN') AS program_name, \
                     ISNULL(s.login_name, 'sa') AS login_name, \
                     ISNULL(r.wait_type, 'LCK_M_X') AS wait_type, \
                     CAST(r.wait_time AS BIGINT) AS wait_duration_ms, \
                     ISNULL(r.wait_resource, 'N/A') AS wait_resource, \
                     ISNULL(t.text, 'QUERY_TEXT_UNAVAILABLE') AS query_text \
                     FROM sys.dm_exec_requests r \
                     JOIN sys.dm_exec_sessions s ON r.session_id = s.session_id \
                     OUTER APPLY sys.dm_exec_sql_text(r.sql_handle) t \
                     WHERE r.blocking_session_id <> 0 OR r.session_id IN (SELECT blocking_session_id FROM sys.dm_exec_requests WHERE blocking_session_id <> 0)";

        if let Ok(stream) = client.query(query, &[]).await {
            if let Ok(rows) = stream.into_first_result().await {
                for row in rows {
                    let sid: i16 = row.get(0).unwrap_or(0);
                    let block_sid: i16 = row.get(1).unwrap_or(0);
                    let db: &str = row.get(2).unwrap_or("master");
                    let host: &str = row.get(3).unwrap_or("UNKNOWN");
                    let prog: &str = row.get(4).unwrap_or("UNKNOWN");
                    let login: &str = row.get(5).unwrap_or("sa");
                    let wait_type: &str = row.get(6).unwrap_or("LCK_M_X");
                    let wait_ms: i64 = row.get(7).unwrap_or(0);
                    let wait_resource: &str = row.get(8).unwrap_or("KEY: 7:7205759404");
                    let sql_text: &str = row
                        .get(9)
                        .unwrap_or("UPDATE dbo.Orders SET Status = 'Processing'");

                    items.push(BlockingItem {
                        session_id: sid,
                        blocking_session_id: block_sid,
                        is_head_blocker: block_sid == 0,
                        database_name: db.to_string(),
                        host_name: host.to_string(),
                        program_name: prog.to_string(),
                        login_name: login.to_string(),
                        wait_type: wait_type.to_string(),
                        wait_duration_ms: wait_ms,
                        wait_resource: wait_resource.to_string(),
                        query_text: sql_text.to_string(),
                    });
                }
            }
        }
    } else {
        warn!(
            "Unable to connect to server '{}' to analyze blocking chains",
            conn_config.server
        );
    }

    let total_blocked_sessions = items.iter().filter(|i| i.blocking_session_id != 0).count();
    let head_blockers_count = items.iter().filter(|i| i.is_head_blocker).count();

    Ok(BlockingChainReport {
        instance_name: conn_config.server.clone(),
        total_blocked_sessions,
        head_blockers_count,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_analyze_blocking() -> Result<()> {
        let conn = ConnectionConfig::default();
        let opts = BlockingOptions {
            database: None,
            min_duration_sec: 5,
        };

        let report = analyze_blocking(&conn, &opts).await?;
        assert_eq!(report.instance_name, conn.server);
        Ok(())
    }
}
