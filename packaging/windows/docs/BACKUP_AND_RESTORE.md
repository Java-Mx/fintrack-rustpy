# FinTrack-Rustpy v0.1.0 — Backup, Restore & Data Storage Guide

## Where Your Data Lives

FinTrack-Rustpy is strictly offline-first and stores all financial data in a local SQLite 3 database (WAL mode, foreign keys enforced, integer minor units):

- **Default Windows path:**
  `%APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\finance.sqlite3`
- **Custom override (optional):** Set the `FINTRACK_DATA_DIR` environment variable to a valid directory path without `..` traversal segments.
- **Inspect active path from terminal:**
  ```powershell
  FinTrack.exe --print-data-dir
  ```

## Creating a Verified Backup

1. Open **Settings** (`S` from Dashboard or Homepage).
2. Navigate to **DATA → Backup**.
3. Select **Create Timestamped Backup**.
4. FinTrack uses SQLite's online `Backup` API to write an atomic, timestamped snapshot:
   `finance-backup-YYYYMMDD-HHMMSS.sqlite3` in your data directory.
5. For off-machine resilience, copy that `.sqlite3` file to an encrypted drive or trusted external backup location.

## Restoring from a Backup

1. Open **Settings → DATA → Restore**.
2. Review the latest verified timestamped backup shown on screen.
3. Activate **Restore Latest Backup**.
4. Before overwriting anything, FinTrack automatically validates:
   - Regular file check (rejects symlinks/directories and traversal paths)
   - `PRAGMA integrity_check` (`ok`)
   - `PRAGMA foreign_key_check` (0 violations)
   - Supported schema version and required tables
5. FinTrack writes an automatic safety snapshot (`finance.before-restore.sqlite3`) before restoring, so you can always recover if needed.

## Exporting Transactions to CSV

1. Open **Settings → DATA → Export**.
2. Select **Export Transactions to CSV**.
3. FinTrack writes `fintrack-export-YYYYMMDD-HHMMSS.csv` with CSV formula-injection neutralization (leading `=`, `+`, `-`, `@` characters are escaped) and refuses to overwrite existing files.

## Privacy & Security Reminder

- Local SQLite files, backups, and CSV exports are stored **unencrypted at rest** on your local drive in `v0.1.0`.
- Protect your Windows user account with a strong password and consider enabling Windows BitLocker / Device Encryption on laptops.
- Never share `finance.sqlite3` in bug reports or public forums.
