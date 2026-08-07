use crate::models::ag::AgHealthReport;
use crate::models::audit::{AuditReport, AuditSeverity};
use crate::models::backup::BackupResult;
use crate::models::drift::SchemaDriftReport;
use crate::models::exporter::MetricsReport;
use crate::models::fix::FixReport;
use crate::models::health::{HealthReport, HealthStatus};
use crate::models::index::IndexMaintenanceReport;
use crate::models::inventory::InstanceInventory;
use crate::models::mask::DataMaskReport;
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

/// Render FixReport to stylized table.
pub fn render_fix_table(report: &FixReport) {
    println!(
        "\n{}",
        "SQL Server Automated Remediation Report".bold().cyan()
    );
    println!("Target Instance: {}", report.instance_name.yellow());
    println!(
        "Total Rules: {} | Applied: {} | Successful: {}",
        report.total_actions, report.applied_actions, report.successful_actions
    );

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec![
        "Rule ID",
        "Description",
        "Target",
        "Applied",
        "Status",
    ]);

    for a in &report.actions {
        let (status_str, color) = if a.success {
            ("✔ Success", Color::Green)
        } else {
            ("✖ Failed", Color::Red)
        };

        table.add_row(vec![
            Cell::new(&a.rule_id),
            Cell::new(&a.description),
            Cell::new(&a.target_object),
            Cell::new(if a.applied { "Yes" } else { "No (Script Only)" }),
            Cell::new(status_str).fg(color),
        ]);
    }

    println!("{}", table);
}

/// Render IndexMaintenanceReport to stylized table.
pub fn render_index_table(report: &IndexMaintenanceReport) {
    println!(
        "\n{}",
        "SQL Server Index & Statistics Maintenance".bold().green()
    );
    println!(
        "Database: {} | Analyzed Indexes: {} | Actions Recommended: {}",
        report.database_name.yellow(),
        report.total_indexes_analyzed,
        report.total_actions_recommended
    );

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec![
        "Table", "Index", "Frag %", "Pages", "Action", "Executed",
    ]);

    for item in &report.items {
        let action_color = match item.recommended_action {
            crate::models::index::IndexActionType::Rebuild => Color::Red,
            crate::models::index::IndexActionType::Reorganize => Color::Yellow,
            crate::models::index::IndexActionType::UpdateStats => Color::Cyan,
        };

        table.add_row(vec![
            Cell::new(format!("{}.{}", item.schema_name, item.table_name)),
            Cell::new(&item.index_name),
            Cell::new(format!("{:.1}%", item.fragmentation_percent)),
            Cell::new(item.page_count),
            Cell::new(item.recommended_action.to_string()).fg(action_color),
            Cell::new(if item.executed { "Yes" } else { "Dry Run" }),
        ]);
    }

    println!("{}", table);
}

/// Render AgHealthReport to stylized table.
pub fn render_ag_table(report: &AgHealthReport) {
    println!(
        "\n{}",
        "AlwaysOn Availability Group Health".bold().magenta()
    );
    println!(
        "AG Group: {} | Primary: {} | Status: {}",
        report.availability_group.yellow(),
        report.primary_replica.cyan(),
        report.overall_health.bold()
    );

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec![
        "Replica Name",
        "Role",
        "Mode",
        "Sync State",
        "Log Send Queue (KB)",
        "Redo Queue (KB)",
        "Est. Loss (s)",
        "Failover Ready",
    ]);

    for r in &report.replicas {
        let ready_color = if r.failover_ready {
            Color::Green
        } else {
            Color::Yellow
        };

        table.add_row(vec![
            Cell::new(&r.replica_name),
            Cell::new(&r.role),
            Cell::new(&r.availability_mode),
            Cell::new(r.sync_state.to_string()),
            Cell::new(r.log_send_queue_size_kb),
            Cell::new(r.redo_queue_size_kb),
            Cell::new(format!("{:.1}", r.estimated_data_loss_sec)),
            Cell::new(if r.failover_ready {
                "✔ Ready"
            } else {
                "✖ Not Ready"
            })
            .fg(ready_color),
        ]);
    }

    println!("{}", table);
}

/// Render SchemaDriftReport to stylized table.
pub fn render_drift_table(report: &SchemaDriftReport) {
    println!("\n{}", "SQL Server Schema Drift Analysis".bold().yellow());
    println!(
        "Target DB: {} | Reference: {} | Total Drift: {}",
        report.target_database.yellow(),
        report.reference_source.cyan(),
        report.drift_count.to_string().bold().red()
    );

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec!["Object Type", "Object Name", "Drift Type", "Details"]);

    for item in &report.items {
        let drift_color = match item.drift_type {
            crate::models::drift::DriftType::Added => Color::Green,
            crate::models::drift::DriftType::Removed => Color::Red,
            crate::models::drift::DriftType::Modified => Color::Yellow,
        };

        table.add_row(vec![
            Cell::new(&item.object_type),
            Cell::new(&item.object_name),
            Cell::new(item.drift_type.to_string()).fg(drift_color),
            Cell::new(&item.details),
        ]);
    }

    println!("{}", table);
}

/// Render MetricsReport to terminal.
pub fn render_exporter_table(report: &MetricsReport) {
    println!(
        "\n{}",
        "SQL Server Prometheus Telemetry Export".bold().cyan()
    );
    println!("Instance: {}", report.instance_name.yellow());

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec!["Metric Name", "Type", "Value", "Description"]);

    for m in &report.metrics {
        table.add_row(vec![
            Cell::new(&m.name),
            Cell::new(&m.metric_type),
            Cell::new(format!("{:.2}", m.value)),
            Cell::new(&m.help),
        ]);
    }

    println!("{}", table);
}

/// Render DataMaskReport to stylized table.
pub fn render_mask_table(report: &DataMaskReport) {
    println!("\n{}", "SQL Server PII Data Masking Report".bold().blue());
    println!(
        "Database: {} | Masked Columns: {}",
        report.database_name.yellow(),
        report.total_columns_masked
    );

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .set_content_arrangement(ContentArrangement::Dynamic);

    table.set_header(vec![
        "Table",
        "Column",
        "Mask Rule",
        "Rows Affected",
        "Executed",
    ]);

    for item in &report.items {
        table.add_row(vec![
            Cell::new(&item.table_name),
            Cell::new(&item.column_name),
            Cell::new(&item.mask_rule),
            Cell::new(item.rows_affected),
            Cell::new(if item.executed { "Yes" } else { "Script Only" }),
        ]);
    }

    println!("{}", table);
}
