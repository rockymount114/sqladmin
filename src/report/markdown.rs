use crate::models::audit::AuditReport;
use crate::models::health::HealthReport;
use crate::models::inventory::InstanceInventory;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use tracing::info;

/// Render Markdown report for Health Assessment.
pub fn generate_health_markdown(report: &HealthReport, output_path: &Path) -> Result<()> {
    info!("Generating Markdown health report to {:?}", output_path);

    let mut md = String::new();
    md.push_str(&format!(
        "# Health Assessment Report for `{}`\n\n",
        report.instance_name
    ));
    md.push_str(&format!("- **Timestamp:** {}\n", report.timestamp));
    md.push_str(&format!(
        "- **Overall Health Score:** `{}/100`\n",
        report.overall_score
    ));
    md.push_str(&format!(
        "- **Passed:** {} | **Warnings:** {} | **Critical:** {}\n\n",
        report.summary_ok, report.summary_warning, report.summary_critical
    ));

    md.push_str("## Check Summary Findings\n\n");
    md.push_str("| Check Name | Category | Status | Current Value | Expected | Recommendation |\n");
    md.push_str("| --- | --- | --- | --- | --- | --- |\n");

    for item in &report.items {
        let status_str = match item.status {
            crate::models::health::HealthStatus::Ok => "✔ PASS",
            crate::models::health::HealthStatus::Warning => "⚠ WARN",
            crate::models::health::HealthStatus::Critical => "✖ FAIL",
        };
        md.push_str(&format!(
            "| {} | {:?} | {} | `{}` | `{}` | {} |\n",
            item.name,
            item.category,
            status_str,
            item.current_value,
            item.expected_value,
            item.recommendation
        ));
    }

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, md)
        .with_context(|| format!("Failed to write Markdown report to {:?}", output_path))?;
    Ok(())
}

/// Render Markdown report for Security Audit.
pub fn generate_audit_markdown(report: &AuditReport, output_path: &Path) -> Result<()> {
    info!("Generating Markdown audit report to {:?}", output_path);

    let mut md = String::new();
    md.push_str(&format!(
        "# Security Audit Report for `{}`\n\n",
        report.instance_name
    ));
    md.push_str(&format!("- **Timestamp:** {}\n", report.timestamp));
    md.push_str(&format!(
        "- **Security Score:** `{}/100`\n",
        report.security_score
    ));
    md.push_str(&format!(
        "- **Passed Checks:** {}/{} | **Failed Checks:** {}\n\n",
        report.passed_checks, report.total_checks, report.failed_checks
    ));

    md.push_str("## Security Audit Findings\n\n");
    md.push_str("| Check ID | Title | Severity | Status | Current Setting | Recommendation |\n");
    md.push_str("| --- | --- | --- | --- | --- | --- |\n");

    for item in &report.findings {
        let status_str = if item.passed { "✔ PASS" } else { "✖ FAIL" };
        md.push_str(&format!(
            "| `{}` | {} | {} | {} | `{}` | {} |\n",
            item.check_id,
            item.title,
            item.severity,
            status_str,
            item.current_setting,
            item.recommendation
        ));
    }

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, md)?;
    Ok(())
}

/// Render Markdown report for Instance Inventory.
pub fn generate_inventory_markdown(inv: &InstanceInventory, output_path: &Path) -> Result<()> {
    info!("Generating Markdown inventory report to {:?}", output_path);

    let mut md = String::new();
    md.push_str(&format!("# Instance Inventory: `{}`\n\n", inv.server_name));
    md.push_str(&format!(
        "- **Product Version:** {} ({})\n",
        inv.product_version, inv.product_level
    ));
    md.push_str(&format!("- **Edition:** {}\n", inv.edition));
    md.push_str(&format!("- **Platform:** {}\n", inv.host_platform));
    md.push_str(&format!("- **CPU Cores:** {}\n", inv.total_cpu_count));
    md.push_str(&format!(
        "- **Memory:** {:.1} GB (Max Server Memory: {} MB)\n\n",
        inv.total_memory_gb, inv.max_server_memory_mb
    ));

    md.push_str("## Databases\n\n");
    md.push_str("| ID | Name | State | Recovery Model | Size (MB) | Compatibility Level |\n");
    md.push_str("| --- | --- | --- | --- | --- | --- |\n");

    for db in &inv.databases {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {:.1} | {} |\n",
            db.database_id,
            db.name,
            db.state,
            db.recovery_model,
            db.size_mb,
            db.compatibility_level
        ));
    }

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, md)?;
    Ok(())
}
