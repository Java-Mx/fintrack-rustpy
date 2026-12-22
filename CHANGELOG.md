# Changelog

All notable changes to **Finbit** (`fintrack-rustpy`) will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
once formal tagged releases begin.

## [Unreleased]

### Added
- **Terminal User Interface (`Ratatui` + `Crossterm`)**:
  - Minimalist, borderless welcome homepage featuring a centered `29×3` pixel-art blue-to-purple gradient wordmark.
  - Unified compact 2-row top header utility bar (`Home`, month/year/calendar selector, live local clock) and matching 2-row centered footer action bar.
  - Side-by-side `RECEIVED` and `PAID` Dashboard ledger panels with outer-border headings and 6 compact summary cards.
  - Dedicated `Transactions`, `Contributions`, `Debtors`, and `Reports` (`Monthly`, `Annual`, `Cash Flow`, `Loans`) workspaces with stack-based `← Back` navigation.
  - Centered `NEW TRANSACTION` dialog with intelligent auto-tab progression, dynamic `Person Name` and `Due Date` lending fields, dropdown pickers, and a reusable interactive terminal calendar.
- **Accounting Engine & Month-End Tools (`migrations/0002_accounting_periods.sql`)**:
  - Dashboard footer `Tools` modal with **Month-End Review**, idempotent **Carry Forward Balance**, **Opening Balances** management, **Balance Reconciliation**, **Period Lock/Unlock**, **Financial Summary**, **Transaction Integrity Check**, **Backup**, **Restore**, and **CSV Export**.
  - Append-only `period_balances`, `reconciliations`, and `accounting_audit_log` SQLite tables using exact signed 64-bit integer minor units.
- **Settings Modal, Theme Engine & Keybindings**:
  - Centered two-panel Settings modal over a dimmed backdrop with unsaved-changes guard (`Save` / `Discard` / `Cancel`).
  - 5 built-in theme presets (`Midnight Blue`, `Midnight Purple`, `Monochrome`, `Graphite`, `Deep Ocean`), 10 customizable colour slots, and a live theme preview.
  - 8 configurable display currencies (`INR`, `USD`, `EUR`, `GBP`, `JPY`, `CAD`, `AUD`, `AED`) with code/symbol toggle.
  - 24 configurable keyboard shortcuts with live key-combination capture, conflict validation, atomic persistence, and automatic hover-tooltip updates.
- **Keyboard Navigation & Security Hardening**:
  - Contextual `↑`/`↓`/`←`/`→` navigation across all screens and modals, strict modal keyboard isolation, and UTF-8 safe mid-string text-cursor editing (`Left`, `Right`, `Home`, `End`, `Backspace`, `Delete`).
  - Path traversal rejection, strict backup/restore schema & foreign-key verification, CSV formula-injection neutralization (CWE-1236), control-character & bidi-override filtering, `MAX_AMOUNT_CENTS` overflow bounds, and atomic settings batch writes.
- **Repository & Documentation Infrastructure**:
  - Comprehensive project, architecture, development, deployment, security, privacy, governance, support, and community documentation.
  - Cross-platform GitHub Actions CI workflow (Windows, Linux, macOS), Dependabot configuration, and issue/PR templates.
