# sqladmin

> A modern, enterprise-grade SQL Server DBA Toolkit written in Rust.

`sqladmin` is an open-source command-line toolkit for Microsoft SQL Server Database Administrators, DevOps engineers, and Database Infrastructure teams. It replaces disparate PowerShell scripts, T-SQL snippets, and manual procedures with a unified, high-performance cross-platform Rust executable.

---

## Key Features

- **CLI-First Automation**: Fast, modern command line interface powered by `clap`.
- **Database Backup Engine**: Full, Differential, and Transaction Log backups with compression, checksum verification, copy-only, and dry-run SQL generation.
- **Automated Restore Engine**: Multi-file restore support, `WITH MOVE` path mapping, `RESTORE VERIFYONLY`, `RESTORE HEADERONLY`, and safety confirmation prompts.
- **Comprehensive Health Checks**: Evaluates Recovery Model, Page Verify (Checksum), Auto Growth/Shrink/Close settings, TempDB data file distribution, Backup freshness, and Virtual Log Files (VLFs) to calculate an instance Health Score (0–100).
- **Security Audit & Hardening**: Scans for high-risk configurations (`xp_cmdshell`, CLR strict security, Ole Automation, TRUSTWORTHY, SA account status, Guest access, TLS version) and generates a Security Score with remediation T-SQL scripts.
- **Inventory Discovery**: Scans SQL Server instances, hardware specifications (CPU/RAM), edition/CU level, database metadata, and SQL Agent jobs. Exports to Terminal, JSON, YAML, Markdown, HTML, and Excel (`.xlsx`).
- **Patch Advisor**: Evaluates installed build against Microsoft Cumulative Update (CU) and GDR security advisories, listing CVE mitigations, KB articles, and direct download links.
- **Performance Analyzer**: Analyzes top SQL wait statistics (`CXPACKET`, `PAGEIOLATCH`), expensive CPU queries, and backup retention ratios.
- **Enterprise Reporting**: Built-in support for colorful terminal tables (`comfy-table`), JSON, YAML, Markdown reports, and interactive HTML dashboards.

---

## Installation & Requirements

### Prerequisites
- Rust 1.80+ (`rustc` & `cargo`)

### Build from Source

```bash
# Clone repository
git clone https://github.com/your-org/sqladmin.git
cd sqladmin

# Build optimized release binary
cargo build --release

# The binary will be compiled to target/release/sqladmin
./target/release/sqladmin --version
```

---

## Getting Started

### 1. Configuration Setup

Initialize a default `sqladmin.toml` configuration file:

```bash
sqladmin config init
sqladmin config show
```

Sample `sqladmin.toml`:

```toml
default_profile = "default"

[profiles.default]
server = "localhost"
port = 1433
database = "master"
username = "sa"
password = "YourStrongPassword123!"
trust_cert = true
encrypt = false
timeout_seconds = 30
```

Environment variables can also be used to supply credentials:
- `SQLADMIN_SERVER`
- `SQLADMIN_PORT`
- `SQLADMIN_DATABASE`
- `SQLADMIN_USER`
- `SQLADMIN_PASSWORD`
- `SQLADMIN_PROFILE`

---

## Command Usage Examples

### Health Check Assessment

Run health checks on a database server and view the Health Score in terminal or generate an HTML report:

```bash
# Terminal output with colored status table
sqladmin health --server sql01 --database AdventureWorks

# Generate HTML report
sqladmin health --server sql01 --html health_report.html
```

### Security Audit

Perform a security hardening audit and export findings to JSON or HTML:

```bash
# Terminal view with security score
sqladmin audit --server sql01

# Export to JSON
sqladmin audit --server sql01 --json > security_audit.json

# Generate HTML security report
sqladmin audit --server sql01 --html audit_report.html
```

### Database Backup

Perform a full compressed database backup with checksum verification:

```bash
# Full backup (interactive confirmation)
sqladmin backup --server sql01 --database AdventureWorks --file /backups/AdventureWorks.bak

# Non-interactive mode (for cron/automation)
sqladmin backup --server sql01 --database AdventureWorks --file /backups/AdventureWorks.bak --yes

# Differential backup
sqladmin backup --server sql01 --database AdventureWorks --file /backups/Adv_diff.bak --type diff

# Dry-run (Print T-SQL statement without executing)
sqladmin backup --server sql01 --database AdventureWorks --file /backups/Adv.bak --dry-run
```

### Database Restore

Restore database from a backup file with safety verification:

```bash
# Verify backup header metadata
sqladmin restore --server sql01 --file /backups/AdventureWorks.bak --header-only

# Restore with automatic file movement to target directory
sqladmin restore --server sql01 --database AdventureWorks_Test --file /backups/AdventureWorks.bak --auto-move-dir /var/opt/mssql/data --replace --yes
```

### Instance Inventory

Collect instance specifications, database sizes, and SQL Agent jobs:

```bash
# View inventory in terminal
sqladmin inventory --server sql01

# Export complete inventory to Excel spreadsheet (.xlsx)
sqladmin inventory --server sql01 --excel sql_inventory.xlsx
```

### Patch Advisor

Check whether the SQL Server instance needs Cumulative Updates or security hotfixes:

```bash
sqladmin patch --server sql01
```

### Performance Analyzer

Capture wait statistics and top resource-consuming queries:

```bash
sqladmin analyze --server sql01
```

---

## Output Formats

Every command supports standard enterprise output choices:

| Flag | Description |
| --- | --- |
| `-o human` | Default colorful terminal table output |
| `--json` / `-o json` | Formatted JSON output |
| `--yaml` / `-o yaml` | Formatted YAML output |
| `--markdown` / `-o markdown` | GitHub-flavored Markdown document |
| `--html <FILE>` / `-o html` | Modern HTML dashboard report |

---

## Development & Testing

Run unit tests, formatting check, and lints:

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

---

## License

Distributed under the MIT License. See `LICENSE` for details.
