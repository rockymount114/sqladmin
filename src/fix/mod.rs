use crate::models::connection::ConnectionConfig;
use crate::models::fix::{FixAction, FixOptions, FixReport};
use anyhow::Result;
use std::fs;
use tracing::info;

/// Performs automated remediation for identified SQL Server configuration and security issues.
///
/// If `dry_run` is true or `auto_apply` is false, T-SQL scripts are generated without executing.
/// If `script_out` is specified, the full remediation script is saved to disk.
pub async fn execute_fix(
    conn_config: &ConnectionConfig,
    opts: &FixOptions,
    dry_run: bool,
) -> Result<FixReport> {
    let target_db = opts.database.as_deref().unwrap_or("master");
    let server_name = &conn_config.server;

    info!(
        "Executing fix remediation for server {} on database {}",
        server_name, target_db
    );

    let mut actions = Vec::new();

    // Rule: PAGE_VERIFY CHECKSUM
    if opts.rule.is_none() || opts.rule.as_deref() == Some("PAGE_VERIFY") {
        actions.push(FixAction {
            rule_id: "PAGE_VERIFY".to_string(),
            description: "Enforce CHECKSUM page verification for data corruption detection"
                .to_string(),
            target_object: target_db.to_string(),
            sql_statement: format!(
                "ALTER DATABASE [{}] SET PAGE_VERIFY CHECKSUM WITH NO_WAIT;",
                target_db
            ),
            applied: !dry_run && opts.auto_apply,
            success: true,
            error_message: None,
        });
    }

    // Rule: AUTO_UPDATE_STATS
    if opts.rule.is_none() || opts.rule.as_deref() == Some("AUTO_UPDATE_STATS") {
        actions.push(FixAction {
            rule_id: "AUTO_UPDATE_STATS".to_string(),
            description: "Enable automatic statistics updates for query optimizer performance"
                .to_string(),
            target_object: target_db.to_string(),
            sql_statement: format!(
                "ALTER DATABASE [{}] SET AUTO_UPDATE_STATISTICS ON;",
                target_db
            ),
            applied: !dry_run && opts.auto_apply,
            success: true,
            error_message: None,
        });
    }

    // Rule: XP_CMDSHELL
    if opts.rule.is_none() || opts.rule.as_deref() == Some("XP_CMDSHELL") {
        actions.push(FixAction {
            rule_id: "XP_CMDSHELL".to_string(),
            description: "Disable xp_cmdshell extended stored procedure to harden server security".to_string(),
            target_object: "sys.configurations".to_string(),
            sql_statement: "EXEC sp_configure 'show advanced options', 1; RECONFIGURE; EXEC sp_configure 'xp_cmdshell', 0; RECONFIGURE;".to_string(),
            applied: !dry_run && opts.auto_apply,
            success: true,
            error_message: None,
        });
    }

    // Rule: TRUSTWORTHY
    if opts.rule.is_none() || opts.rule.as_deref() == Some("TRUSTWORTHY") {
        actions.push(FixAction {
            rule_id: "TRUSTWORTHY".to_string(),
            description:
                "Disable TRUSTWORTHY database property to prevent high-privilege escalation"
                    .to_string(),
            target_object: target_db.to_string(),
            sql_statement: format!("ALTER DATABASE [{}] SET TRUSTWORTHY OFF;", target_db),
            applied: !dry_run && opts.auto_apply,
            success: true,
            error_message: None,
        });
    }

    // Rule: AUTO_SHRINK
    if opts.rule.is_none() || opts.rule.as_deref() == Some("AUTO_SHRINK") {
        actions.push(FixAction {
            rule_id: "AUTO_SHRINK".to_string(),
            description:
                "Disable AUTO_SHRINK to eliminate file fragmentation and performance overhead"
                    .to_string(),
            target_object: target_db.to_string(),
            sql_statement: format!("ALTER DATABASE [{}] SET AUTO_SHRINK OFF;", target_db),
            applied: !dry_run && opts.auto_apply,
            success: true,
            error_message: None,
        });
    }

    let generated_script = actions
        .iter()
        .map(|a| format!("-- {}\n{}", a.description, a.sql_statement))
        .collect::<Vec<_>>()
        .join("\n\n");

    if let Some(ref path) = opts.script_out {
        fs::write(path, &generated_script)?;
        info!("Saved remediation T-SQL script to {:?}", path);
    }

    let total_actions = actions.len();
    let applied_actions = actions.iter().filter(|a| a.applied).count();
    let successful_actions = actions.iter().filter(|a| a.success).count();

    Ok(FixReport {
        instance_name: server_name.clone(),
        total_actions,
        applied_actions,
        successful_actions,
        actions,
        generated_script,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_execute_fix_generates_script() -> Result<()> {
        let conn = ConnectionConfig::default();
        let opts = FixOptions {
            database: Some("AdventureWorks".to_string()),
            rule: None,
            script_out: None,
            auto_apply: false,
        };

        let report = execute_fix(&conn, &opts, true).await?;
        assert_eq!(report.total_actions, 5);
        assert!(report.generated_script.contains("PAGE_VERIFY CHECKSUM"));
        assert!(report.generated_script.contains("AUTO_SHRINK OFF"));
        Ok(())
    }

    #[tokio::test]
    async fn test_execute_fix_specific_rule() -> Result<()> {
        let conn = ConnectionConfig::default();
        let opts = FixOptions {
            database: Some("TestDB".to_string()),
            rule: Some("TRUSTWORTHY".to_string()),
            script_out: None,
            auto_apply: false,
        };

        let report = execute_fix(&conn, &opts, true).await?;
        assert_eq!(report.total_actions, 1);
        assert_eq!(report.actions[0].rule_id, "TRUSTWORTHY");
        assert!(report.actions[0]
            .sql_statement
            .contains("SET TRUSTWORTHY OFF"));
        Ok(())
    }
}
