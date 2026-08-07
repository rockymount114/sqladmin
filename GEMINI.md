# GEMINI.md

# sqladmin

> A modern, enterprise-grade SQL Server DBA Toolkit written in Rust.

---

# Project Vision

**sqladmin** is an open-source command-line toolkit designed for Microsoft SQL Server Database Administrators.

The goal is to replace dozens of small PowerShell scripts, T-SQL snippets, and manual DBA tasks with a single, modern, cross-platform Rust application.

The project emphasizes:

- Performance
- Reliability
- Safety
- Automation
- Security
- Extensibility

This project is inspired by tools such as:

- kubectl
- git
- cargo
- az
- aws cli

The long-term objective is to become the "kubectl for SQL Server DBAs."

---

# Target Users

- SQL Server DBAs
- DevOps Engineers
- Database Engineers
- Cloud Database Administrators
- Infrastructure Teams
- MSSQL Consultants

---

# Design Principles

## 1. CLI First

Every feature must be accessible through the command line.

Example:

```bash
sqladmin backup
sqladmin restore
sqladmin health
sqladmin audit
sqladmin inventory
```

No GUI should be required.

GUI may become a separate project in the future.

---

## 2. Rust Native

Everything should be implemented in pure Rust whenever possible.

Avoid:

- PowerShell
- C#
- Python

unless absolutely necessary.

---

## 3. Safe by Default

Dangerous operations should always require confirmation.

Example:

```bash
sqladmin restore

Continue? (y/N)
```

---

## 4. Readable Output

Use colorful terminal output.

Example:

✔ Success

⚠ Warning

✖ Error

Support:

- colored
- comfy-table
- indicatif

---

## 5. Enterprise Ready

Every command should support:

- JSON output
- YAML output
- Markdown output
- HTML reports
- Logging

Example:

```bash
sqladmin health \
    --json

sqladmin health \
    --html report.html
```

---

# Core Modules

## Backup

Responsibilities:

- Full Backup
- Differential Backup
- Transaction Log Backup
- Compression
- Encryption
- Verify Backup
- Checksum
- Copy-only Backup

Example:

```bash
sqladmin backup \
    --server sql01 \
    --database AdventureWorks
```

---

## Restore

Features:

- Restore Database
- Move MDF/LDF Automatically
- Restore VerifyOnly
- Restore HeaderOnly
- Restore FileListOnly

Support:

- Interactive mode
- Silent mode

---

## Health Check

Checks include:

- Recovery Model
- Page Verify
- Auto Growth
- Auto Shrink
- Auto Close
- Compatibility Level
- TempDB Configuration
- Backup Status
- Database Owner
- VLF Count
- Fragmentation
- Corruption Indicators

Generate:

Health Score

Example:

95 / 100

---

## Security Audit

Checks:

- xp_cmdshell
- CLR
- Ole Automation
- Trustworthy
- Guest User
- SA Login
- SQL Browser
- Mixed Authentication
- TLS Version
- Weak Configuration

Generate:

Security Score

---

## Inventory

Discover SQL Server instances.

Collect:

- Version
- Edition
- CU Level
- CPU
- Memory
- Storage
- Databases
- AlwaysOn
- SQL Agent

Support exporting:

- CSV
- Excel
- Markdown

---

## Patch Advisor

Determine:

Installed:

SQL Server 2019 CU18

Recommend:

SQL Server 2019 CU32

Display:

- Latest CU
- Latest GDR
- CVEs
- Download Links
- KB Articles

---

## Performance Analyzer

Collect:

Top Waits

Blocking Sessions

Deadlocks

Top CPU Queries

Top IO Queries

Top Memory Queries

Missing Indexes

Unused Indexes

Plan Cache

Buffer Pool

TempDB Usage

Generate:

HTML Report

---

## Backup Analyzer

Analyze:

Backup History

Compression Ratio

Average Backup Time

Backup Growth

Missing Backups

Retention

---

## Log Analyzer

Analyze:

SQL ERRORLOG

Windows Event Log

Login Failures

Deadlocks

Disk Errors

I/O Errors

---

## Report Generator

Support:

HTML

Markdown

JSON

Excel

PDF (future)

---

## Automated Remediation (Fix)

Responsibilities:

- Auto-remediation of health and audit finding rules
- Dry-run script generation (`--script-out`)
- Execution of T-SQL fixes (`PAGE_VERIFY`, `AUTO_UPDATE_STATS`, `XP_CMDSHELL`, `TRUSTWORTHY`, `AUTO_SHRINK`)

---

## Index Maintenance (Index)

Responsibilities:

- Index fragmentation analysis
- Automated `REORGANIZE` vs `REBUILD WITH (ONLINE = ON)`
- Statistics updating with sample/fullscan options

---

## AlwaysOn AG Health (AG)

Responsibilities:

- Replica synchronization tracking
- Log send queue & redo queue monitoring
- Estimated data loss calculation
- Failover readiness scoring

---

## Schema Drift (Drift)

Responsibilities:

- DDL object comparison against baseline schema files or reference DBs
- Tracking added, removed, or modified tables, indexes, and stored procedures

---

## Prometheus Metrics Exporter (Export Metrics)

Responsibilities:

- Exposing SQL Server telemetry in Prometheus exposition format (`mssql_up`, `mssql_buffer_cache_hit_ratio`, `mssql_page_life_expectancy_seconds`, `mssql_batch_requests_per_sec`)
- CLI single-shot export and HTTP metric server daemon

---

## Data Masking (Mask)

Responsibilities:

- PII anonymization and masking (`email`, `phone`, `credit_card`, `ssn`, `random`, `hash`)
- Automated sanitization of development and staging environments

---

## Workflow Engine (Workflow)

Responsibilities:

- Multi-step DBA automation sequences (`nightly`, `backup-verify`, `maintenance`)
- TOML/YAML workflow plan execution with per-step timing and pass/fail reporting

---

## CHECKDB Automation (Checkdb)

Responsibilities:

- `DBCC CHECKDB` / `DBCC CHECKTABLE` execution with flags (`PHYSICAL_ONLY`, `NO_INFOMSGS`, `TABLOCK`, `ESTIMATEONLY`)
- Corruption reporting and repair recommendation
- Automated sandbox restore and verification workflow

---

## SQL Agent Job Management (Jobs)

Responsibilities:

- Querying `msdb.dbo.sysjobs`, `msdb.dbo.sysjobhistory`, `msdb.dbo.sysjobactivity`
- Actions: `list`, `failed`, `disabled`, `history`, `run`, `stop`

---

## Blocking & Deadlock Chain Analysis (Blocking)

Responsibilities:

- Head blocker, victim session, wait resource, and duration tracking via `sys.dm_exec_requests` & `sys.dm_os_waiting_tasks`

---

## Live Session Process Monitor (Top)

Responsibilities:

- Terminal `top`/`htop` process monitor for active SQL Server sessions (`CPU`, `Reads`, `Writes`, `Memory`, `Elapsed`, `Query Text`)
- Single-shot or continuous terminal watch mode

---

## Automated Database Clone Pipeline (Clone)

Responsibilities:

- End-to-end database replication pipeline: Backup -> Restore Target DB -> PII Data Masking -> Shrink Log -> Fix Owner

---

## Multi-Server Fleet Orchestration (Fleet)

Responsibilities:

- Concurrent multi-server command execution across infrastructure profiles using async Tokio join sets

---

# Future Modules

- AlwaysOn Dashboard
- Replication Analyzer
- Maintenance Plans
- Database Migration
- Login Migration
- Index Advisor
- Capacity Planning
- Query Store Analysis
- SQL Assessment API Integration

---

# Architecture

```
sqladmin
│
├── src
│   ├── backup
│   ├── restore
│   ├── audit
│   ├── health
│   ├── analyze
│   ├── inventory
│   ├── report
│   ├── patch
│   ├── config
│   ├── output
│   ├── models
│   ├── utils
│   └── cli
│
├── docs
├── templates
├── examples
├── tests
├── reports
└── Cargo.toml
```

---

# Recommended Rust Crates

CLI

- clap

Async

- tokio

SQL Server

- tiberius

Serialization

- serde
- serde_json
- serde_yaml

Configuration

- toml

Logging

- tracing

Terminal Colors

- owo-colors

Tables

- comfy-table

Progress Bars

- indicatif

Date Time

- chrono

Template Engine

- tera

Excel

- rust_xlsxwriter

HTTP

- reqwest

Testing

- rstest

---

# Coding Standards

## General

- Rust 2024 Edition
- cargo fmt
- cargo clippy
- zero warnings

---

## Functions

Functions should remain short.

Preferred:

< 100 lines

---

## Modules

Each module should have a single responsibility.

Avoid large files exceeding 500 lines.

---

## Error Handling

Never use:

```rust
unwrap()
expect()
```

outside tests.

Always return:

```rust
Result<T, anyhow::Error>
```

---

## Logging

Use tracing.

Never use println! for diagnostics.

---

## Documentation

Every public function must include Rust documentation.

Example:

```rust
/// Performs a full database backup.
pub async fn backup(...)
```

---

# Output Formats

Every command should support:

```
Human
JSON
YAML
Markdown
HTML
```

---

# Testing

Each module should include:

- Unit Tests
- Integration Tests

Target coverage:

>80%

---

# Git Strategy

Feature branches:

```
feature/backup

feature/audit

feature/health
```

Bug fixes:

```
fix/parser

fix/login
```

---

# AI Coding Guidelines

When generating code:

- Prefer idiomatic Rust.
- Avoid unsafe code.
- Favor composition over inheritance.
- Prefer async APIs.
- Use structured logging.
- Handle every error gracefully.
- Never silently ignore failures.
- Write tests alongside implementation.
- Keep modules cohesive and loosely coupled.
- Generate production-quality code rather than prototypes.

When implementing new commands:

1. Add the CLI definition.
2. Implement business logic.
3. Add unit tests.
4. Update documentation.
5. Add example usage.
6. Ensure `cargo fmt`, `cargo clippy`, and `cargo test` all pass.

---

# Long-Term Roadmap

Version 0.1

- Backup
- Restore
- Health
- Audit

Version 0.5

- Inventory
- Performance Analyzer
- HTML Reports

Version 1.0

- Patch Advisor
- Backup Analyzer
- Log Analyzer
- Plugin System

Version 2.0

- AlwaysOn
- Replication
- SQL Assessment
- Cloud Support
- REST API
- Web Dashboard

---

# Mission Statement

Build the best open-source SQL Server administration toolkit for modern DBAs using Rust.

The project should prioritize correctness, maintainability, security, performance, and an excellent command-line user experience while remaining approachable for contributors of all experience levels.