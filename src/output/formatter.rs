use crate::models::audit::AuditReport;
use crate::models::backup::BackupResult;
use crate::models::health::HealthReport;
use crate::models::inventory::InstanceInventory;
use crate::models::patch::PatchAdvisory;
use crate::models::restore::RestoreResult;
use crate::output::table::*;
use crate::report::html::{generate_audit_html, generate_health_html, generate_inventory_html};
use crate::report::markdown::{
    generate_audit_markdown, generate_health_markdown, generate_inventory_markdown,
};
use anyhow::Result;
use serde::Serialize;
use std::path::Path;
use tracing::info;

/// Supported output formats for CLI commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    #[default]
    Human,
    Json,
    Yaml,
    Markdown,
    Html,
}

/// Generic function to render serializable output in JSON or YAML.
pub fn render_serialized<T: Serialize>(data: &T, format: OutputFormat) -> Result<()> {
    match format {
        OutputFormat::Json => {
            let json_str = serde_json::to_string_pretty(data)?;
            println!("{}", json_str);
        }
        OutputFormat::Yaml => {
            let yaml_str = serde_yaml::to_string(data)?;
            println!("{}", yaml_str);
        }
        _ => {}
    }
    Ok(())
}

/// Handle backup output formatting.
pub fn output_backup_result(res: &BackupResult, format: OutputFormat) -> Result<()> {
    match format {
        OutputFormat::Human => render_backup_table(res),
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(res, format)?,
        OutputFormat::Markdown => {
            println!("# Backup Result");
            println!("- **Database:** `{}`", res.database);
            println!("- **Backup File:** `{}`", res.backup_file);
            println!("- **Type:** `{}`", res.backup_type);
            println!("- **Duration:** `{:.2}s`", res.duration_seconds);
            println!(
                "- **Status:** `{}`",
                if res.success { "SUCCESS" } else { "FAILED" }
            );
        }
        OutputFormat::Html => {
            info!("HTML output requested for backup result: {}", res.message);
            render_backup_table(res);
        }
    }
    Ok(())
}

/// Handle restore output formatting.
pub fn output_restore_result(res: &RestoreResult, format: OutputFormat) -> Result<()> {
    match format {
        OutputFormat::Human => render_restore_table(res),
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(res, format)?,
        OutputFormat::Markdown => {
            println!("# Restore Result");
            println!("- **Database:** `{}`", res.database);
            println!("- **Backup File:** `{}`", res.backup_file);
            println!("- **Duration:** `{:.2}s`", res.duration_seconds);
            println!(
                "- **Status:** `{}`",
                if res.success { "SUCCESS" } else { "FAILED" }
            );
        }
        OutputFormat::Html => {
            render_restore_table(res);
        }
    }
    Ok(())
}

/// Handle health report output formatting.
pub fn output_health_report(
    report: &HealthReport,
    format: OutputFormat,
    file_output: Option<&Path>,
) -> Result<()> {
    match format {
        OutputFormat::Human => render_health_table(report),
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
        OutputFormat::Markdown => {
            let path = file_output.unwrap_or_else(|| Path::new("health_report.md"));
            generate_health_markdown(report, path)?;
            println!("Markdown health report saved to {:?}", path);
        }
        OutputFormat::Html => {
            let path = file_output.unwrap_or_else(|| Path::new("health_report.html"));
            generate_health_html(report, path)?;
            println!("HTML health report saved to {:?}", path);
        }
    }
    Ok(())
}

/// Handle security audit output formatting.
pub fn output_audit_report(
    report: &AuditReport,
    format: OutputFormat,
    file_output: Option<&Path>,
) -> Result<()> {
    match format {
        OutputFormat::Human => render_audit_table(report),
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
        OutputFormat::Markdown => {
            let path = file_output.unwrap_or_else(|| Path::new("audit_report.md"));
            generate_audit_markdown(report, path)?;
            println!("Markdown security audit report saved to {:?}", path);
        }
        OutputFormat::Html => {
            let path = file_output.unwrap_or_else(|| Path::new("audit_report.html"));
            generate_audit_html(report, path)?;
            println!("HTML security audit report saved to {:?}", path);
        }
    }
    Ok(())
}

/// Handle instance inventory output formatting.
pub fn output_inventory_report(
    inv: &InstanceInventory,
    format: OutputFormat,
    file_output: Option<&Path>,
) -> Result<()> {
    match format {
        OutputFormat::Human => render_inventory_table(inv),
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(inv, format)?,
        OutputFormat::Markdown => {
            let path = file_output.unwrap_or_else(|| Path::new("inventory_report.md"));
            generate_inventory_markdown(inv, path)?;
            println!("Markdown inventory report saved to {:?}", path);
        }
        OutputFormat::Html => {
            let path = file_output.unwrap_or_else(|| Path::new("inventory_report.html"));
            generate_inventory_html(inv, path)?;
            println!("HTML inventory report saved to {:?}", path);
        }
    }
    Ok(())
}

/// Handle patch advisory output formatting.
pub fn output_patch_advisory(adv: &PatchAdvisory, format: OutputFormat) -> Result<()> {
    match format {
        OutputFormat::Human => render_patch_table(adv),
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(adv, format)?,
        OutputFormat::Markdown | OutputFormat::Html => render_patch_table(adv),
    }
    Ok(())
}

/// Handle fix remediation output formatting.
pub fn output_fix_report(
    report: &crate::models::fix::FixReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_fix_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle index maintenance output formatting.
pub fn output_index_report(
    report: &crate::models::index::IndexMaintenanceReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_index_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle AlwaysOn AG output formatting.
pub fn output_ag_report(
    report: &crate::models::ag::AgHealthReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_ag_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle schema drift output formatting.
pub fn output_drift_report(
    report: &crate::models::drift::SchemaDriftReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_drift_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle metrics exporter output formatting.
pub fn output_exporter_report(
    report: &crate::models::exporter::MetricsReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human => render_exporter_table(report),
        OutputFormat::Markdown | OutputFormat::Html => {
            println!("{}", report.prometheus_text);
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle PII data masking output formatting.
pub fn output_mask_report(
    report: &crate::models::mask::DataMaskReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_mask_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle workflow report output formatting.
pub fn output_workflow_report(
    report: &crate::models::workflow::WorkflowReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_workflow_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle DBCC CHECKDB report output formatting.
pub fn output_checkdb_report(
    report: &crate::models::checkdb::CheckdbReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_checkdb_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle SQL Agent jobs report output formatting.
pub fn output_job_report(
    report: &crate::models::jobs::JobReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_jobs_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle blocking chain report output formatting.
pub fn output_blocking_report(
    report: &crate::models::blocking::BlockingChainReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_blocking_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle live session top monitor report output formatting.
pub fn output_top_report(
    report: &crate::models::top::TopReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_top_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle database clone pipeline report output formatting.
pub fn output_clone_report(
    report: &crate::models::clone::CloneReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_clone_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}

/// Handle fleet execution report output formatting.
pub fn output_fleet_report(
    report: &crate::models::fleet::FleetReport,
    format: OutputFormat,
) -> Result<()> {
    match format {
        OutputFormat::Human | OutputFormat::Markdown | OutputFormat::Html => {
            render_fleet_table(report)
        }
        OutputFormat::Json | OutputFormat::Yaml => render_serialized(report, format)?,
    }
    Ok(())
}
