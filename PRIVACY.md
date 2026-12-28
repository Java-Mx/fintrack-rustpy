# Privacy Policy — FinTrack-RustPy

**Last updated:** December 2026  
**Project:** FinTrack-RustPy (`Java-Mx/fintrack-rustpy`)

This policy explains accurately how the **FinTrack-RustPy** desktop terminal application handles your information based on the actual source code in this repository.

---

## 1. What Information FinTrack-RustPy Collects

**FinTrack-RustPy does not collect, harvest, or transmit any personal or financial data to the maintainer or any third party.**

FinTrack-RustPy operates entirely locally on your machine. When you run FinTrack-RustPy, the application does not require user registration, accounts, cloud sign-in, or an internet connection.

---

## 2. Financial Information You Enter

To provide personal finance management features, you may voluntarily enter and store the following data inside your local database:
- **Transactions**: Amounts, dates, transaction types (`Received`, `Paid`, `Lent`, `Borrowed`, repayments), descriptions, categories, and optional notes.
- **Debtors & Repayments**: Person names, principal amounts, repayment amounts, due dates, and repayment descriptions.
- **Contributions**: Contribution types, amounts, contributor/recipient names, descriptions, and settlement progress.
- **Accounting Periods**: Opening balances, period carry-forward records, balance reconciliations, lock status, and local accounting audit log entries.
- **Preferences**: Display currency, date/time formatting, theme preset and custom colours, density/hover/scroll preferences, and custom keyboard shortcuts.

---

## 3. Storage & Transmission Practices

- **Local-only storage**: All financial records listed above are stored exclusively on your local device in an SQLite database file (`finance.sqlite3`) inside your operating system's standard application-data directory:
  - Windows: `%APPDATA%\PersonalFinanceManager\PersonalFinanceManager\data\`
  - Linux: `~/.local/share/personal-finance-manager/`
  - macOS: `~/Library/Application Support/personal-finance-manager/`
- **No financial data transmission**: FinTrack-RustPy never uploads, syncs, or transmits your transactions, balances, settings, or database contents over any network.
- **Optional GitHub Releases update checks (`v0.2.0+`)**: In **Settings → Updates** (and via a quiet read-only check on startup), FinTrack-RustPy may query the public GitHub Releases API (`https://api.github.com/repos/Java-Mx/fintrack-rustpy/releases`) over HTTPS to check whether a newer stable release is published, and — only with your explicit confirmation — download a SHA-256-verified release package from GitHub. Normal finance features work 100% offline if no internet connection is present.
- **User-initiated local files**: When you explicitly run **Backup** or **Export CSV**, FinTrack-RustPy writes timestamped `.sqlite3` backup files or `.csv` files alongside your local database directory.

---

## 4. Third-Party Services, Analytics, Cookies & Tracking

- **Third-party services / integrations**: Public GitHub Releases API (`api.github.com` / `github.com`) is queried read-only for optional application update checks and user-confirmed package downloads; no financial data or personal accounts are ever sent.
- **Analytics & telemetry**: None. FinTrack-RustPy collects zero usage metrics, error telemetry, or crash reports.
- **Cookies & tracking**: Not applicable (FinTrack-RustPy is a native terminal application, not a web service).

> Note: Interacting with the source repository on GitHub (such as opening issues or downloading source code) is subject to [GitHub's Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

---

## 5. Security Practices & Important Limitations

- **Current implementation**:
  - Local SQLite files (`finance.sqlite3`, `finance-backup-*.sqlite3`, `finance.before-restore.sqlite3`) and exported `.csv` files are **stored unencrypted (plaintext) on disk**.
  - On Unix systems (Linux/macOS), FinTrack-RustPy applies owner-only file permissions (`0600`) to created database, backup, and CSV files. On Windows, files inherit your per-user `%LOCALAPPDATA%` directory ACLs.
  - FinTrack-RustPy does **not** currently implement application-level database encryption or end-to-end encryption. You should rely on operating-system full-disk encryption (BitLocker, FileVault, or LUKS) to protect local financial files.
- **Future intentions**: Passphrase-based encryption at rest is listed as a future roadmap item and is **not** currently implemented.

---

## 6. Data Retention, Control & Deletion

Because all data resides solely on your device, you have complete control over retention and deletion:
- **Export**: Export your transactions to CSV at any time from **Tools → Export Transactions CSV** or **Settings → Export**.
- **Backup & Restore**: Create or restore local snapshots at any time from **Tools** or **Settings**.
- **Complete Deletion**: Uninstalling the binary does not automatically erase your financial records. To permanently delete all FinTrack-RustPy data, delete the application-data directory shown in **Settings → Database Info** along with any backups or CSV exports you created.

---

## 7. Contact

If you have questions about this privacy policy or how FinTrack-RustPy handles local data, please open an issue at [github.com/Java-Mx/fintrack-rustpy/issues](https://github.com/Java-Mx/fintrack-rustpy/issues) or contact the maintainer (`@Java-Mx`) via GitHub.
