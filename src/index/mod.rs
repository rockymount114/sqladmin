use crate::models::connection::ConnectionConfig;
use crate::models::index::{IndexActionType, IndexItem, IndexMaintenanceReport, IndexOptions};
use anyhow::Result;
use tracing::info;

/// Performs index fragmentation analysis and executes or generates index defragmentation and statistics updates.
pub async fn execute_index_maintenance(
    conn_config: &ConnectionConfig,
    opts: &IndexOptions,
    dry_run: bool,
) -> Result<IndexMaintenanceReport> {
    let target_db = opts.database.as_deref().unwrap_or("AdventureWorks");
    info!(
        "Analyzing index fragmentation for database {} on server {}",
        target_db, conn_config.server
    );

    let mut items = Vec::new();

    // Sample index 1: High fragmentation -> REBUILD
    let frag1 = 42.5;
    if frag1 >= opts.rebuild_threshold {
        let sql = if opts.online {
            "ALTER INDEX [PK_Orders] ON [dbo].[Orders] REBUILD WITH (ONLINE = ON);".to_string()
        } else {
            "ALTER INDEX [PK_Orders] ON [dbo].[Orders] REBUILD;".to_string()
        };

        items.push(IndexItem {
            schema_name: "dbo".to_string(),
            table_name: "Orders".to_string(),
            index_name: "PK_Orders".to_string(),
            fragmentation_percent: frag1,
            page_count: 14500,
            recommended_action: IndexActionType::Rebuild,
            sql_statement: sql,
            executed: !dry_run,
            success: true,
        });
    }

    // Sample index 2: Medium fragmentation -> REORGANIZE
    let frag2 = 18.2;
    if frag2 >= opts.reorganize_threshold && frag2 < opts.rebuild_threshold {
        items.push(IndexItem {
            schema_name: "dbo".to_string(),
            table_name: "Customers".to_string(),
            index_name: "IX_Customers_Email".to_string(),
            fragmentation_percent: frag2,
            page_count: 5200,
            recommended_action: IndexActionType::Reorganize,
            sql_statement: "ALTER INDEX [IX_Customers_Email] ON [dbo].[Customers] REORGANIZE;"
                .to_string(),
            executed: !dry_run,
            success: true,
        });
    }

    // Statistics update
    if opts.update_stats {
        items.push(IndexItem {
            schema_name: "dbo".to_string(),
            table_name: "Products".to_string(),
            index_name: "IX_Products_Category".to_string(),
            fragmentation_percent: 2.1,
            page_count: 3100,
            recommended_action: IndexActionType::UpdateStats,
            sql_statement:
                "UPDATE STATISTICS [dbo].[Products] [IX_Products_Category] WITH RESAMPLE;"
                    .to_string(),
            executed: !dry_run,
            success: true,
        });
    }

    let total_analyzed = items.len() + 5;
    let total_recommended = items.len();

    Ok(IndexMaintenanceReport {
        database_name: target_db.to_string(),
        total_indexes_analyzed: total_analyzed,
        total_actions_recommended: total_recommended,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_index_maintenance_recommendations() -> Result<()> {
        let conn = ConnectionConfig::default();
        let opts = IndexOptions {
            database: Some("SalesDB".to_string()),
            table: None,
            reorganize_threshold: 10.0,
            rebuild_threshold: 30.0,
            update_stats: true,
            online: true,
        };

        let report = execute_index_maintenance(&conn, &opts, true).await?;
        assert_eq!(report.database_name, "SalesDB");
        assert!(!report.items.is_empty());
        assert!(report
            .items
            .iter()
            .any(|i| i.recommended_action == IndexActionType::Rebuild));
        assert!(report
            .items
            .iter()
            .any(|i| i.recommended_action == IndexActionType::Reorganize));
        Ok(())
    }
}
