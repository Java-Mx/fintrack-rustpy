<div align="center">

<img
  src="assets/branding/pixel-logo.svg"
  alt="FinTrack-RustPy"
  width="560"
/>

# FinTrack-RustPy

**Offline-first personal finance manager for the terminal — built in Rust with Ratatui, Crossterm, and SQLite**

*Keyboard & mouse driven · Exact integer minor-unit accounting · 100% local storage · Zero telemetry*

<!-- Build & Quality -->
[![CI](https://img.shields.io/github/actions/workflow/status/Java-Mx/fintrack-rustpy/ci.yml?branch=main&label=CI&logo=githubactions&logoColor=white&style=flat-square)](https://github.com/Java-Mx/fintrack-rustpy/actions/workflows/ci.yml)
[![Security Audit](https://img.shields.io/github/actions/workflow/status/Java-Mx/fintrack-rustpy/security.yml?branch=main&label=Security&logo=githubactions&logoColor=white&style=flat-square)](https://github.com/Java-Mx/fintrack-rustpy/actions/workflows/security.yml)
[![Release](https://img.shields.io/github/v/release/Java-Mx/fintrack-rustpy?style=flat-square&color=A371F7)](https://github.com/Java-Mx/fintrack-rustpy/releases/latest)
[![Dependabot](https://img.shields.io/badge/Dependabot-Enabled-025E8C?style=flat-square&logo=dependabot&logoColor=white)](.github/dependabot.yml)
[![License](https://img.shields.io/github/license/Java-Mx/fintrack-rustpy?style=flat-square&color=58A6FF)](LICENSE)

<!-- Technology & Platforms -->
[![Rust](https://img.shields.io/badge/Rust-Edition%202024-B7410E?style=flat-square&logo=rust&logoColor=white)](Cargo.toml)
[![Ratatui](https://img.shields.io/badge/Ratatui-0.30.2-58A6FF?style=flat-square&logo=rust&logoColor=white)](Cargo.toml)
[![SQLite](https://img.shields.io/badge/SQLite-Bundled%20%2B%20WAL-003B57?style=flat-square&logo=sqlite&logoColor=white)](migrations/)
[![Windows](https://img.shields.io/badge/Windows-Native-0078D6?style=flat-square&logo=windows11&logoColor=white)](docs/DEPLOYMENT.md)
[![Linux](https://img.shields.io/badge/Linux-Native%20%2F%20.deb-FCC624?style=flat-square&logo=linux&logoColor=black)](docs/DEPLOYMENT.md)
[![macOS](https://img.shields.io/badge/macOS-Native%20%2F%20.app-111827?style=flat-square&logo=apple&logoColor=white)](docs/DEPLOYMENT.md)

<!-- Repository Activity -->
[![Stars](https://img.shields.io/github/stars/Java-Mx/fintrack-rustpy?style=flat-square&color=A371F7)](https://github.com/Java-Mx/fintrack-rustpy/stargazers)
[![Forks](https://img.shields.io/github/forks/Java-Mx/fintrack-rustpy?style=flat-square&color=58A6FF)](https://github.com/Java-Mx/fintrack-rustpy/network/members)
[![Open Issues](https://img.shields.io/github/issues/Java-Mx/fintrack-rustpy?style=flat-square&color=E3B341)](https://github.com/Java-Mx/fintrack-rustpy/issues)
[![Last Commit](https://img.shields.io/github/last-commit/Java-Mx/fintrack-rustpy?style=flat-square&color=8B949E)](https://github.com/Java-Mx/fintrack-rustpy/commits/main)

<p>
  <a href="#overview">Overview</a> ·
  <a href="#key-features">Features</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#installation">Installation</a> ·
  <a href="#usage-guide">Usage</a> ·
  <a href="#architecture--project-structure">Architecture</a> ·
  <a href="#security--privacy">Security & Privacy</a> ·
  <a href="#contributing">Contributing</a>
</p>

</div>

---

## Overview

**FinTrack-RustPy** (repository: `fintrack-rustpy`, crate: `personal-finance-manager`) is an offline-first, terminal-native personal finance manager written entirely in Rust. It stores all records locally in a bundled SQLite database using exact signed 64-bit integer minor units (cents/paise) — avoiding floating-point rounding errors across cash-flow summaries, period carry-forwards, loan balances, and reconciliations.

FinTrack-RustPy keeps distinct financial concepts properly separated:
- **Income & Expenses** (`Received` / `Paid`) are tracked by their actual transaction date.
- **Lending, Borrowing & Repayments** maintain dedicated debtor/creditor records, outstanding balances, and overdue reminders without being misclassified as ordinary income or spending.
- **Contributions** (personal, from others, distributed, held, owed back) track shares and settlements separately from cash flow.
- **Accounting Periods** support month-end reviews, idempotent balance carry-forwards, opening balance management, balance reconciliation, period locking, and an append-only accounting audit log.

---

## Key Features

- **Minimalist Terminal Interface (`Ratatui` + `Crossterm`)**:
  - Borderless welcome homepage with pixel-art wordmark, unified compact 2-row top header and bottom footer strips, and responsive layouts tested from `80×24` to `160×50`.
  - Full mouse support (hover tracking, exact hitbox clicking, scroll wheel, dropdown & calendar date picking) paired with contextual keyboard navigation (`↑`/`↓`/`←`/`→`, `Tab`/`Shift+Tab`, `Enter`, `Esc`, and full mid-string UTF-8 text-cursor editing).
- **Dashboard & Ledger Views**:
  - Side-by-side `RECEIVED` and `PAID` panels with period totals, 6 financial summary cards (`Received`, `Paid`, `Net Cash Flow`, `Receivables`, `Liabilities`, `Transactions`), interactive date calendar, search, filter, and date sorting.
  - Dedicated `Transactions`, `Contributions`, `Debtors`, and `Reports` (`Monthly`, `Annual`, `Cash Flow`, `Loans`) workspaces with stack-based `← Back` navigation.
- **Transaction Entry, History Editing & Date Management**:
  - Centered transaction dialog (`Amount → Type → Category → Description → Date`) with intelligent auto-tab progression, dynamic `Person Name` & `Due Date` fields for lending, and an interactive reusable calendar component.
  - Direct **Edit Entry** support in Transaction History (including `Received ↔ Paid` type changes, date changes across months, transactional in-place updates without duplication, and locked-period enforcement).
  - Shared Unicode-width-aware currency alignment across all ledgers, summary cards, reports, and accounting dialogs.
- **Month-End Accounting Tools**:
  - Accessible from the Dashboard footer (`Tools`): **Month-End Review**, **Carry Forward Balance** (idempotent & auditable; never recorded as fresh income), **Opening Balances** (with effective date, required reason, and audit history), **Balance Reconciliation** (logs matched/discrepancy results without hidden adjustment entries), **Period Lock/Unlock**, **Financial Summary**, **Integrity Check**, **Backup**, **Restore**, and **CSV Export**.
- **Themes, Currency, Configurable Shortcuts & Quiet Updates**:
  - Centered two-panel **Settings** modal over a dimmed backdrop with **5 theme presets** (`Midnight Blue`, `Midnight Purple`, `Monochrome`, `Graphite`, `Deep Ocean`), **10 customizable colour slots**, and a live theme preview.
  - **8 configurable display currencies** (`INR`, `USD`, `EUR`, `GBP`, `JPY`, `CAD`, `AUD`, `AED`) with code or symbol formatting (changing display currency never mutates historical stored amounts).
  - **24 configurable keyboard shortcuts** with live key-combination recording (`Ctrl`, `Alt`, `Shift`, single keys, function keys), conflict detection, atomic persistence, and automatic hover-tooltip updates.
  - **Settings → Updates**: Quiet background check against official GitHub Releases (no popups or forced notifications, subtle `Updates •` sidebar indicator), semver comparison, SHA-256 verification, pre-update DB backup, and safe installer handoff.
- **Offline-First & Hardened Local Storage**:
  - Bundled SQLite with `PRAGMA foreign_keys = ON`, WAL journaling, append-only versioned migrations (`migrations/0001_initial.sql`, `migrations/0002_accounting_periods.sql`), safe backup/restore with pre-restore safety copies, path traversal rejection, control-character filtering, and CSV formula-injection neutralization.

---

## Screenshots

> Captures rendered directly from the live Ratatui frame buffer (`120×40`).

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/home.png" alt="FinTrack-RustPy Homepage" /><br />
      <sub><strong>Homepage</strong> — Borderless menu with pixel-art gradient wordmark</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/dashboard.png" alt="FinTrack-RustPy Dashboard" /><br />
      <sub><strong>Dashboard</strong> — Compact header/footer strips, RECEIVED/PAID ledgers & summary cards</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/new-transaction.png" alt="New Transaction Dialog" /><br />
      <sub><strong>New Transaction</strong> — Centered form with dropdown pickers and calendar selector</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/debtors.png" alt="Debtors Workspace" /><br />
      <sub><strong>Debtors</strong> — Receivables, liabilities, overdue tracking & repayment history</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/settings-themes.png" alt="Settings and Live Theme Preview" /><br />
      <sub><strong>Settings Modal</strong> — Theme presets, custom colour slots & live theme preview</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/tools-month-end.png" alt="Month-End Review Tool" /><br />
      <sub><strong>Accounting Tools</strong> — Month-end review, period locking & carry-forward workflow</sub>
    </td>
  </tr>
</table>

---

## Technology Stack

| Layer | Technology | Version / Notes |
| --- | --- | --- |
| Language | Rust | Edition `2024`, stable toolchain |
| Terminal UI | [`ratatui`](https://crates.io/crates/ratatui) | `0.30.2` (`crossterm` backend) |
| Terminal Events | [`crossterm`](https://crates.io/crates/crossterm) | `0.29.0` (raw mode, mouse capture, keyboard events) |
| Database | [`rusqlite`](https://crates.io/crates/rusqlite) | `0.44.0` (`bundled` SQLite + online `backup` API) |
| Dates & Time | [`chrono`](https://crates.io/crates/chrono) | `0.4.46` (`serde` feature) |
| OS App Paths | [`directories`](https://crates.io/crates/directories) | `6.0` (standard local app-data paths) |
| Error Handling | [`thiserror`](https://crates.io/crates/thiserror) | `2.0` |
| Test Isolation | [`tempfile`](https://crates.io/crates/tempfile) | `3.27` (dev-dependency) |

---

## Architecture & Project Structure

For a detailed technical breakdown of the database schema, accounting invariants, UI rendering pipeline, and event dispatch priority, see [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

```text
fintrack-rustpy/
├── Cargo.toml                          # Crate manifest, dependencies & cargo-deb metadata
├── Cargo.lock                          # Locked dependency graph
├── migrations/
│   ├── 0001_initial.sql                # Core tables: transactions, loans, repayments, contributions, categories, settings
│   └── 0002_accounting_periods.sql     # Period opening balances, reconciliations & accounting audit log
├── src/
│   ├── main.rs                         # Terminal setup, event loop, panic/exit restoration
│   ├── app.rs                          # Application state, modal-isolated keyboard/mouse routing & business workflows
│   ├── db.rs                           # SQLite repository, migrations, accounting engine, backup/restore & validation
│   ├── finance.rs                      # Exact minor-unit parsing/formatting & calendar date helpers
│   ├── keybindings.rs                  # 24 configurable keybindings, conflict checks & persistence
│   ├── models.rs                       # Domain models, Money minor-unit parser & MAX_AMOUNT_CENTS guard
│   └── ui/
│       ├── mod.rs                      # Root layout, z-ordered overlays & UI/frame regression tests
│       ├── theme.rs                    # 5 theme presets, 10 custom slots, spacing tokens & colour fallback
│       ├── components.rs               # Shared nav strip, buttons, tables, inputs, dropdowns, tooltips & KV helpers
│       ├── home.rs                     # Borderless welcome homepage
│       ├── dashboard.rs                # Dual RECEIVED/PAID panels, 6 summary cards & footer
│       ├── screens.rs                  # Transactions, Contributions, Debtors & Reports workspaces
│       ├── dialogs.rs                  # Form dialogs, pickers, delete & unsaved-changes confirmations
│       ├── calendar.rs                 # Reusable interactive terminal calendar
│       ├── settings.rs                 # Two-panel Settings modal, Live Theme Preview & shortcut recorder
│       ├── tools.rs                    # Tools menu & accounting utility dialogs
│       ├── logo.rs                     # Exact 29×3 pixel-art FINTRACK wordmark renderer
│       └── icons.rs                    # Terminal-safe single-width icon glyphs
├── packaging/
│   └── macos/build-app.sh              # macOS .app bundle packaging script
├── assets/
│   ├── branding/                       # GitHub pixel-logo SVG branding asset
│   └── screenshots/                    # Verified application screenshots
├── docs/
│   ├── ARCHITECTURE.md                 # System architecture, schema & accounting model
│   ├── DEVELOPMENT.md                  # Developer workflow, testing & migration guide
│   ├── DEPLOYMENT.md                   # Cross-platform builds & packaging instructions
│   └── UPGRADING.md                    # Upgrading from v0.1.0, in-app updates & rollback guide
└── .github/                            # CI workflow, Dependabot, issue & PR templates
```

---

## Prerequisites

- **Rust stable & Cargo** supporting **Rust Edition 2024** (`rustc --version` >= 1.85).
- **UTF-8 terminal emulator** with mouse support (recommended fonts: **JetBrains Mono**, with **Cascadia Code**, **Consolas**, or **DejaVu Sans Mono** as fallbacks; FinTrack-RustPy relies on the terminal's configured font).
- **Native C build toolchain** for compiling bundled SQLite (`rusqlite`):
  - **Windows**: MSVC Build Tools (recommended) or MinGW-w64 (for GNU targets).
  - **Linux**: C compiler (`gcc` / `clang`) and standard build essentials.
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`).

---

## Installation

Clone the repository and build from source:

```bash
git clone https://github.com/Java-Mx/fintrack-rustpy.git
cd fintrack-rustpy
cargo build --release
```

The compiled native binary is written to:
- **Windows**: `target\release\personal-finance-manager.exe`
- **Linux / macOS**: `target/release/personal-finance-manager`

To install into your local Cargo bin directory (`~/.cargo/bin`):

```bash
cargo install --path .
```

For `.deb` (Debian/Ubuntu) and macOS `.app` bundle packaging, see [`docs/DEPLOYMENT.md`](docs/DEPLOYMENT.md).

---

## Configuration & Environment Variables

FinTrack-RustPy requires **no external configuration files or environment variables** to run.

### Local Database Path

On first launch, FinTrack-RustPy initializes its SQLite database automatically in your operating system's standard application-data directory:

| Operating System | Default Database Location |
| --- | --- |
| **Windows** | `%APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\finance.sqlite3` |
| **Linux** | `~/.local/share/personal-finance-manager/finance.sqlite3` |
| **macOS** | `~/Library/Application Support/personal-finance-manager/finance.sqlite3` |

The active path is displayed inside **Settings → Database Info**.

### Environment Variables

| Variable | Scope | Purpose |
| --- | --- | --- |
| `COLORTERM` / `TERM` / `WT_SESSION` / `TERM_PROGRAM` | Runtime (read-only) | Standard terminal environment variables inspected for colour capability detection (`TrueColor`, `Ansi256`, `Basic16`). |
| `FINTRACK_DUMP_FRAMES` | Tests only (`cargo test`) | Optional directory path; when set during `cargo test`, exports rendered Ratatui frames for visual regression checks. Unused at runtime. |

---

## Development Setup

See [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) for the complete contributor workflow. Quick start:

```bash
git clone https://github.com/Java-Mx/fintrack-rustpy.git
cd fintrack-rustpy
rustup component add rustfmt clippy
```

---

## Running & Building

### Run in Development Mode

```bash
cargo run
```

### Build Release Binary

```bash
cargo build --release
```

---

## Testing

Run the full formatting, lint, compilation, and unit/integration test suite:

```bash
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

The test suite (`35` tests across `finance`, `db`, `keybindings`, `app`, and `ui`) verifies exact integer accounting, carry-forward idempotency, period locks, reconciliation, keyboard navigation, modal isolation, UTF-8 text-cursor editing, shortcut persistence across restarts, responsive layouts (`20×8` to `160×50`), and security hardening (path traversal, SQL parameterization, CSV formula neutralization, malformed backup rejection, and rollback atomicity).

---

## Usage Guide

### Navigation & Default Keyboard Shortcuts

All 24 shortcuts can be customized in **Settings → Keyboard Shortcuts** (with live key-combination capture, conflict checking, and reset-to-defaults). Hovering over buttons displays their currently configured shortcut.

| Default Key | Context | Action |
| --- | --- | --- |
| `↑` / `↓`, `Enter` | Homepage | Select `Dashboard`, `Settings`, or `Quit` |
| `←` / `→` | Dashboard / Secondary Pages | Switch `RECEIVED` ↔ `PAID` pane, or cycle page filter/view tabs |
| `Shift+←` / `Shift+→` | Workspace Screens | Previous / next month |
| `D`, `T`, `C`, `B`, `R`, `M`, `S`, `H` | Workspace Screens | Dashboard, Transactions, Contributions, Debtors, Reports, Tools, Settings, Home |
| `A` | Dashboard / Transactions / Debtors | Open `NEW TRANSACTION` dialog |
| `[` / `]` and `{` / `}` | Workspace Screens | Previous / next month and previous / next year |
| `/` / `O` / `Y` | Transactions | Search / toggle date sort order / toggle all history |
| `E` / `X` | Transactions | Edit / delete selected cash transaction |
| `N` / `U` | Contributions | Add / settle contribution |
| `L` / `W` / `P` | Debtors | Add debtor (lent) / record borrowing / record repayment |
| `Tab` / `Shift+Tab` | Global / Dialogs | Move focus between interactive controls |
| `Ctrl+Enter` | Dialogs / Settings | Validate and save |
| `Esc` | Dialogs / Screens | Cancel / close modal (prompts if Settings has unsaved changes) / go back |
| `Q` | Workspace / Homepage | Quit application |

### Data Safety, Backups & Exports

- **Backup**: Open **Tools → Backup Database** (or **Settings → Backup**) to create a timestamped `finance-backup-YYYYMMDD-HHMMSS.sqlite3` snapshot without overwriting existing files.
- **Restore**: Open **Tools → Restore Latest Backup** (or **Settings → Restore**) to validate integrity, foreign keys, schema version, and required tables, save a pre-restore safety copy (`finance.before-restore.sqlite3`), and restore cleanly.
- **CSV Export**: Open **Tools → Export Transactions CSV** (or **Settings → Export**) to write a timestamped RFC-4180 CSV with formula-injection neutralization.

---

## Security & Privacy

- **Offline-First & Zero Telemetry**: All personal finance workflows run 100% locally without internet access, and FinTrack-RustPy never uploads financial transactions, database contents, analytics, or telemetry. The optional **Settings → Updates** panel queries only official GitHub Releases (`api.github.com` / `github.com`) over HTTPS and verifies downloaded release packages with SHA-256 checksums before execution.
- **Database & Input Hardening**: Parameterized SQLite queries, `PRAGMA foreign_keys = ON`, WAL journaling, atomic transactions, safe path validation, control-character & bidi-override rejection, and bounded minor-unit arithmetic (`MAX_AMOUNT_CENTS`).
- **Important Encryption Notice**: The local SQLite database, backups, and CSV exports are **not encrypted at rest** by FinTrack-RustPy. Store backups privately and rely on OS full-disk encryption (such as BitLocker, FileVault, or LUKS) to protect local financial files.

Read [`SECURITY.md`](SECURITY.md) for vulnerability reporting and [`PRIVACY.md`](PRIVACY.md) for the full local data-handling policy.

---

## Roadmap

Planned future areas (not yet implemented):
- Optional passphrase-based database encryption at rest.
- Scheduled/recurring transaction templates.
- Budget targets and category-level variance reporting.
- CSV/OFX import wizard with preview and duplicate detection.
- Automated tagged binary releases via GitHub Releases.

---

## Known Limitations

- **No encryption at rest**: SQLite files, backups, and CSV exports are stored in plaintext in the OS application-data directory.
- **Terminal keyboard release protocol**: Terminals that do not support the Kitty keyboard protocol (`REPORT_EVENT_TYPES`, such as legacy Windows `conhost`) do not emit key-release events; shortcut capture automatically supports confirming via `Enter`, `Ctrl+Enter`, or clicking `Save`.
- **Single-currency ledger storage**: Changing the currency in Settings updates display formatting only and does not perform foreign-exchange conversion on stored historical figures.
- **Pre-1.0 release status**: Currently at `v0.2.0` (Windows installer, MSIX, Portable ZIP, and editorial PDF manuals published on GitHub Releases).

---

## Contributing

Contributions are welcome! Please read [`CONTRIBUTING.md`](CONTRIBUTING.md) before opening a pull request, and review [`GOVERNANCE.md`](GOVERNANCE.md) for project decision-making guidelines.

## Code of Conduct

This project follows the Contributor Covenant Code of Conduct. See [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) for details and reporting instructions.

## Security Reporting

Please do **not** report security vulnerabilities in public GitHub issues. Follow the private disclosure instructions in [`SECURITY.md`](SECURITY.md).

## Acknowledgements

FinTrack-RustPy builds on the Rust open-source ecosystem, including Ratatui, Crossterm, Rusqlite, Chrono, Directories, and Thiserror. See [`ACKNOWLEDGMENTS.md`](ACKNOWLEDGMENTS.md) for full credits.

## Maintainer & Support

- **Maintainer:** Ashwin Chhawaniya ([@Java-Mx](https://github.com/Java-Mx))
- **Support & Questions:** See [`SUPPORT.md`](SUPPORT.md) or open an issue on [GitHub Issues](https://github.com/Java-Mx/fintrack-rustpy/issues).

## License

Licensed under the [MIT License](LICENSE). Copyright (c) 2026 Ashwin Chhawaniya ([@Java-Mx](https://github.com/Java-Mx)).
