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
- **Automated Remediation (`fix`)**: Applies automated T-SQL fixes for health and security findings (`PAGE_VERIFY`, `AUTO_UPDATE_STATS`, `XP_CMDSHELL`, `TRUSTWORTHY`, `AUTO_SHRINK`) or exports remediation scripts.
- **Index & Statistics Maintenance (`index`)**: Automated fragmentation analysis, intelligent `REORGANIZE` vs `REBUILD WITH (ONLINE = ON)`, and statistics updating with sample/fullscan options.
- **AlwaysOn AG Health & Failover Readiness (`ag`)**: Evaluates replica synchronization state, log send queue size, redo queue size, estimated data loss, and synchronous failover readiness.
- **Schema Drift Detection (`drift`)**: Compares live database schemas against baseline snapshots or reference databases to highlight added, removed, or modified objects.
- **Prometheus Metrics Exporter (`export-metrics`)**: Exposes SQL Server metrics (`mssql_up`, `mssql_buffer_cache_hit_ratio`, `mssql_page_life_expectancy_seconds`, `mssql_batch_requests_per_sec`) in Prometheus exposition format.
- **PII Data Masking (`mask`)**: Anonymizes sensitive columns (email, phone, credit cards, SSN, hash) in development and staging environments.
- **Enterprise Reporting**: Built-in support for colorful terminal tables (`comfy-table`), JSON, YAML, Markdown reports, and interactive HTML dashboards.

---

## Installation & Requirements

### Prerequisites
- Rust 1.80+ (`rustc` & `cargo`)
- Linux/macOS/Windows, SQL Server connectivity

### Build from Source

```bash
# Clone repository
git clone https://github.com/rockymount114/sqladmin.git
cd sqladmin

# Build optimized release binary
cargo build --release

# The binary is compiled to ./target/release/sqladmin (NOT ./sqladmin)
./target/release/sqladmin --version
./target/release/sqladmin --help

# Make `sqladmin` available everywhere (choose one):
# Option A: Install to ~/.cargo/bin (recommended for dev)
cargo install --path .
# then reload shell env
source "$HOME/.cargo/env"
sqladmin --version

# Option B: Install system-wide
sudo cp target/release/sqladmin /usr/local/bin/
sqladmin --version

# Option C: Temporary alias for current shell
alias sqladmin="$(pwd)/target/release/sqladmin"
```

> If `cargo` is not found after installing Rust, run `source "$HOME/.cargo/env"` or log out/in.

---

## Getting Started & Usage Guide (TOML Settings)

When your connection details are configured in `sqladmin.toml` or `~/.config/sqladmin/config.toml`, you do not need to pass connection credentials (`-S`, `-U`, `-p`) for every command.

---

### Step 1: Make `sqladmin` Accessible

After building the release version (`cargo build --release`), your binary is compiled at `./target/release/sqladmin`. Running `sqladmin` without installing will invoke whatever version is installed in your system `$PATH`.

To make the new build accessible system-wide:

```bash
# Option A: Install binary into ~/.cargo/bin
cargo install --path .

# Option B: Install binary system-wide (requires sudo)
sudo cp target/release/sqladmin /usr/local/bin/

# Option C: Add shell alias in your current terminal
alias sqladmin="$(pwd)/target/release/sqladmin"

# Verify binary version
sqladmin --version
```

---

### Step 2: Configuration & Profile Setup (TOML)

`sqladmin` automatically loads configuration settings from:
1. `./sqladmin.toml` (Current working directory)
2. `~/.config/sqladmin/config.toml` (User configuration directory)

#### 1. TOML Management Commands
```bash
# Initialize a default sqladmin.toml file
sqladmin config init

# Display active loaded configuration
sqladmin config show

# View configuration from a specific path
sqladmin -c ~/.config/sqladmin/config.toml config show
```

#### 2. Sample `sqladmin.toml` with Multiple Profiles
```toml
default_profile = "prod"
output_format = "human"

[profiles.prod]
server = "192.168.1.100"
port = 1433
database = "SalesDB"
username = "sa"
password = "YourStrongPassword123!"
trust_cert = true
encrypt = false
timeout_seconds = 30

[profiles.dev]
server = "127.0.0.1"
port = 1433
database = "DevDB"
username = "sa"
password = "DevPassword123!"
trust_cert = true
encrypt = false
timeout_seconds = 30
```

---

### Step 3: Commands Reference (Powered by TOML Settings)

All commands below automatically utilize your stored TOML profile credentials.

#### 1. Config Management (`sqladmin config`)
```bash
# Initialize new sqladmin.toml
sqladmin config init

# Print current active profile configuration
sqladmin config show
```

#### 2. Health Checks (`sqladmin health`)
```bash
# Run health check using default profile
sqladmin health

# Run health check using specific TOML profile
sqladmin --profile dev health

# Run health check for specific DB and export HTML report
sqladmin --profile prod health -d SalesDB --html health_report.html
```

#### 3. Security Audit (`sqladmin audit`)
```bash
# Run security audit on default profile
sqladmin audit

# Audit production instance using named profile
sqladmin --profile prod audit

# Export security findings to JSON or HTML
sqladmin --profile prod audit --json
sqladmin --profile prod audit --html audit_report.html
```

#### 4. Database Backups (`sqladmin backup`)
```bash
# Full database backup (interactive prompt)
sqladmin backup -d SalesDB -f "/var/opt/mssql/data/SalesDB_full.bak"

# Full backup bypassing confirmation (-y) using prod profile
sqladmin --profile prod backup -d SalesDB -f "/var/opt/mssql/data/SalesDB_full.bak" -y

# Differential backup
sqladmin --profile prod backup -d SalesDB -f "/var/opt/mssql/data/SalesDB_diff.bak" -t diff -y

# Transaction log backup
sqladmin --profile prod backup -d SalesDB -f "/var/opt/mssql/data/SalesDB_log.trn" -t log -y

# Dry-run mode (Preview T-SQL without executing)
sqladmin --profile prod backup -d SalesDB --dry-run
```

#### 5. Database Restores (`sqladmin restore`)
```bash
# Verify backup file header integrity (RESTORE VERIFYONLY)
sqladmin restore -f "/var/opt/mssql/data/SalesDB_full.bak" --verify-only

# Restore database with replace
sqladmin --profile prod restore -d SalesDB -f "/var/opt/mssql/data/SalesDB_full.bak" --replace -y

# Restore with automatic file movement to target data folder
sqladmin --profile prod restore -d SalesDB_Test -f "/var/opt/mssql/data/SalesDB_full.bak" --auto-move-dir "/var/opt/mssql/data" --replace -y
```

#### 6. System & Database Inventory (`sqladmin inventory`)
```bash
# View instance inventory in terminal
sqladmin inventory

# Export inventory across instance to Excel spreadsheet (.xlsx)
sqladmin --profile prod inventory --excel instance_inventory.xlsx
```

#### 7. Patch Advisory (`sqladmin patch`)
```bash
# Check installed build against Microsoft CUs and security advisories
sqladmin patch
sqladmin --profile prod patch
```

#### 8. Performance Analyzer (`sqladmin analyze`)
```bash
# Analyze top wait statistics and expensive queries
sqladmin analyze
sqladmin --profile prod analyze
```

#### 9. Automated Remediation (`sqladmin fix`)
```bash
# Generate remediation T-SQL script for identified findings
sqladmin fix -d SalesDB --script-out fix.sql

# Auto-apply remediation rule directly
sqladmin --profile prod fix -d SalesDB --rule PAGE_VERIFY --auto-apply -y
```

#### 10. Index & Statistics Maintenance (`sqladmin index`)
```bash
# Analyze index fragmentation and generate defrag statements
sqladmin index -d SalesDB

# Run online index rebuild for indexes with >30% fragmentation
sqladmin --profile prod index -d SalesDB --rebuild-threshold 30.0 --online
```

#### 11. AlwaysOn Availability Group Health (`sqladmin ag`)
```bash
# Evaluate AG replica sync state and failover readiness
sqladmin ag -g AG-ProductionDB
```

#### 12. Schema Drift Detection (`sqladmin drift`)
```bash
# Compare live database schema against baseline file or reference DB
sqladmin drift -d SalesDB --reference-db StagingDB
sqladmin drift -d SalesDB --schema-file Baseline.json
```

#### 13. Prometheus Metrics Exporter (`sqladmin export-metrics`)
```bash
# Single-shot Prometheus metrics output
sqladmin export-metrics --once

# Expose metrics on HTTP port 9187
sqladmin export-metrics --listen-port 9187
```

#### 14. PII Data Masking (`sqladmin mask`)
```bash
# Preview data masking scripts for staging database
sqladmin mask -d DevDB --dry-run

# Mask sensitive columns directly
sqladmin --profile dev mask -d DevDB -t Customers -c EmailAddress --mask-type email -y
```

#### 15. DBA Workflow Automation (`sqladmin workflow`)
```bash
# Execute pre-configured nightly maintenance sequence
sqladmin workflow nightly

# Execute backup verification sequence
sqladmin workflow backup-verify
```

#### 16. DBCC CHECKDB Integrity Automation (`sqladmin checkdb`)
```bash
# Run integrity scan on database
sqladmin checkdb -d SalesDB

# Physical structure scan only
sqladmin checkdb -d SalesDB --physical-only

# Automated sandbox restore & CHECKDB verification workflow
sqladmin checkdb -d SalesDB --sandbox
```

#### 17. SQL Agent Job Management (`sqladmin jobs`)
```bash
# List all SQL Agent jobs and status
sqladmin jobs list

# Show failed jobs in last 24 hours
sqladmin jobs failed

# Run or stop a specific SQL Agent job
sqladmin jobs run -j "DBA - DailyBackup"
sqladmin jobs stop -j "DBA - DailyBackup"
```

#### 18. Blocking & Deadlock Chain Analysis (`sqladmin blocking`)
```bash
# Analyze active blocking chains and head blockers
sqladmin blocking

# Filter minimum wait threshold (seconds)
sqladmin blocking --min-duration 10
```

#### 19. Live Session Process Monitor (`sqladmin top`)
```bash
# Single-shot top active processes (CPU, Reads, Writes, Memory, Wait Type, Query Text)
sqladmin top

# Continuously monitor active sessions in terminal (watch mode)
sqladmin top --watch --interval 2 --limit 10
```

#### 20. Automated Database Clone Pipeline (`sqladmin clone`)
```bash
# Clone database pipeline (Backup -> Restore -> PII Mask -> Shrink Log -> Fix Owner)
sqladmin clone SalesDB DevDB --dry-run
```

#### 21. Multi-Server Fleet Orchestration (`sqladmin fleet`)
```bash
# Concurrently execute command across multi-server profiles defined in sqladmin.toml
sqladmin fleet health --profiles prod,dev,staging
```

#### 22. Target Custom Config Path (`-c` / `--config`)
If your TOML file is stored in a custom path (e.g. `~/.config/sqladmin/config.toml`):
```bash
sqladmin -c ~/.config/sqladmin/config.toml health
sqladmin -c ~/.config/sqladmin/config.toml --profile prod audit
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

## Troubleshooting

### 1. `cargo: command not found`

On Ubuntu 20.04, `apt install cargo` is very old (1.75.0). Use rustup for latest Rust 1.80+:

```bash
# Install rustup (official)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# Choose 1) Proceed with standard installation

# Activate in current shell
source "$HOME/.cargo/env"
cargo --version
rustc --version

# Build again
cargo build --release
```

Alternative quick install (older version):
```bash
sudo apt update
sudo apt install cargo build-essential pkg-config -y
```

### 2. Binary builds but `sqladmin: command not found`

After `cargo build --release`, the binary is at:
```
./target/release/sqladmin
```
**NOT** `./sqladmin` in the project root. Linux does not search current directory for commands unless you prefix with `./`.

```bash
# Wrong (from ~/sqladmin):
./sqladmin config show
# => -bash: ./sqladmin: No such file or directory

# Correct (from ~/sqladmin):
./target/release/sqladmin config show
./target/release/sqladmin --version
ls -lh target/release/sqladmin

# If you cd into target/release:
cd target/release
./sqladmin --version   # need ./
sqladmin --version     # fails unless installed to PATH
```

To install to PATH:

```bash
cargo install --path .   # installs to ~/.cargo/bin/
# or
sudo cp target/release/sqladmin /usr/local/bin/
```

### 3. `./sqladmin.toml: Permission denied`

`sqladmin.toml` is a config file, not an executable. Don't try to run it.

```bash
# Wrong
./sqladmin.toml
chmod +x sqladmin.toml

# Correct
cat sqladmin.toml
./target/release/sqladmin config show
nano sqladmin.toml
```

### 4. `target/` build artifacts explanation

When you see this after build:

```
target/release/
├── build/
├── deps/
├── libsqladmin.rlib
├── sqladmin*  (executable - this is your binary)
└── ...
```

The file with `*` and `rwxrwxr-x` is the runnable binary. `*.d` and `*.rlib` are intermediate build artifacts.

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
Repo at https://github.com/rockymount114/sqladmin
