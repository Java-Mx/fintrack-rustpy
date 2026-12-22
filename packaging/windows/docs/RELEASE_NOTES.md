# FinTrack-Rustpy v0.1.0 — Release Notes (`v0.1.0 - Initial Windows Release`)

**Release Version:** `v0.1.0`  
**Platform:** Windows 10 / Windows 11 (64-bit x64)  
**Publisher:** Ashwin Chhawaniya (`Java-Mx`)  
**License:** MIT

## Highlights

- **Offline-First Personal Finance Terminal:** Native Rust + Ratatui terminal UI with bundled SQLite 3 (WAL mode, foreign keys enforced, exact integer minor-unit arithmetic).
- **Minimalist FinTrack Midnight Design:** Borderless Homepage with pixel-art FINTRACK wordmark, unified compact utility header and action footer, centered Settings modal with 5 built-in themes + custom colour slots, and strict Blue/Purple/Yellow financial semantics.
- **Complete Accounting Modules:** Dashboard, Transaction History (search/filter/sort/edit/delete), Shared Contributions, Debtors & Liabilities with Repayments, Monthly Reports, and Accounting Tools (Month-End Review, Carry Forward Closing Balance, Period Lock/Unlock, Balance Reconciliation).
- **Customisable Keyboard Shortcuts:** Live key-combination capture (`Ctrl`, `Alt`, `Shift`, single keys) with conflict detection and persistence across restarts.
- **Safe Local Data Management:** Atomic SQLite online backups, verified backup restore with automatic safety snapshot, formula-safe CSV export, and safe per-user uninstallation with explicit user-data protection.

## Windows Distribution Artifacts

| Artifact | Purpose |
|---|---|
| `FinTrack-v0.1.0-Windows-x64-Setup.exe` | Per-user Windows installer (`%LOCALAPPDATA%\Programs\Fintrack`), no admin required, ordered folder layout (`Applications` → `PDFs` → `.txt`), monochrome uninstaller |
| `FinTrack-v0.1.0-Windows-x64.msix` | Least-privilege MSIX package (`JavaMx.FinTrackRustpy`, `runFullTrust` console app) |
| `FinTrack-v0.1.0-Windows-x64-Portable.zip` | Zero-install portable edition with optional local-data launcher |
| `FinTrack-v0.1.0-Documentation.pdf` | Complete 28-section Official User Manual |
| `FinTrack-v0.1.0-SHA256SUMS.txt` | Verified SHA-256 checksums for all release artifacts |

## Known Limitations (`v0.1.0`)

- Local SQLite database, backups, and CSV exports are stored unencrypted on disk.
- Pre-1.0 release (`0.1.0`); unsigned binaries may prompt Windows SmartScreen unless signed with a publicly trusted code-signing certificate.
- Installing the `.msix` package requires signing with a Windows-trusted certificate matching `CN=Ashwin Chhawaniya (Java-Mx)` (see `SIGNING_AND_VERIFICATION.md`).
