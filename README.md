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

## Getting Started & Usage Guide

Follow these step-by-step instructions to manage your Microsoft SQL Server database using `sqladmin`.

### Step 1: Make `sqladmin` Accessible

After building the release version (`cargo build --release`), your binary is compiled at `target/release/sqladmin`. You can run it directly or make it system-wide:

```bash
# Option A: Install binary system-wide (requires sudo)
sudo cp target/release/sqladmin /usr/local/bin/

# Option B: Add shell alias
alias sqladmin="$(pwd)/target/release/sqladmin"

# Verify binary version
sqladmin --version
```

---

### Step 2: Connection & Profile Configuration (TOML Settings)

`sqladmin` supports full TOML configuration files, profile management, environment variables, and CLI flag overrides.

#### Standard TOML Configuration File Locations
`sqladmin` automatically searches for a configuration file in the following order:
1. `./sqladmin.toml` (Current working directory)
2. `~/.config/sqladmin/config.toml` (User configuration directory)

---

#### Available Commands for Managing TOML Configuration

| Command / Option | Description |
| :--- | :--- |
| `sqladmin config init` | Initializes a default `sqladmin.toml` file in the current directory. |
| `sqladmin config show` | Displays the current active TOML configuration loaded from file or defaults. |
| `sqladmin -c <PATH>` or `--config <PATH>` | Specifies a custom path to a TOML configuration file (e.g. `sqladmin -c ~/.config/sqladmin/config.toml health`). |
| `sqladmin --profile <NAME>` | Selects a specific profile section from the TOML configuration (e.g. `sqladmin --profile prod health`). |

---

#### Sample Multi-Profile `sqladmin.toml` Structure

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

#### Executing Commands using TOML Profile Settings

When credentials are configured in your TOML file, you can run any subcommand without passing `-S`, `-U`, `-p`:

```bash
# 1. Use default profile set in sqladmin.toml
sqladmin health

# 2. Select a specific profile from TOML configuration
sqladmin --profile dev health
sqladmin --profile prod audit
sqladmin --profile prod inventory --excel inventory.xlsx
sqladmin --profile prod backup -d SalesDB -f "/var/opt/mssql/data/SalesDB_full.bak" -y
sqladmin --profile prod restore -d SalesDB -f "/var/opt/mssql/data/SalesDB_full.bak" --replace -y

# 3. Explicitly target a specific custom TOML file
sqladmin -c ~/.config/sqladmin/config.toml --profile prod health
```

---

#### Environment Variables Override
Credential environment variables take precedence over TOML settings: `SQLADMIN_SERVER`, `SQLADMIN_PORT`, `SQLADMIN_DATABASE`, `SQLADMIN_USER`, `SQLADMIN_PASSWORD`, `SQLADMIN_PROFILE`.

---

### Step 3: Run Database Health Checks

Evaluate database settings, recovery model, page verification, auto-growth, tempdb distribution, and backup freshness to generate a Health Score (0–100):

```bash
# View health report in terminal
sqladmin -S 192.168.1.100 -U sa -p 'YourPassword' -d SalesDB health

# Export interactive HTML health report
sqladmin -S 192.168.1.100 -U sa -p 'YourPassword' -d SalesDB health --html health_report.html
```

---

### Step 4: Perform a Security Audit

Audit instance security configurations (such as `xp_cmdshell`, CLR, `TRUSTWORTHY`, SA account status, Guest access, and TLS settings) to generate a Security Score:

```bash
sqladmin -S 192.168.1.100 -U sa -p 'YourPassword' audit
```

---

### Step 5: Perform Database Backups

`sqladmin` supports Full, Differential, and Transaction Log backups with compression, checksum verification, and dry-run preview mode.

```bash
# Full Database Backup (with confirmation prompt bypass -y)
sqladmin -S 192.168.1.100 -U sa -p 'YourPassword' -d SalesDB backup \
  -f "/var/opt/mssql/data/SalesDB_full.bak" \
  -t full \
  -y

# Preview T-SQL code without executing (--dry-run)
sqladmin -S 192.168.1.100 -U sa -p 'YourPassword' -d SalesDB backup \
  -f "/var/opt/mssql/data/SalesDB_full.bak" \
  --dry-run
```

---

### Step 6: Restore Database Backups

#### 1. Verify Backup File Metadata & Header Integrity
```bash
sqladmin -S 192.168.1.100 -U sa -p 'YourPassword' restore \
  -f "/var/opt/mssql/data/SalesDB_full.bak" \
  --verify-only
```

#### 2. Restore Database
```bash
sqladmin -S 192.168.1.100 -U sa -p 'YourPassword' restore \
  -d SalesDB \
  -f "/var/opt/mssql/data/SalesDB_full.bak" \
  --replace \
  -y
```

---

### Step 7: Inventory, Patch Advisories & Performance Analysis

#### Inventory Discovery (Export to Excel)
```bash
sqladmin -S 192.168.1.100 -U sa -p 'YourPassword' inventory --excel inventory.xlsx
```

#### Patch Advisory Check
```bash
sqladmin -S 192.168.1.100 -U sa -p 'YourPassword' patch
```

#### Performance Analyzer (Top Wait Stats & Expensive Queries)
```bash
sqladmin -S 192.168.1.100 -U sa -p 'YourPassword' analyze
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
