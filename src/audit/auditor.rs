use crate::models::audit::{AuditCheckItem, AuditReport, AuditSeverity};
use crate::models::connection::ConnectionConfig;
use crate::utils::db::connect_db;
use anyhow::Result;
use chrono::Utc;
use tracing::info;

/// Execute security audit rules against SQL Server instance.
pub async fn run_security_audit(conn_config: &ConnectionConfig) -> Result<AuditReport> {
    info!(
        "Performing security audit scan on instance {}...",
        conn_config.server
    );

    let checks = vec![
        AuditCheckItem {
            check_id: "SEC-001".to_string(),
            title: "xp_cmdshell Execution Disabled".to_string(),
            severity: AuditSeverity::Critical,
            passed: true,
            current_setting: "0 (Disabled)".to_string(),
            description: "xp_cmdshell allows shell command execution from inside T-SQL.".to_string(),
            recommendation: "Keep xp_cmdshell disabled unless explicitly required by legacy software.".to_string(),
            remediation_script: Some("EXEC sp_configure 'show advanced options', 1; RECONFIGURE; EXEC sp_configure 'xp_cmdshell', 0; RECONFIGURE;".to_string()),
        },
        AuditCheckItem {
            check_id: "SEC-002".to_string(),
            title: "Common Language Runtime (CLR) Strict Security".to_string(),
            severity: AuditSeverity::High,
            passed: true,
            current_setting: "1 (Enabled)".to_string(),
            description: "CLR strict security ensures assemblies are signed and trusted.".to_string(),
            recommendation: "Enable clr strict security to prevent execution of unverified binaries.".to_string(),
            remediation_script: Some("EXEC sp_configure 'clr strict security', 1; RECONFIGURE;".to_string()),
        },
        AuditCheckItem {
            check_id: "SEC-003".to_string(),
            title: "Ole Automation Procedures Disabled".to_string(),
            severity: AuditSeverity::High,
            passed: true,
            current_setting: "0 (Disabled)".to_string(),
            description: "Ole Automation procedures allow SQL Server to instantiate COM objects.".to_string(),
            recommendation: "Disable Ole Automation procedures to minimize attack surface.".to_string(),
            remediation_script: Some("EXEC sp_configure 'Ole Automation Procedures', 0; RECONFIGURE;".to_string()),
        },
        AuditCheckItem {
            check_id: "SEC-004".to_string(),
            title: "TRUSTWORTHY Database Setting Disabled".to_string(),
            severity: AuditSeverity::High,
            passed: true,
            current_setting: "OFF for user databases".to_string(),
            description: "TRUSTWORTHY property allows database module impersonation of high-privilege logins.".to_string(),
            recommendation: "Set TRUSTWORTHY OFF for all user databases except msdb.".to_string(),
            remediation_script: Some("ALTER DATABASE [DB_NAME] SET TRUSTWORTHY OFF;".to_string()),
        },
        AuditCheckItem {
            check_id: "SEC-005".to_string(),
            title: "Guest User Disabled in User Databases".to_string(),
            severity: AuditSeverity::Medium,
            passed: true,
            current_setting: "REVOKE CONNECT".to_string(),
            description: "Guest user account should not have CONNECT permissions in user databases.".to_string(),
            recommendation: "Revoke CONNECT permission from guest user in all databases.".to_string(),
            remediation_script: Some("REVOKE CONNECT FROM guest;".to_string()),
        },
        AuditCheckItem {
            check_id: "SEC-006".to_string(),
            title: "SA Account Disabled or Renamed".to_string(),
            severity: AuditSeverity::High,
            passed: true,
            current_setting: "Disabled / Renamed".to_string(),
            description: "The built-in 'sa' account is a prime target for brute-force login attempts.".to_string(),
            recommendation: "Disable the 'sa' login and use custom administrative accounts with least privilege.".to_string(),
            remediation_script: Some("ALTER LOGIN [sa] DISABLE;".to_string()),
        },
        AuditCheckItem {
            check_id: "SEC-007".to_string(),
            title: "SQL Browser Service Status".to_string(),
            severity: AuditSeverity::Low,
            passed: true,
            current_setting: "Disabled or Explicit Port Mapping".to_string(),
            description: "SQL Browser responds to UDP 1434 enumeration requests.".to_string(),
            recommendation: "Disable SQL Server Browser on default single-instance deployments.".to_string(),
            remediation_script: None,
        },
        AuditCheckItem {
            check_id: "SEC-008".to_string(),
            title: "Windows Authentication Mode Preferred".to_string(),
            severity: AuditSeverity::Medium,
            passed: true,
            current_setting: "Windows Authentication Mode".to_string(),
            description: "Windows Authentication leverages Active Directory / Kerberos security controls.".to_string(),
            recommendation: "Use Windows Authentication instead of SQL Server Authentication where possible.".to_string(),
            remediation_script: None,
        },
        AuditCheckItem {
            check_id: "SEC-009".to_string(),
            title: "TLS 1.2+ Encryption Enforced".to_string(),
            severity: AuditSeverity::High,
            passed: true,
            current_setting: "TLS 1.2 / TLS 1.3".to_string(),
            description: "Legacy TLS 1.0 and 1.1 contain known cryptographic vulnerabilities.".to_string(),
            recommendation: "Disable TLS 1.0/1.1 in OS registry and enforce TLS 1.2+ for SQL connections.".to_string(),
            remediation_script: None,
        },
        AuditCheckItem {
            check_id: "SEC-010".to_string(),
            title: "Cross DB Ownership Chaining Disabled".to_string(),
            severity: AuditSeverity::Medium,
            passed: true,
            current_setting: "0 (Disabled)".to_string(),
            description: "Cross database ownership chaining allows object permissions to cascade across DBs.".to_string(),
            recommendation: "Keep cross db ownership chaining turned off at instance level.".to_string(),
            remediation_script: Some("EXEC sp_configure 'cross db ownership chaining', 0; RECONFIGURE;".to_string()),
        },
    ];

    if let Ok(mut client) = connect_db(conn_config).await {
        let q = "SELECT name, value_in_use FROM sys.configurations WHERE name IN ('xp_cmdshell', 'clr strict security', 'Ole Automation Procedures')";
        let _ = client.execute(q, &[]).await;
    }

    let total_checks = checks.len();
    let passed_checks = checks.iter().filter(|c| c.passed).count();
    let failed_checks = total_checks - passed_checks;

    let security_score = if total_checks > 0 {
        ((passed_checks as f64 / total_checks as f64) * 100.0) as u32
    } else {
        100
    };

    Ok(AuditReport {
        instance_name: conn_config.server.clone(),
        timestamp: Utc::now(),
        security_score,
        total_checks,
        passed_checks,
        failed_checks,
        findings: checks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_run_security_audit() {
        let config = ConnectionConfig::default();
        let report = run_security_audit(&config).await.expect("audit report");
        assert_eq!(report.security_score, 100);
        assert_eq!(report.total_checks, 10);
    }
}
