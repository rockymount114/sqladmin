use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

/// sqladmin - A modern, enterprise-grade SQL Server DBA Toolkit written in Rust.
#[derive(Parser, Debug)]
#[command(
    name = "sqladmin",
    author = "Antigravity Team",
    version,
    about = "Enterprise-grade Microsoft SQL Server DBA Toolkit",
    long_about = "sqladmin is a cross-platform command-line toolkit replacing PowerShell/T-SQL scripts with high-performance Rust native automation."
)]
pub struct Cli {
    /// SQL Server hostname or IP address
    #[arg(short = 'S', long, global = true, env = "SQLADMIN_SERVER")]
    pub server: Option<String>,

    /// SQL Server TCP Port
    #[arg(
        short = 'P',
        long,
        global = true,
        default_value = "1433",
        env = "SQLADMIN_PORT"
    )]
    pub port: u16,

    /// Target Database Name
    #[arg(short = 'd', long, global = true, env = "SQLADMIN_DATABASE")]
    pub database: Option<String>,

    /// SQL Server Login Username
    #[arg(short = 'U', long, global = true, env = "SQLADMIN_USER")]
    pub username: Option<String>,

    /// SQL Server Password
    #[arg(short = 'p', long, global = true, env = "SQLADMIN_PASSWORD")]
    pub password: Option<String>,

    /// Configuration profile name from sqladmin.toml
    #[arg(long, global = true, env = "SQLADMIN_PROFILE")]
    pub profile: Option<String>,

    /// Custom configuration file path
    #[arg(short = 'c', long, global = true)]
    pub config: Option<PathBuf>,

    /// Output format choice [human, json, yaml, markdown, html]
    #[arg(short = 'o', long, global = true, value_enum, default_value_t = OutputFormatArg::Human)]
    pub output: OutputFormatArg,

    /// Shortcut for JSON output
    #[arg(long, global = true)]
    pub json: bool,

    /// Shortcut for YAML output
    #[arg(long, global = true)]
    pub yaml: bool,

    /// Shortcut for Markdown output
    #[arg(long, global = true)]
    pub markdown: bool,

    /// Save HTML report to file path
    #[arg(long, global = true)]
    pub html: Option<PathBuf>,

    /// Dry run mode (generates T-SQL without executing)
    #[arg(long, global = true)]
    pub dry_run: bool,

    /// Automatic yes to confirmation prompts (non-interactive mode)
    #[arg(short = 'y', long, global = true)]
    pub yes: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputFormatArg {
    Human,
    Json,
    Yaml,
    Markdown,
    Html,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Perform database backups (Full, Differential, Transaction Log)
    Backup(BackupArgs),

    /// Restore database from backup files with move mapping options
    Restore(RestoreArgs),

    /// Run comprehensive SQL Server health checks & generate health score
    Health(HealthArgs),

    /// Perform security audit & generate security hardening score
    Audit(AuditArgs),

    /// Discover & collect instance metadata, database properties, and agent jobs
    Inventory(InventoryArgs),

    /// Evaluate installed SQL Server CU against latest Microsoft security advisories
    Patch(PatchArgs),

    /// Analyze SQL Server performance wait stats, top queries, and backup history
    Analyze(AnalyzeArgs),

    /// Manage sqladmin configuration file and profile settings
    Config(ConfigArgs),
}

#[derive(Args, Debug)]
pub struct BackupArgs {
    /// Database to backup
    #[arg(short = 'd', long)]
    pub database: Option<String>,

    /// Output backup file destination path
    #[arg(short = 'f', long)]
    pub file: Option<String>,

    /// Backup type: full, diff, log
    #[arg(short = 't', long, default_value = "full")]
    pub backup_type: String,

    /// Enable backup compression
    #[arg(long, default_value_t = true)]
    pub compress: bool,

    /// Perform copy-only backup
    #[arg(long)]
    pub copy_only: bool,

    /// Enable backup checksum verification
    #[arg(long, default_value_t = true)]
    pub checksum: bool,

    /// Description text for backup set
    #[arg(long)]
    pub description: Option<String>,
}

#[derive(Args, Debug)]
pub struct RestoreArgs {
    /// Target database name to restore into
    #[arg(short = 'd', long)]
    pub database: Option<String>,

    /// Source backup file path
    #[arg(short = 'f', long)]
    pub file: Option<String>,

    /// Overwrite existing database (WITH REPLACE)
    #[arg(long)]
    pub replace: bool,

    /// Leave database in NORECOVERY mode
    #[arg(long)]
    pub norecovery: bool,

    /// Move database data/log files to directory
    #[arg(long)]
    pub auto_move_dir: Option<String>,

    /// Verify backup file header integrity (RESTORE VERIFYONLY)
    #[arg(long)]
    pub verify_only: bool,

    /// Read backup header metadata (RESTORE HEADERONLY)
    #[arg(long)]
    pub header_only: bool,

    /// Read backup internal file list (RESTORE FILELISTONLY)
    #[arg(long)]
    pub file_list_only: bool,
}

#[derive(Args, Debug)]
pub struct HealthArgs {
    /// Specific database to audit health
    #[arg(short = 'd', long)]
    pub database: Option<String>,
}

#[derive(Args, Debug)]
pub struct AuditArgs {
    /// Minimum severity level filter: critical, high, medium, low, info
    #[arg(long)]
    pub min_severity: Option<String>,
}

#[derive(Args, Debug)]
pub struct InventoryArgs {
    /// Path to export inventory Excel file (.xlsx)
    #[arg(long)]
    pub excel: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct PatchArgs {
    /// Check for missing security updates
    #[arg(long, default_value_t = true)]
    pub check: bool,
}

#[derive(Args, Debug)]
pub struct AnalyzeArgs {
    /// Analyze wait statistics
    #[arg(long)]
    pub waits: bool,

    /// Analyze top expensive queries
    #[arg(long)]
    pub queries: bool,

    /// Analyze backup history and retention
    #[arg(long)]
    pub backups: bool,
}

#[derive(Args, Debug)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub action: ConfigAction,
}

#[derive(Subcommand, Debug)]
pub enum ConfigAction {
    /// Display current active configuration
    Show,

    /// Initialize a default sqladmin.toml config file
    Init,
}
