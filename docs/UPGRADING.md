# Upgrading FinTrack-RustPy

This guide explains how to safely upgrade **FinTrack-RustPy** (`Fintrack`) between releases — including upgrading an existing **Windows `v0.1.0`** installation to **`v0.2.0`** and using the built-in **Settings → Updates** updater for future releases (`v0.2.0+`).

---

## 1. Where Your Application and Data Live

FinTrack-RustPy keeps **program binaries strictly separate from your financial data** so upgrading or reinstalling never overwrites your ledger:

| Component | Default Location |
|---|---|
| **Windows Program Files (Per-User Installer)** | `%LOCALAPPDATA%\Programs\Fintrack\` (`Fintrack.exe`, PDF manuals, `.txt` guides) |
| **Windows Start Menu Shortcuts** | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Fintrack\` |
| **Windows Financial Database & Settings** | `%APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\finance.sqlite3` |
| **Windows Pre-Update & Manual Backups** | `%APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\finance-backup-*.sqlite3` |
| **Linux Financial Database & Settings** | `~/.local/share/personal-finance-manager/finance.sqlite3` |

> Note: Both transactions, loans/debtors, repayments, contributions, opening balances, period locks, reconciliations, accounting audit logs, and all user preferences (currency, theme, custom colours, keyboard shortcuts) are stored inside `finance.sqlite3`.

---

## 2. Upgrading from `v0.1.0` to `v0.2.0` (Windows)

### Can `v0.1.0` upgrade via `Settings → Updates`?
**No.** The in-app updater was introduced in **`v0.2.0`**, so an existing **`v0.1.0`** installation does not have an `Updates` section yet. You need **one manual upgrade** to `v0.2.0`. Once on `v0.2.0`, future stable releases can be checked, verified, and installed from **Settings → Updates**.

### Do I need to uninstall `v0.1.0` first?
**No.** Both `v0.1.0` and `v0.2.0` share the same per-user Inno Setup `AppId` (`{A7C5E8F1-4B92-4D31-8E6F-9A2C1D7B5E04}`) and install directory (`%LOCALAPPDATA%\Programs\Fintrack`). Running the `v0.2.0` installer upgrades the program files in place without requiring administrator privileges and without touching your financial database.

### Exact Upgrade Steps (Per-User EXE Installer)

1. **Back up your database (recommended):**
   - Open FinTrack `v0.1.0`, press **`M`** (Tools) → **Backup Database** (or **Settings → Backup → Create Backup Now**).
   - This creates a timestamped `finance-backup-YYYYMMDD-HHMMSS.sqlite3` snapshot in `%APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\`.
2. **Close FinTrack `v0.1.0` cleanly:**
   - Press **`Q`** (or close the terminal window) so `Fintrack.exe` is not running and SQLite checkpoints cleanly.
3. **Download `v0.2.0` from GitHub Releases:**
   - Go to [FinTrack-RustPy Releases (`v0.2.0`)](https://github.com/Java-Mx/fintrack-rustpy/releases/tag/v0.2.0).
   - Download:
     - `FinTrack-v0.2.0-Windows-x64-Setup.exe`
     - `FinTrack-v0.2.0-SHA256SUMS.txt`
4. **Verify the SHA-256 checksum in PowerShell:**
   ```powershell
   Get-FileHash .\FinTrack-v0.2.0-Windows-x64-Setup.exe -Algorithm SHA256
   Select-String -Path .\FinTrack-v0.2.0-SHA256SUMS.txt -Pattern 'Windows-x64-Setup\.exe'
   ```
   Confirm the 64-character hex hashes match identically before running the installer.
5. **Run `FinTrack-v0.2.0-Windows-x64-Setup.exe`:**
   - Follow the wizard (default path `%LOCALAPPDATA%\Programs\Fintrack`, per-user, no UAC admin prompt).
   - *(Note: Because the binary is currently unsigned, Windows SmartScreen may display an "Unknown publisher" notice — verify the SHA-256 hash in step 4 before clicking **More info → Run anyway**.)*
6. **Launch `Fintrack` `v0.2.0`:**
   - Confirm `v0.2.0` appears on the Homepage and under **Settings → About & Version**.
   - Verify all existing transactions, opening balances, themes, currency, and keyboard shortcuts are intact.

### Upgrading a Portable ZIP Edition (`v0.1.0` → `v0.2.0`)
1. Back up your database inside FinTrack (**Tools → Backup Database**) and close `Fintrack.exe`.
2. Download `FinTrack-v0.2.0-Windows-x64-Portable.zip` and verify its SHA-256 hash against `FinTrack-v0.2.0-SHA256SUMS.txt`.
3. Extract `Fintrack\` from the ZIP and replace the files in your portable folder.
   - If you use standard mode, your database remains untouched in `%APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\`.
   - If you use `Fintrack-Portable-LocalData.bat`, keep your existing `data\` subfolder intact and overwrite only the program/manual files.

### Upgrading on Linux (`.deb` Package)
1. Download `personal-finance-manager_0.2.0-1_amd64.deb` and `FinTrack-v0.2.0-SHA256SUMS.txt` from GitHub Releases.
2. Verify the checksum:
   ```bash
   sha256sum personal-finance-manager_0.2.0-1_amd64.deb
   grep '\.deb' FinTrack-v0.2.0-SHA256SUMS.txt
   ```
3. Install over the existing package:
   ```bash
   sudo apt install ./personal-finance-manager_0.2.0-1_amd64.deb
   ```
   Your database in `~/.local/share/personal-finance-manager/finance.sqlite3` is preserved automatically.

---

## 3. Future In-App Updates (`v0.2.0+` via `Settings → Updates`)

Starting in **`v0.2.0`**, FinTrack-RustPy includes a quiet, non-intrusive GitHub Releases updater:

1. **Quiet background detection:** On startup, FinTrack checks GitHub Releases (`Java-Mx/fintrack-rustpy`) in the background without displaying popups, modals, or toasts. If a newer stable release is available, a subtle dot (`Updates •`) appears next to **Updates** in the Settings sidebar until viewed.
2. **Checking & installing:**
   - Open **Settings (`S`) → Updates** (under `APPLICATION`).
   - Review the **Current Version**, **Latest Stable**, **Release Date**, **Package**, and **Release Notes**.
   - Click **Check for Updates** at any time to refresh manually.
   - When an update is available, click **Download and Install Update**, then click **Confirm Install**.
3. **Safety sequence performed automatically:**
   - Creates a verified pre-update SQLite backup (`finance-backup-pre-update-YYYYMMDD-HHMMSS.sqlite3`).
   - Downloads the release's `SHA256SUMS.txt` manifest and the platform-appropriate package over HTTPS with live progress.
   - Verifies the downloaded file's SHA-256 digest before accepting it (corrupted or mismatched files are immediately deleted and rejected).
   - **Windows (`.exe` installer):** Launches the verified installer (`/CLOSEAPPLICATIONS /RESTARTAPPLICATIONS`) and exits FinTrack cleanly so Windows never attempts to overwrite a running binary.
   - **Linux (`.deb` / archive) & Windows Portable ZIP:** Saves the verified file to your data directory's `updates/<tag>/` folder and shows the exact install command/path.

---

## 4. Database Migrations

- FinTrack-RustPy uses append-only, transactional SQLite migrations (`migrations/0001_initial.sql`, `migrations/0002_accounting_periods.sql`).
- Both `v0.1.0` and `v0.2.0` use schema version `2`, so upgrading from `v0.1.0` to `v0.2.0` opens your existing database directly with zero schema loss.
- Whenever a future release introduces a new migration, it runs inside an atomic SQLite transaction with `PRAGMA foreign_keys = ON`. If a migration fails, SQLite rolls back automatically and leaves your original database intact.

---

## 5. Rollback & Recovery Procedure

If an upgrade is interrupted or you need to revert to a previous version:

1. **Database rollback:**
   - Open **Tools (`M`) → Restore Latest Backup** (or **Settings → Restore → Restore Latest Backup**).
   - FinTrack validates the backup (`PRAGMA integrity_check`, `PRAGMA foreign_key_check`, schema version, and required tables), saves a safety snapshot (`finance.before-restore.sqlite3`), and restores cleanly.
   - Alternatively, close FinTrack and manually copy any `finance-backup-*.sqlite3` file over `finance.sqlite3` (removing stale `finance.sqlite3-wal` / `finance.sqlite3-shm` files first).
2. **Application rollback:**
   - Download the previous release's installer from [GitHub Releases](https://github.com/Java-Mx/fintrack-rustpy/releases), verify its SHA-256 hash, and run it.

---

## 6. Troubleshooting Common Upgrade Issues

| Symptom | Cause | Safe Resolution |
|---|---|---|
| `Unable to reach GitHub Releases (offline)` | No internet connection or firewall blocking `api.github.com` | Normal finance features continue working 100% offline. Retry **Check for Updates** when online, or download manually from GitHub Releases. |
| `GitHub API rate limit reached` | GitHub unauthenticated IP rate limit (60 req/hr) | Wait ~1 hour and click **Check for Updates** again, or download directly from GitHub Releases in your browser. |
| `SHA-256 checksum mismatch` | Interrupted or corrupted download | Do not run the file (FinTrack deletes it automatically). Retry **Download and Install Update**. |
| Installer reports `Fintrack.exe` is still running | Another terminal window still has FinTrack open | Close all running FinTrack terminals (`Q`) and click Retry in the installer. |
| Windows SmartScreen warning | Release binary is currently unsigned (no EV/OV Authenticode cert) | Verify the downloaded installer's SHA-256 hash against `FinTrack-v0.2.0-SHA256SUMS.txt` first; only proceed if it matches exactly. |
