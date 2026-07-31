use crate::models::audit::AuditReport;
use crate::models::health::{HealthReport, HealthStatus};
use crate::models::inventory::InstanceInventory;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use tracing::info;

/// Render modern executive HTML report for Health Assessment.
pub fn generate_health_html(report: &HealthReport, output_path: &Path) -> Result<()> {
    info!("Generating HTML health report to {:?}", output_path);

    let mut rows = String::new();
    for item in &report.items {
        let status_badge = match item.status {
            HealthStatus::Ok => r#"<span class="badge badge-ok">✔ PASS</span>"#,
            HealthStatus::Warning => r#"<span class="badge badge-warn">⚠ WARN</span>"#,
            HealthStatus::Critical => r#"<span class="badge badge-critical">✖ FAIL</span>"#,
        };
        rows.push_str(&format!(
            "<tr><td><strong>{}</strong></td><td>{:?}</td><td>{}</td><td><code>{}</code></td><td><code>{}</code></td><td>{}</td></tr>\n",
            item.name, item.category, status_badge, item.current_value, item.expected_value, item.recommendation
        ));
    }

    let score_color = if report.overall_score >= 80 {
        "#10b981"
    } else if report.overall_score >= 60 {
        "#f59e0b"
    } else {
        "#ef4444"
    };

    let overall_score = report.overall_score;
    let instance_name = &report.instance_name;
    let timestamp = report.timestamp.to_rfc3339();
    let ok_cnt = report.summary_ok;
    let warn_cnt = report.summary_warning;
    let crit_cnt = report.summary_critical;

    let html = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"UTF-8\">\n<title>sqladmin Health Report ({instance_name})</title>\n\
        <style>\n\
        body {{ font-family: system-ui, sans-serif; background: #0f172a; color: #f8fafc; padding: 40px 20px; }}\n\
        .container {{ max-width: 1200px; margin: 0 auto; }}\n\
        .header {{ display: flex; justify-content: space-between; border-bottom: 2px solid #334155; padding-bottom: 20px; margin-bottom: 30px; }}\n\
        .brand {{ font-size: 28px; font-weight: 800; color: #38bdf8; }}\n\
        .score-card {{ background: #1e293b; border: 1px solid #334155; border-radius: 16px; padding: 24px; display: flex; align-items: center; justify-content: space-between; margin-bottom: 30px; }}\n\
        .score-circle {{ width: 100px; height: 100px; border-radius: 50%; background: conic-gradient({score_color} calc({overall_score} * 1%), #334155 0); display: flex; align-items: center; justify-content: center; }}\n\
        .score-inner {{ width: 80px; height: 80px; border-radius: 50%; background: #1e293b; display: flex; align-items: center; justify-content: center; font-size: 24px; font-weight: bold; color: {score_color}; }}\n\
        table {{ width: 100%; border-collapse: collapse; background: #1e293b; border-radius: 12px; overflow: hidden; border: 1px solid #334155; }}\n\
        th, td {{ padding: 16px; text-align: left; border-bottom: 1px solid #334155; }}\n\
        th {{ background-color: #0f172a; color: #94a3b8; font-size: 13px; text-transform: uppercase; }}\n\
        .badge {{ padding: 4px 10px; border-radius: 9999px; font-size: 12px; font-weight: 700; }}\n\
        .badge-ok {{ background-color: rgba(16, 185, 129, 0.2); color: #34d399; }}\n\
        .badge-warn {{ background-color: rgba(245, 158, 11, 0.2); color: #fbbf24; }}\n\
        .badge-critical {{ background-color: rgba(239, 68, 68, 0.2); color: #f87171; }}\n\
        code {{ background: #090d16; padding: 2px 6px; border-radius: 4px; font-size: 13px; color: #e2e8f0; }}\n\
        </style>\n</head>\n<body>\n<div class=\"container\">\n\
        <div class=\"header\"><div><div class=\"brand\">sqladmin health report</div><div>SQL Server DBA Assessment</div></div>\n\
        <div><div>Target: <strong>{instance_name}</strong></div><div style=\"color: #94a3b8\">{timestamp}</div></div></div>\n\
        <div class=\"score-card\"><div><h2 style=\"margin: 0;\">Health Score Overview</h2><p style=\"color: #94a3b8; margin: 4px 0 0 0;\">{ok_cnt} Passed | {warn_cnt} Warnings | {crit_cnt} Failures</p></div>\n\
        <div class=\"score-circle\"><div class=\"score-inner\">{overall_score}/100</div></div></div>\n\
        <h3>Check Findings Breakdown</h3>\n\
        <table><thead><tr><th>Check Name</th><th>Category</th><th>Status</th><th>Current</th><th>Expected</th><th>Recommendation</th></tr></thead>\n\
        <tbody>{rows}</tbody></table></div></body></html>"
    );

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, html)
        .with_context(|| format!("Failed to write HTML report to {:?}", output_path))?;
    Ok(())
}

/// Render modern executive HTML report for Security Audit.
pub fn generate_audit_html(report: &AuditReport, output_path: &Path) -> Result<()> {
    info!("Generating HTML audit report to {:?}", output_path);

    let mut rows = String::new();
    for item in &report.findings {
        let status_badge = if item.passed {
            r#"<span class="badge badge-ok">✔ PASSED</span>"#
        } else {
            r#"<span class="badge badge-critical">✖ FAILED</span>"#
        };
        rows.push_str(&format!(
            "<tr><td><code>{}</code></td><td><strong>{}</strong></td><td>{}</td><td>{}</td><td><code>{}</code></td><td>{}</td></tr>\n",
            item.check_id, item.title, item.severity, status_badge, item.current_setting, item.recommendation
        ));
    }

    let instance_name = &report.instance_name;
    let score = report.security_score;
    let timestamp = report.timestamp.to_rfc3339();

    let html = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"UTF-8\">\n<title>sqladmin Security Audit Report ({instance_name})</title>\n\
        <style>\n\
        body {{ font-family: system-ui, sans-serif; background: #0f172a; color: #f8fafc; padding: 40px 20px; }}\n\
        .container {{ max-width: 1200px; margin: 0 auto; }}\n\
        table {{ width: 100%; border-collapse: collapse; background: #1e293b; border-radius: 12px; overflow: hidden; }}\n\
        th, td {{ padding: 14px 18px; border-bottom: 1px solid #334155; text-align: left; }}\n\
        th {{ background: #020617; color: #94a3b8; font-size: 13px; text-transform: uppercase; }}\n\
        .badge {{ padding: 4px 10px; border-radius: 9999px; font-size: 12px; font-weight: 700; }}\n\
        .badge-ok {{ background-color: rgba(16, 185, 129, 0.2); color: #34d399; }}\n\
        .badge-critical {{ background-color: rgba(239, 68, 68, 0.2); color: #f87171; }}\n\
        code {{ background: #090d16; padding: 2px 6px; border-radius: 4px; color: #38bdf8; }}\n\
        </style>\n</head>\n<body>\n<div class=\"container\">\n\
        <h1>sqladmin Security Audit Report</h1>\n\
        <p>Target: <strong>{instance_name}</strong> | Score: <strong>{score}/100</strong> | Timestamp: {timestamp}</p>\n\
        <table><thead><tr><th>Check ID</th><th>Title</th><th>Severity</th><th>Status</th><th>Current Value</th><th>Recommendation</th></tr></thead>\n\
        <tbody>{rows}</tbody></table></div></body></html>"
    );

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, html)?;
    Ok(())
}

/// Render modern HTML report for Inventory assessment.
pub fn generate_inventory_html(inv: &InstanceInventory, output_path: &Path) -> Result<()> {
    info!("Generating HTML inventory report to {:?}", output_path);

    let mut db_rows = String::new();
    for db in &inv.databases {
        db_rows.push_str(&format!(
            "<tr><td><strong>{}</strong></td><td>{}</td><td>{}</td><td>{:.1} MB</td><td>{}</td></tr>\n",
            db.name, db.state, db.recovery_model, db.size_mb, db.compatibility_level
        ));
    }

    let server_name = &inv.server_name;
    let product_version = &inv.product_version;
    let product_level = &inv.product_level;
    let cpu_count = inv.total_cpu_count;
    let memory_gb = inv.total_memory_gb;

    let html = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"UTF-8\">\n<title>sqladmin Instance Inventory ({server_name})</title>\n\
        <style>\n\
        body {{ font-family: system-ui, sans-serif; background: #0f172a; color: #f8fafc; padding: 40px 20px; }}\n\
        .container {{ max-width: 1200px; margin: 0 auto; }}\n\
        table {{ width: 100%; border-collapse: collapse; background: #1e293b; border-radius: 12px; margin-top: 20px; }}\n\
        th, td {{ padding: 12px 16px; border-bottom: 1px solid #334155; text-align: left; }}\n\
        th {{ background: #020617; color: #94a3b8; font-size: 13px; text-transform: uppercase; }}\n\
        .grid {{ display: grid; grid-template-columns: repeat(3, 1fr); gap: 16px; margin-bottom: 30px; }}\n\
        .card {{ background: #1e293b; border: 1px solid #334155; border-radius: 12px; padding: 16px; }}\n\
        </style>\n</head>\n<body>\n<div class=\"container\">\n\
        <h1>sqladmin Instance Inventory</h1>\n\
        <div class=\"grid\">\n\
        <div class=\"card\"><div>Server Name</div><h3>{server_name}</h3></div>\n\
        <div class=\"card\"><div>SQL Version / Level</div><h3>{product_version} ({product_level})</h3></div>\n\
        <div class=\"card\"><div>Hardware Specs</div><h3>{cpu_count} Cores / {memory_gb:.1} GB RAM</h3></div>\n\
        </div>\n\
        <h2>Databases Overview</h2>\n\
        <table><thead><tr><th>Database Name</th><th>State</th><th>Recovery Model</th><th>Size (MB)</th><th>Compat Level</th></tr></thead>\n\
        <tbody>{db_rows}</tbody></table></div></body></html>"
    );

    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, html)?;
    Ok(())
}
