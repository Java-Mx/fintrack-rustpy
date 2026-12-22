# Development Guide — FinTrack-RustPy

This guide covers setting up a local development environment, running tests, inspecting visual frames, and authoring safe database migrations for **FinTrack-RustPy** (`fintrack-rustpy`).

---

## 1. Toolchain Setup

Install stable Rust (Edition 2024 requires `rustc` >= 1.85) along with `rustfmt` and `clippy`:

```bash
rustup toolchain install stable
rustup component add rustfmt clippy
```

Platform C toolchains (required once for compiling bundled SQLite via `rusqlite`):
- **Windows**: Visual Studio Build Tools (C++ workload) or MinGW-w64.
- **Linux (Debian/Ubuntu)**: `sudo apt-get install build-essential`
- **macOS**: `xcode-select --install`

---

## 2. Daily Commands

```bash
# Run the interactive TUI in debug mode
cargo run

# Format all Rust files
cargo fmt --all

# Check formatting (CI gate)
cargo fmt --all -- --check

# Compile all targets without producing binaries
cargo check --all-targets

# Lint with warnings treated as errors (CI gate)
cargo clippy --all-targets -- -D warnings

# Run the complete unit and integration test suite
cargo test --all-targets
```

---

## 3. Test Suite Overview

Tests use isolated temporary directories (`tempfile::tempdir()`) and Ratatui's `TestBackend`, so running `cargo test` never touches your personal `finance.sqlite3` database:

- **`src/finance.rs`**: Money parsing, negative minor-unit formatting, overflow rejection, date validation.
- **`src/db.rs`**: Cash flow, loans/repayments, contributions, categories, backup/restore with safety copies, accounting carry-forward/opening-balance/reconciliation/period-lock suite, and security hardening (path traversal, SQL parameterization, CSV formula neutralization, ANSI/bidi control chars, malformed backup rejection, atomic batch rollback).
- **`src/keybindings.rs`**: Conflict-free defaults, custom binding persistence, and swapped/chained rebind survival across restarts.
- **`src/app.rs`**: Homepage navigation, auto-tab transaction forms, lending validation, calendar selection, navigation stack, currency & theme persistence, shortcut Save button & restart lifecycle, contextual arrow navigation, modal keyboard isolation, and UTF-8 text-cursor editing.
- **`src/ui/mod.rs`**: Compact header/footer height parity, exact hover hitboxes, outer-border headings, Settings modal centering & Live Theme Preview, zero green/red palette audit, responsive rendering (`20×8`, `80×24`, `100×30`, `120×40`, `160×50`), and optional visual frame export.

### Exporting Visual Verification Frames

Set `FINTRACK_DUMP_FRAMES` to a directory path before running `cargo test`:

```bash
# Linux / macOS
FINTRACK_DUMP_FRAMES=./tmp-frames cargo test export_visual_verification_frames

# PowerShell (Windows)
$env:FINTRACK_DUMP_FRAMES='.\tmp-frames'; cargo test export_visual_verification_frames
```

Each `.frame` file captures every terminal cell's foreground hex, background hex, bold/underline flags, and UTF-8 symbol for visual inspection or regression diffing. Do not commit temporary frame directories.

---

## 4. Adding a Database Migration

SQLite schema changes must remain strictly append-only:

1. Create `migrations/0003_<descriptive_name>.sql` (never modify `0001_initial.sql` or `0002_accounting_periods.sql`).
2. Embed it in `src/db.rs` using `include_str!("../migrations/0003_<descriptive_name>.sql")`.
3. Increment `CURRENT_SCHEMA_VERSION` in `src/db.rs`.
4. Add a `if version < 3 { ... }` transactional block inside `Database::migrate` that applies the SQL, inserts `3` into `schema_migrations`, and updates `PRAGMA user_version = 3`.
5. Add a migration & backup-restore test verifying that older databases upgrade cleanly without losing records.
