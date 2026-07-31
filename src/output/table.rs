use crate::models::audit::{AuditReport, AuditSeverity};
use crate::models::backup::BackupResult;
use crate::models::health::{HealthReport, HealthStatus};
use crate::models::inventory::InstanceInventory;
use crate::models::patch::PatchAdvisory;
use crate::models::restore::RestoreResult;
use comfy_table::presets::UTF8_FULL;
use comfy_table::{Cell, Color, ContentArrangement, Table};
use owo_colors::OwoColorize;

/// Render BackupResult to a stylized terminal table.
pub fn render_backup_table(res: &BackupResult) {
    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec!["Property", "Value"]);

    let status_str = if res.success {
        "✔ Success".green().bold().to_string()
    } else {
        "✖ Failed".red().bold().to_string()
    };

    table.add_row(vec!["Status", &status_str]);
    table.add_row(vec!["Database", &res.database]);
    table.add_row(vec!["Backup Type", &res.backup_type.to_string()]);
    table.add_row(vec!["Target File", &res.backup_file]);
    table.add_row(vec![
        "Duration",
        &format!("{:.2} seconds", res.duration_seconds),
    ]);
    table.add_row(vec!["Message", &res.message]);

    println!("{}", table);
}

/// Render RestoreResult to a stylized terminal table.
pub fn render_restore_table(res: &RestoreResult) {
    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec!["Property", "Value"]);

    let status_str = if res.success {
        "✔ Success".green().bold().to_string()
    } else {
        "✖ Failed".red().bold().to_string()
    };

    table.add_row(vec!["Status", &status_str]);
    table.add_row(vec!["Database", &res.database]);
    table.add_row(vec!["Backup File", &res.backup_file]);
    table.add_row(vec![
        "Duration",
        &format!("{:.2} seconds", res.duration_seconds),
    ]);
    table.add_row(vec!["Message", &res.message]);

    println!("{}", table);
}

/// Render HealthReport to stylized table.
pub fn render_health_table(report: &HealthReport) {
    println!("\n{}", "SQL Server Instance Health Report".bold().cyan());
    println!("Target Instance: {}", report.instance_name.yellow());
    println!(
        "Overall Health Score: {}",
        format!("{}/100", report.overall_score).bold().green()
    );

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec![
        "Check Name",
        "Category",
        "Status",
        "Current Value",
        "Expected",
        "Recommendation",
    ]);

    for item in &report.items {
        let (status_cell, color) = match item.status {
            HealthStatus::Ok => ("✔ PASS", Color::Green),
            HealthStatus::Warning => ("⚠ WARN", Color::Yellow),
            HealthStatus::Critical => ("✖ FAIL", Color::Red),
        };

        table.add_row(vec![
            Cell::new(&item.name),
            Cell::new(format!("{:?}", item.category)),
            Cell::new(status_cell).fg(color),
            Cell::new(&item.current_value),
            Cell::new(&item.expected_value),
            Cell::new(&item.recommendation),
        ]);
    }

    println!("{}", table);
}

/// Render AuditReport to stylized table.
pub fn render_audit_table(report: &AuditReport) {
    println!("\n{}", "SQL Server Security Audit Report".bold().magenta());
    println!("Target Instance: {}", report.instance_name.yellow());
    println!(
        "Security Score: {}",
        format!("{}/100", report.security_score).bold().green()
    );

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec![
        "Check ID",
        "Title",
        "Severity",
        "Status",
        "Current Setting",
        "Recommendation",
    ]);

    for check in &report.findings {
        let (status_cell, color) = if check.passed {
            ("✔ PASS", Color::Green)
        } else {
            ("✖ FAIL", Color::Red)
        };

        let severity_color = match check.severity {
            AuditSeverity::Critical | AuditSeverity::High => Color::Red,
            AuditSeverity::Medium => Color::Yellow,
            AuditSeverity::Low | AuditSeverity::Info => Color::Cyan,
        };

        table.add_row(vec![
            Cell::new(&check.check_id),
            Cell::new(&check.title),
            Cell::new(check.severity.to_string()).fg(severity_color),
            Cell::new(status_cell).fg(color),
            Cell::new(&check.current_setting),
            Cell::new(&check.recommendation),
        ]);
    }

    println!("{}", table);
}

/// Render PatchAdvisory to stylized table.
pub fn render_patch_table(adv: &PatchAdvisory) {
    println!("\n{}", "SQL Server Patch Advisor Report".bold().blue());

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec!["Property", "Value"]);

    table.add_row(vec!["Server Name", &adv.server_name]);
    table.add_row(vec!["Installed Version", &adv.installed_version]);
    table.add_row(vec!["Installed CU", &adv.installed_cu]);
    table.add_row(vec!["Current Build", &adv.current_build]);
    table.add_row(vec!["Latest Recommended CU", &adv.latest_cu]);
    table.add_row(vec!["Latest Build", &adv.latest_build]);

    let status_str = if adv.update_needed {
        format!(
            "⚠ Update Recommended (Missing {} CUs)",
            adv.missing_cus_count
        )
        .yellow()
        .bold()
        .to_string()
    } else {
        "✔ Up to Date".green().bold().to_string()
    };

    table.add_row(vec!["Patch Status", &status_str]);
    table.add_row(vec!["Recommended KB", &adv.recommended_kb]);
    table.add_row(vec!["Download Link", &adv.download_link]);

    println!("{}", table);
}

/// Render InstanceInventory to stylized table.
pub fn render_inventory_table(inv: &InstanceInventory) {
    println!("\n{}", "SQL Server Instance Inventory".bold().green());
    println!(
        "Server: {} | Edition: {}",
        inv.server_name.yellow(),
        inv.edition
    );
    println!(
        "Version: {} ({}) | Platform: {}",
        inv.product_version, inv.product_level, inv.host_platform
    );

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec![
        "DB ID",
        "Database Name",
        "State",
        "Recovery Model",
        "Size (MB)",
        "Space Used (MB)",
        "Compat Level",
    ]);

    for db in &inv.databases {
        table.add_row(vec![
            Cell::new(db.database_id),
            Cell::new(&db.name),
            Cell::new(&db.state),
            Cell::new(&db.recovery_model),
            Cell::new(format!("{:.1}", db.size_mb)),
            Cell::new(format!("{:.1}", db.space_used_mb)),
            Cell::new(db.compatibility_level),
        ]);
    }

    println!("{}", table);
}
