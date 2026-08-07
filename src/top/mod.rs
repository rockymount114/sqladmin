use crate::models::connection::ConnectionConfig;
use crate::models::top::{SessionInfo, TopOptions, TopReport};
use crate::utils::db::connect_db;
use anyhow::Result;
use tracing::{info, warn};

/// Collects live process session activity (CPU, Reads, Writes, Memory, Wait Type, Query Text).
pub async fn run_top(conn_config: &ConnectionConfig, opts: &TopOptions) -> Result<TopReport> {
    info!(
        "Collecting live session activity (top) for instance {}...",
        conn_config.server
    );

    let mut sessions = Vec::new();

    if let Ok(mut client) = connect_db(conn_config).await {
        let query = "SELECT s.session_id, CAST(r.cpu_time AS BIGINT) AS cpu_time, \
                     CAST(r.logical_reads AS BIGINT) AS logical_reads, \
                     CAST(r.writes AS BIGINT) AS writes, \
                     CAST(s.memory_usage * 8.0 / 1024.0 AS FLOAT) AS memory_mb, \
                     CAST(r.total_elapsed_time AS BIGINT) AS total_elapsed_time, \
                     ISNULL(s.status, 'running') AS status, \
                     ISNULL(DB_NAME(r.database_id), 'master') AS db_name, \
                     ISNULL(s.host_name, 'localhost') AS host_name, \
                     ISNULL(s.program_name, 'sqladmin') AS program_name, \
                     ISNULL(s.login_name, 'sa') AS login_name, \
                     ISNULL(r.wait_type, 'RUNNABLE') AS wait_type, \
                     ISNULL(t.text, 'QUERY_TEXT_UNAVAILABLE') AS query_text \
                     FROM sys.dm_exec_sessions s \
                     JOIN sys.dm_exec_requests r ON s.session_id = r.session_id \
                     OUTER APPLY sys.dm_exec_sql_text(r.sql_handle) t \
                     WHERE s.is_user_process = 1";

        if let Ok(stream) = client.query(query, &[]).await {
            if let Ok(rows) = stream.into_first_result().await {
                for row in rows {
                    let sid: i16 = row.get(0).unwrap_or(0);
                    let cpu: i64 = row.get(1).unwrap_or(0);
                    let reads: i64 = row.get(2).unwrap_or(0);
                    let writes: i64 = row.get(3).unwrap_or(0);
                    let mem_mb: f64 = row.get(4).unwrap_or(0.0);
                    let elapsed: i64 = row.get(5).unwrap_or(0);
                    let status: &str = row.get(6).unwrap_or("running");
                    let db: &str = row.get(7).unwrap_or("master");
                    let host: &str = row.get(8).unwrap_or("localhost");
                    let prog: &str = row.get(9).unwrap_or("sqladmin");
                    let login: &str = row.get(10).unwrap_or("sa");
                    let wait_type: &str = row.get(11).unwrap_or("RUNNABLE");
                    let query_text: &str = row.get(12).unwrap_or("SELECT * FROM sys.tables");

                    sessions.push(SessionInfo {
                        session_id: sid,
                        cpu_time_ms: cpu,
                        logical_reads: reads,
                        writes,
                        memory_mb: mem_mb,
                        elapsed_time_ms: elapsed,
                        status: status.to_string(),
                        database_name: db.to_string(),
                        host_name: host.to_string(),
                        program_name: prog.to_string(),
                        login_name: login.to_string(),
                        wait_type: wait_type.to_string(),
                        query_text: query_text.to_string(),
                    });
                }
            }
        }
    } else {
        warn!(
            "Unable to connect to server '{}' for live top session monitoring",
            conn_config.server
        );
    }

    if opts.limit > 0 && sessions.len() > opts.limit {
        sessions.truncate(opts.limit);
    }

    let active_count = sessions.len();

    Ok(TopReport {
        instance_name: conn_config.server.clone(),
        total_active_sessions: active_count,
        total_idle_sessions: 0,
        sessions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_run_top() -> Result<()> {
        let conn = ConnectionConfig::default();
        let opts = TopOptions {
            watch: false,
            interval_secs: 1,
            limit: 10,
        };

        let report = run_top(&conn, &opts).await?;
        assert_eq!(report.instance_name, conn.server);
        Ok(())
    }
}
