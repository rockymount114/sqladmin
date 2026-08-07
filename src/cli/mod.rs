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

    /// Perform automated remediation for health and security audit findings
    Fix(FixArgs),

    /// Perform index defragmentation and statistics updates
    Index(IndexArgs),

    /// Track AlwaysOn Availability Group health, replica sync, and failover readiness
    Ag(AgArgs),

    /// Detect database schema drift against baseline snapshot or reference source
    Drift(DriftArgs),

    /// Expose SQL Server metrics in Prometheus exposition format
    ExportMetrics(ExportMetricsArgs),

    /// Anonymize and mask sensitive PII database columns for staging environments
    Mask(MaskArgs),

    /// Execute automated multi-step DBA workflows
    Workflow(WorkflowArgs),

    /// Run DBCC CHECKDB integrity checks & sandbox verification
    Checkdb(CheckdbArgs),

    /// Manage SQL Server Agent jobs (list, failed, disabled, history, run, stop)
    Jobs(JobsArgs),

    /// Analyze active blocking chains, head blockers, and deadlock victims
    Blocking(BlockingArgs),

    /// Live active session process monitor (DBA top / htop)
    Top(TopArgs),

    /// Clone database pipeline (Backup -> Restore -> Mask -> Shrink -> Fix Owner)
    Clone(CloneArgs),

    /// Execute commands concurrently across multi-server infrastructure fleet
    Fleet(FleetArgs),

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

#[derive(Args, Debug)]
pub struct FixArgs {
    /// Specific database to apply remediation
    #[arg(short = 'd', long)]
    pub database: Option<String>,

    /// Rule ID to remediate (PAGE_VERIFY, AUTO_UPDATE_STATS, XP_CMDSHELL, TRUSTWORTHY, AUTO_SHRINK)
    #[arg(long)]
    pub rule: Option<String>,

    /// Output generated T-SQL script to file path
    #[arg(long)]
    pub script_out: Option<PathBuf>,

    /// Automatically execute remediation scripts directly against database
    #[arg(long)]
    pub auto_apply: bool,
}

#[derive(Args, Debug)]
pub struct IndexArgs {
    /// Target database name
    #[arg(short = 'd', long)]
    pub database: Option<String>,

    /// Target table name filter
    #[arg(short = 't', long)]
    pub table: Option<String>,

    /// Minimum fragmentation percentage to trigger REORGANIZE
    #[arg(long, default_value_t = 10.0)]
    pub reorganize_threshold: f64,

    /// Minimum fragmentation percentage to trigger REBUILD
    #[arg(long, default_value_t = 30.0)]
    pub rebuild_threshold: f64,

    /// Update outdated statistics
    #[arg(long, default_value_t = true)]
    pub update_stats: bool,

    /// Execute index rebuild with ONLINE = ON option
    #[arg(long, default_value_t = true)]
    pub online: bool,
}

#[derive(Args, Debug)]
pub struct AgArgs {
    /// AlwaysOn Availability Group name filter
    #[arg(short = 'g', long)]
    pub group: Option<String>,

    /// Perform failover readiness evaluation
    #[arg(long, default_value_t = true)]
    pub check_failover: bool,
}

#[derive(Args, Debug)]
pub struct DriftArgs {
    /// Target live database name
    #[arg(short = 'd', long)]
    pub database: Option<String>,

    /// Reference database name to compare against
    #[arg(long)]
    pub reference_db: Option<String>,

    /// Baseline schema snapshot file path (.json / .sql)
    #[arg(long)]
    pub schema_file: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct ExportMetricsArgs {
    /// HTTP listening port for Prometheus scraper
    #[arg(long, default_value_t = 9187)]
    pub listen_port: u16,

    /// Metrics scrape interval in seconds
    #[arg(long, default_value_t = 15)]
    pub interval_secs: u64,

    /// Perform single-shot metrics extraction without running server daemon
    #[arg(long, default_value_t = true)]
    pub once: bool,
}

#[derive(Args, Debug)]
pub struct MaskArgs {
    /// Database to mask
    #[arg(short = 'd', long)]
    pub database: Option<String>,

    /// Specific table to mask
    #[arg(short = 't', long)]
    pub table: Option<String>,

    /// Specific column to mask
    #[arg(short = 'c', long)]
    pub column: Option<String>,

    /// Masking rule algorithm: email, phone, credit_card, ssn, random, hash
    #[arg(long)]
    pub mask_type: Option<String>,
}

#[derive(Args, Debug)]
pub struct WorkflowArgs {
    /// Workflow name to execute (nightly, backup-verify, maintenance)
    #[arg(default_value = "nightly")]
    pub name: String,

    /// Custom workflow TOML/YAML definition file path
    #[arg(short = 'f', long)]
    pub file: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub struct CheckdbArgs {
    /// Target database name to check
    #[arg(short = 'd', long)]
    pub database: Option<String>,

    /// Check physical structure only (PHYSICAL_ONLY)
    #[arg(long)]
    pub physical_only: bool,

    /// Suppress informational messages (NO_INFOMSGS)
    #[arg(long)]
    pub no_infomsgs: bool,

    /// Obtain shared table locks (TABLOCK)
    #[arg(long)]
    pub tablock: bool,

    /// Estimate tempdb space required (ESTIMATEONLY)
    #[arg(long)]
    pub estimate_only: bool,

    /// Execute automated sandbox restore & checkdb verification workflow
    #[arg(long)]
    pub sandbox: bool,
}

#[derive(Args, Debug)]
pub struct JobsArgs {
    /// Action: list, failed, disabled, history, run, stop
    #[arg(default_value = "list")]
    pub action: String,

    /// Target SQL Agent job name (for run/stop)
    #[arg(short = 'j', long)]
    pub job_name: Option<String>,

    /// Hours filter for job history (default: 24)
    #[arg(long)]
    pub hours: Option<u32>,
}

#[derive(Args, Debug)]
pub struct BlockingArgs {
    /// Database filter
    #[arg(short = 'd', long)]
    pub database: Option<String>,

    /// Minimum blocking wait duration threshold in seconds (default: 5)
    #[arg(long, default_value_t = 5)]
    pub min_duration: u32,
}

#[derive(Args, Debug)]
pub struct TopArgs {
    /// Continuously refresh session monitor in terminal (watch mode)
    #[arg(long)]
    pub watch: bool,

    /// Refresh interval in seconds for watch mode (default: 2)
    #[arg(long, default_value_t = 2)]
    pub interval: u64,

    /// Max number of top active sessions to display (default: 20)
    #[arg(long, default_value_t = 20)]
    pub limit: usize,
}

#[derive(Args, Debug)]
pub struct CloneArgs {
    /// Source database name
    pub source: String,

    /// Target cloned database name
    pub target: String,

    /// Automatically run PII data masking on target database
    #[arg(long, default_value_t = true)]
    pub auto_mask: bool,

    /// Automatically shrink target transaction log file
    #[arg(long, default_value_t = true)]
    pub shrink_log: bool,

    /// Reset database owner to sa on target database
    #[arg(long, default_value_t = true)]
    pub fix_owner: bool,
}

#[derive(Args, Debug)]
pub struct FleetArgs {
    /// Command to execute across fleet (health, audit, inventory, patch)
    #[arg(default_value = "health")]
    pub command_name: String,

    /// List of target configuration profile names from sqladmin.toml
    #[arg(short = 'p', long, value_delimiter = ',')]
    pub profiles: Vec<String>,

    /// Maximum concurrent server connections
    #[arg(long, default_value_t = 10)]
    pub max_concurrency: usize,
}
