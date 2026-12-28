# Security Policy

## Supported Versions

FinTrack-RustPy (`fintrack-rustpy`) is currently at version **`0.2.0`** on the `main` branch.

| Version / Branch | Supported |
| --- | --- |
| `0.2.x` (`main`) | Yes |
| `< 0.2.0` / older forks | No |

---

## Security Architecture & Known Boundaries

FinTrack-RustPy is designed as an offline-first local terminal application:
- **Offline-first with optional verified updates**: Normal financial workflows require zero internet connectivity and never transmit financial data, telemetry, or analytics. The optional **Settings → Updates** feature performs read-only HTTPS checks against official GitHub Releases (`Java-Mx/fintrack-rustpy`), verifies downloads against the release's `SHA256SUMS.txt` manifest before any execution, and rejects corrupted or mismatched files.
- **Database safety**: All SQL queries are parameterized via `rusqlite`, foreign-key enforcement (`PRAGMA foreign_keys = ON`) and WAL journaling are enabled, writes run in SQLite transactions, and restore operations validate `PRAGMA integrity_check`, `PRAGMA foreign_key_check`, schema version, and core tables before replacing the active database.
- **Input & export hardening**: Paths reject traversal (`..`) and control characters; text fields reject ANSI escape sequences, NUL bytes, and Unicode bidirectional override characters; financial amounts enforce exact integer minor units (`i64`) with overflow bounds (`MAX_AMOUNT_CENTS`); CSV exports neutralize leading formula characters (`=`, `+`, `-`, `@`, `\t`, `\r`).
- **Plaintext local storage**: FinTrack-RustPy does **not** currently encrypt the local SQLite database, backups, or CSV exports at rest. Protect your device with OS full-disk encryption (BitLocker, FileVault, or LUKS) and store backup files in private directories.

---

## Reporting a Vulnerability

Please do **not** report security vulnerabilities through public GitHub issues, pull requests, or discussions.

### Private Reporting Instructions

Report suspected vulnerabilities privately using **GitHub Private Vulnerability Reporting**:

1. Navigate to the repository's Security tab:
   `https://github.com/Java-Mx/fintrack-rustpy/security/advisories/new`
2. Provide as much detail as possible:
   - Affected file(s), module(s), or workflow.
   - Steps to reproduce or a minimal proof-of-concept test case.
   - Potential impact (e.g., data corruption, path traversal, terminal escape injection, financial calculation integrity).
   - Suggested remediation, if you have one.

If GitHub Security Advisories are unavailable, contact the maintainer (`@Java-Mx`) privately via GitHub (`https://github.com/Java-Mx`) to coordinate an encrypted or private channel.

---

## Expected Response Process

1. **Acknowledgement**: The maintainer aims to acknowledge private security reports within **72 hours**.
2. **Triage & Investigation**: We will validate the report, assess severity and impact on financial/data integrity, and confirm reproduction.
3. **Fix & Verification**: A fix and regression test will be developed privately before public disclosure.
4. **Disclosure & Update**: Once a fix is merged into `main` (and included in any future release), a security advisory and `CHANGELOG.md` entry will be published crediting the reporter (unless anonymity is requested).

---

## Security Update Practices

- Dependencies are monitored with [Dependabot](.github/dependabot.yml) for Cargo crates and GitHub Actions.
- Never commit secrets, personal databases (`*.sqlite3`), backups, or CSV exports to the repository.
