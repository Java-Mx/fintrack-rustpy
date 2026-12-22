# FinTrack-Rustpy v0.1.0 — Windows Installation Guide

## System Requirements

- **Operating System:** Windows 10 (version 2004 / build 19041 or later) or Windows 11 (64-bit x64)
- **Terminal:** Windows Terminal (recommended) or Windows Console Host (`conhost.exe`) with UTF-8 and 24-bit color support
- **Recommended Font:** JetBrains Mono (fallbacks: Cascadia Code, Consolas, DejaVu Sans Mono)
- **Disk Space:** ~15 MB for application binaries and documentation, plus space for your SQLite financial ledger
- **Privileges:** Standard user account — **no administrator elevation required** for per-user installation or Portable mode

## Option 1: Per-User Windows Installer (`FinTrack-v0.1.0-Windows-x64-Setup.exe`)

1. Verify the SHA-256 checksum against `FinTrack-v0.1.0-SHA256SUMS.txt`:
   ```powershell
   Get-FileHash .\FinTrack-v0.1.0-Windows-x64-Setup.exe -Algorithm SHA256
   ```
2. Run `FinTrack-v0.1.0-Windows-x64-Setup.exe`.
3. Accept the MIT License and choose your install directory (default: `%LOCALAPPDATA%\Programs\Fintrack`).
4. Optionally check **Create a desktop shortcut for Fintrack**.
5. Click **Install**, then optionally check **Launch Fintrack** on completion.

### Installed Locations

- **Program files:** `%LOCALAPPDATA%\Programs\Fintrack\` (ordered cleanly: Applications → PDFs → `.txt` files)
- **Start Menu folder:** `Start Menu\Programs\Fintrack\`
  - `Fintrack` — application launcher
  - `Fintrack Uninstaller` — monochrome-branded safe uninstaller
  - `Manual - Official Documentation (PDF)`, `Manual - Installation Guide (PDF)`, `Manual - Troubleshooting Guide (PDF)`, `Manual - Developer Reference (PDF)`
  - `Readme - Installation Guide (.txt)`, `Readme - Backup and Restore (.txt)`, `Readme - License (.txt)`
- **User financial data (kept separate from program files):**
  `%APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\finance.sqlite3`

## Option 2: Portable Edition (`FinTrack-v0.1.0-Windows-x64-Portable.zip`)

1. Verify the SHA-256 checksum against `FinTrack-v0.1.0-SHA256SUMS.txt`.
2. Extract the ZIP archive to any writable folder (for example, `C:\Tools\FinTrack` or a USB drive).
3. Run `FinTrack.exe` directly — no installation or registry changes are made.
4. By default, Portable mode uses your standard user data directory (`%APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\finance.sqlite3`). To store data alongside the portable folder instead, launch via `Launch-Portable-LocalData.bat` or set:
   ```powershell
   $env:FINTRACK_DATA_DIR = "D:\MyPortableFinTrack\data"
   .\FinTrack.exe
   ```

## Option 3: MSIX Package (`FinTrack-v0.1.0-Windows-x64.msix`)

MSIX packages require a Windows-trusted code-signing certificate matching the manifest `Publisher` (`CN=Ashwin Chhawaniya (Java-Mx)`):
- **Production signed release:** Double-click `FinTrack-v0.1.0-Windows-x64.msix` or run `Add-AppxPackage .\FinTrack-v0.1.0-Windows-x64.msix`.
- **Unsigned / test-signed evaluation builds:** Windows intentionally blocks untrusted MSIX packages. See `Metadata\SIGNING_AND_VERIFICATION.md` for signing instructions with your own trusted certificate.

## Upgrading

Run the newer `FinTrack-vX.Y.Z-Windows-x64-Setup.exe` over your existing installation. Program files are updated cleanly while your financial database (`finance.sqlite3`) and backups remain untouched.

## Safe Uninstallation

Open **Start Menu → Fintrack → Fintrack Uninstaller** or **Windows Settings → Apps → Installed apps → Fintrack v0.1.0 → Uninstall**:
- **Option A (Recommended — Uninstall application only):** Removes binaries, shortcuts, and uninstall registration while keeping your financial database and backups intact.
- **Option B (Complete removal):** Displays the exact managed data directory and requires double confirmation before permanently deleting your local database and settings. External exports are never touched.
