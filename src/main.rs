mod ag;
mod analyze;
mod audit;
mod backup;
mod blocking;
mod checkdb;
mod cli;
mod clone;
mod config;
mod drift;
mod exporter;
mod fix;
mod fleet;
mod health;
mod index;
mod inventory;
mod jobs;
mod mask;
mod models;
mod output;
mod patch;
mod report;
mod restore;
mod top;
mod utils;
mod workflow;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, ConfigAction, OutputFormatArg};
use config::loader::{load_config, save_config};
use models::ag::AgOptions;
use models::backup::{BackupOptions, BackupType};
use models::blocking::BlockingOptions;
use models::checkdb::CheckdbOptions;
use models::clone::CloneOptions;
use models::drift::DriftOptions;
use models::exporter::ExporterOptions;
use models::fix::FixOptions;
use models::fleet::FleetOptions;
use models::index::IndexOptions;
use models::jobs::{JobAction, JobOptions};
use models::mask::MaskOptions;
use models::restore::RestoreOptions;
use models::top::TopOptions;
use models::workflow::WorkflowOptions;
use output::formatter::{
    output_ag_report, output_audit_report, output_backup_result, output_blocking_report,
    output_checkdb_report, output_clone_report, output_drift_report, output_exporter_report,
    output_fix_report, output_fleet_report, output_health_report, output_index_report,
    output_inventory_report, output_job_report, output_mask_report, output_patch_advisory,
    output_restore_result, output_top_report, output_workflow_report, OutputFormat,
};
use report::excel::generate_inventory_excel;
use std::path::Path;
use tracing_subscriber::EnvFilter;
use utils::prompt::confirm_action;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize structured logging with tracing
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let cli = Cli::parse();

    // Determine output format
    let output_format = if cli.json {
        OutputFormat::Json
    } else if cli.yaml {
        OutputFormat::Yaml
    } else if cli.markdown {
        OutputFormat::Markdown
    } else if cli.html.is_some() {
        OutputFormat::Html
    } else {
        match cli.output {
            OutputFormatArg::Human => OutputFormat::Human,
            OutputFormatArg::Json => OutputFormat::Json,
            OutputFormatArg::Yaml => OutputFormat::Yaml,
            OutputFormatArg::Markdown => OutputFormat::Markdown,
            OutputFormatArg::Html => OutputFormat::Html,
        }
    };

    // Load configuration file
    let app_config = load_config(cli.config.as_deref())?;

    // Determine active profile
    let profile_name = cli
        .profile
        .as_deref()
        .or(app_config.default_profile.as_deref())
        .unwrap_or("default");

    let profile = app_config
        .profiles
        .get(profile_name)
        .cloned()
        .unwrap_or_default();

    let conn_config = profile.to_connection_config(
        cli.server.clone(),
        cli.database.clone(),
        cli.username.clone(),
        cli.password.clone(),
    );

    match cli.command {
        cli::Commands::Backup(args) => {
            let database = args
                .database
                .or_else(|| conn_config.database.clone())
                .unwrap_or_else(|| "AdventureWorks".to_string());

            let backup_file = args
                .file
                .unwrap_or_else(|| format!("/var/opt/mssql/data/{}.bak", database));

            let backup_type = match args.backup_type.to_lowercase().as_str() {
                "diff" | "differential" => BackupType::Differential,
                "log" => BackupType::Log,
                _ => BackupType::Full,
            };

            let opts = BackupOptions {
                database,
                backup_file,
                backup_type,
                compress: args.compress,
                copy_only: args.copy_only,
                checksum: args.checksum,
                description: args.description,
                encrypt: false,
                encryption_algorithm: None,
                encryptor_name: None,
                stats: 10,
            };

            let confirmed = confirm_action(
                &format!(
                    "Proceed with {} backup of database '{}' to file '{}'?",
                    opts.backup_type, opts.database, opts.backup_file
                ),
                cli.yes || cli.dry_run,
            )?;

            if !confirmed {
                println!("Backup operation cancelled by user.");
                return Ok(());
            }

            let result = backup::execute_backup(&conn_config, &opts, cli.dry_run).await?;
            output_backup_result(&result, output_format)?;
        }
        cli::Commands::Restore(args) => {
            let database = args
                .database
                .or_else(|| conn_config.database.clone())
                .unwrap_or_else(|| "RestoredDB".to_string());

            let backup_file = args
                .file
                .unwrap_or_else(|| format!("/var/opt/mssql/data/{}.bak", database));

            let opts = RestoreOptions {
                database: database.clone(),
                backup_file: backup_file.clone(),
                move_files: Vec::new(),
                replace: args.replace,
                recovery: !args.norecovery,
                verify_only: args.verify_only,
                header_only: args.header_only,
                file_list_only: args.file_list_only,
                auto_move_target_dir: args.auto_move_dir,
            };

            let prompt_msg = format!(
                "WARNING: Restore operation will overwrite/modify database '{}' from file '{}'. Continue?",
                opts.database, opts.backup_file
            );

            let confirmed = confirm_action(&prompt_msg, cli.yes || cli.dry_run)?;
            if !confirmed {
                println!("Restore operation cancelled by user.");
                return Ok(());
            }

            let result = restore::execute_restore(&conn_config, &opts, cli.dry_run).await?;
            output_restore_result(&result, output_format)?;
        }
        cli::Commands::Health(args) => {
            let target_db = args.database.as_deref().or(conn_config.database.as_deref());
            let report = health::run_health_checks(&conn_config, target_db).await?;
            output_health_report(&report, output_format, cli.html.as_deref())?;
        }
        cli::Commands::Audit(_args) => {
            let report = audit::run_security_audit(&conn_config).await?;
            output_audit_report(&report, output_format, cli.html.as_deref())?;
        }
        cli::Commands::Inventory(args) => {
            let inv = inventory::collect_inventory(&conn_config).await?;
            if let Some(ref excel_path) = args.excel {
                generate_inventory_excel(&inv, excel_path)?;
                println!("Exported inventory Excel file to {:?}", excel_path);
            }
            output_inventory_report(&inv, output_format, cli.html.as_deref())?;
        }
        cli::Commands::Patch(_args) => {
            let advisory = patch::check_patch_advisory(&conn_config).await?;
            output_patch_advisory(&advisory, output_format)?;
        }
        cli::Commands::Analyze(_args) => {
            let report = analyze::analyze_performance(&conn_config).await?;
            println!(
                "\nSQL Server Performance Analyzer Report ({})",
                report.instance_name
            );
            println!("Top Waits Captured: {}", report.top_waits.len());
            println!("Top CPU Queries Analyzed: {}", report.top_cpu_queries.len());
            for summary in &report.backup_summaries {
                println!("DB {}: {}", summary.database_name, summary.recommendation);
            }
        }
        cli::Commands::Fix(args) => {
            let opts = FixOptions {
                database: args.database.or_else(|| conn_config.database.clone()),
                rule: args.rule,
                script_out: args.script_out,
                auto_apply: args.auto_apply,
            };
            let report = fix::execute_fix(&conn_config, &opts, cli.dry_run).await?;
            output_fix_report(&report, output_format)?;
        }
        cli::Commands::Index(args) => {
            let opts = IndexOptions {
                database: args.database.or_else(|| conn_config.database.clone()),
                table: args.table,
                reorganize_threshold: args.reorganize_threshold,
                rebuild_threshold: args.rebuild_threshold,
                update_stats: args.update_stats,
                online: args.online,
            };
            let report = index::execute_index_maintenance(&conn_config, &opts, cli.dry_run).await?;
            output_index_report(&report, output_format)?;
        }
        cli::Commands::Ag(args) => {
            let opts = AgOptions {
                group_name: args.group,
                check_failover: args.check_failover,
            };
            let report = ag::check_ag_health(&conn_config, &opts).await?;
            output_ag_report(&report, output_format)?;
        }
        cli::Commands::Drift(args) => {
            let opts = DriftOptions {
                database: args.database.or_else(|| conn_config.database.clone()),
                reference_db: args.reference_db,
                schema_file: args.schema_file,
            };
            let report = drift::check_schema_drift(&conn_config, &opts).await?;
            output_drift_report(&report, output_format)?;
        }
        cli::Commands::ExportMetrics(args) => {
            let opts = ExporterOptions {
                listen_port: args.listen_port,
                interval_secs: args.interval_secs,
                once: args.once,
            };
            let report = exporter::run_exporter(&conn_config, &opts).await?;
            output_exporter_report(&report, output_format)?;
        }
        cli::Commands::Mask(args) => {
            let opts = MaskOptions {
                database: args.database.or_else(|| conn_config.database.clone()),
                table: args.table,
                column: args.column,
                mask_type: args.mask_type,
                dry_run: cli.dry_run,
            };
            let report = mask::execute_data_masking(&conn_config, &opts, cli.dry_run).await?;
            output_mask_report(&report, output_format)?;
        }
        cli::Commands::Workflow(args) => {
            let opts = WorkflowOptions {
                name: args.name,
                file: args.file,
            };
            let report = workflow::run_workflow(&conn_config, &opts).await?;
            output_workflow_report(&report, output_format)?;
        }
        cli::Commands::Checkdb(args) => {
            let opts = CheckdbOptions {
                database: args.database.or_else(|| conn_config.database.clone()),
                all_databases: false,
                physical_only: args.physical_only,
                no_infomsgs: args.no_infomsgs,
                tablock: args.tablock,
                estimate_only: args.estimate_only,
                sandbox_verify: args.sandbox,
            };
            let report = checkdb::run_checkdb(&conn_config, &opts).await?;
            output_checkdb_report(&report, output_format)?;
        }
        cli::Commands::Jobs(args) => {
            let action = match args.action.to_lowercase().as_str() {
                "failed" => JobAction::Failed,
                "disabled" => JobAction::Disabled,
                "history" => JobAction::History,
                "run" => JobAction::Run,
                "stop" => JobAction::Stop,
                _ => JobAction::List,
            };
            let opts = JobOptions {
                action,
                job_name: args.job_name,
                hours: args.hours,
            };
            let report = jobs::manage_jobs(&conn_config, &opts).await?;
            output_job_report(&report, output_format)?;
        }
        cli::Commands::Blocking(args) => {
            let opts = BlockingOptions {
                database: args.database.or_else(|| conn_config.database.clone()),
                min_duration_sec: args.min_duration,
            };
            let report = blocking::analyze_blocking(&conn_config, &opts).await?;
            output_blocking_report(&report, output_format)?;
        }
        cli::Commands::Top(args) => {
            let opts = TopOptions {
                watch: args.watch,
                interval_secs: args.interval,
                limit: args.limit,
            };
            let report = top::run_top(&conn_config, &opts).await?;
            output_top_report(&report, output_format)?;
        }
        cli::Commands::Clone(args) => {
            let opts = CloneOptions {
                source_database: args.source,
                target_database: args.target,
                auto_mask: args.auto_mask,
                shrink_log: args.shrink_log,
                fix_owner: args.fix_owner,
            };
            let report = clone::execute_clone(&conn_config, &opts, cli.dry_run).await?;
            output_clone_report(&report, output_format)?;
        }
        cli::Commands::Fleet(args) => {
            let profiles = if args.profiles.is_empty() {
                app_config.profiles.keys().cloned().collect()
            } else {
                args.profiles
            };
            let opts = FleetOptions {
                command_name: args.command_name,
                profiles,
                max_concurrency: args.max_concurrency,
            };
            let report = fleet::run_fleet(&app_config, &opts).await?;
            output_fleet_report(&report, output_format)?;
        }
        cli::Commands::Config(args) => match args.action {
            ConfigAction::Show => {
                let toml_str = toml::to_string_pretty(&app_config)?;
                println!("{}", toml_str);
            }
            ConfigAction::Init => {
                let target_path = Path::new("sqladmin.toml");
                if target_path.exists() && !cli.yes {
                    let confirmed =
                        confirm_action("sqladmin.toml already exists. Overwrite?", false)?;
                    if !confirmed {
                        println!("Configuration initialization cancelled.");
                        return Ok(());
                    }
                }
                save_config(&app_config, Some(target_path))?;
                println!(
                    "Initialized default configuration file at {:?}",
                    target_path
                );
            }
        },
    }

    Ok(())
}
