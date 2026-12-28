# FinTrack-Rustpy v0.2.0 — Release Notes (`FinTrack-Rustpy v0.2.0 — Currency Alignment, In-App Updates & History Editing`)

**Release Version:** `v0.2.0`  
**Platform:** Windows 10 / Windows 11 (64-bit x64) and Linux (x86_64)  
**Publisher:** Ashwin Chhawaniya (`Java-Mx`)  
**License:** MIT

## Highlights

- **Global Currency & Amount Alignment:** Shared Unicode-width-aware currency formatter (`MoneyColumnSpec` + `format_money_aligned`) keeps currency prefixes and right-aligned numeric values consistently aligned across Dashboard panels, summary cards, History, Contributions, Debtors, Reports, Month-End Review, Opening Balances, and Reconciliation — including negative amounts and varying currency symbol widths.
- **Quiet GitHub-Powered In-App Updater (`Settings → Updates`):** Checks GitHub Releases quietly in the background without intrusive popups or forced updates, displays a subtle sidebar indicator (`Updates •`) when a newer stable release is available, verifies downloads via `SHA256SUMS.txt`, backs up your SQLite database before updating, and safely hands off to the verified installer without overwriting a running Windows executable.
- **Editable Transaction History (`Edit Entry`):** Edit `Received` and `Paid` transactions directly from History using the shared transaction dialog (including `Received ↔ Paid` type switching, date changes across months, transactional in-place updates without duplication, immediate Dashboard/Reports refresh, and locked-period enforcement).
- **Windows & Linux CI Focus:** Streamlined GitHub Actions CI for Windows and Linux (`fmt`, `check`, `clippy`, `test`, `release`, Debian `.deb`, `RustSec`, `cargo-deny`, and `CodeQL`).

## Windows Distribution Artifacts

| Artifact | Purpose |
|---|---|
| `FinTrack-v0.2.0-Windows-x64-Setup.exe` | Per-user Windows installer (`%LOCALAPPDATA%\Programs\Fintrack`), no admin required, ordered folder layout (`Applications` → `PDFs` → `.txt`), monochrome uninstaller |
| `FinTrack-v0.2.0-Windows-x64.msix` | Least-privilege MSIX package (`JavaMx.FinTrackRustpy`, `runFullTrust` console app) |
| `FinTrack-v0.2.0-Windows-x64-Portable.zip` | Zero-install portable edition (`Fintrack\` folder) with optional local-data launcher |
| `FinTrack-v0.2.0-Official-Documentation.pdf` | Complete Official Product Documentation (Tw Cen MT, Inter, Consolas) |
| `FinTrack-v0.2.0-Installation-Guide.pdf` | Standalone Installation Guide |
| `FinTrack-v0.2.0-Troubleshooting-Guide.pdf` | Standalone Troubleshooting Guide |
| `FinTrack-v0.2.0-Developer-Reference.pdf` | Standalone Developer Reference |
| `FinTrack-v0.2.0-SHA256SUMS.txt` | Verified SHA-256 checksums for all release artifacts |

## Upgrading from `v0.1.0`

- Run `FinTrack-v0.2.0-Windows-x64-Setup.exe` (or use **Settings → Updates** on `v0.2.0+`). Your existing financial database in `%APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\finance.sqlite3` and settings are preserved automatically.

## Known Limitations (`v0.2.0`)

- Local SQLite database, backups, and CSV exports are stored unencrypted on disk.
- Pre-1.0 release (`0.2.0`); unsigned binaries may prompt Windows SmartScreen unless signed with a publicly trusted code-signing certificate.
- Installing the `.msix` package requires signing with a Windows-trusted certificate matching `CN=Ashwin Chhawaniya (Java-Mx)` (see `SIGNING_AND_VERIFICATION.md`).
