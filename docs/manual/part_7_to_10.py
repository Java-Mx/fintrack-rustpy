"""Parts VII, VIII, IX, and X: Security/Privacy, Technical Architecture,
Developer & Build Reference, and License/Support for FinTrack-Rustpy v0.1.0."""

from pdf_engine import (
    add_bullets,
    add_callout,
    add_code_block,
    add_diagram,
    add_h1,
    add_h2,
    add_p,
    add_part,
    add_table,
)
from diagrams import (
    draw_architecture_diagram,
    draw_backup_restore_diagram,
    draw_event_flow_diagram,
    draw_schema_er_diagram,
)


def append_part_7(story: list, styles: dict, first_part: bool = False) -> None:
    add_part(story, "Part VII", "Security, Privacy, and Data Protection", "part-7", styles, page_break=not first_part)

    add_h1(story, "7.1 Offline-First Privacy Model", "sec-7-1", styles)
    add_p(
        story,
        "FinTrack-Rustpy is architected as a strictly offline local application. Source audit confirms the "
        "crate dependency graph (<font name='Consolas' size='9'>Cargo.toml</font>) includes zero HTTP clients, "
        "zero networking crates, zero telemetry SDKs, and zero crash-upload agents. No financial figures, "
        "categories, person names, file paths, or usage metrics ever leave your computer.",
        styles,
    )

    add_h1(story, "7.2 Local Data Protection and Storage Boundaries", "sec-7-2", styles)
    add_callout(
        story,
        "Honest Encryption & Access-Control Disclosure (v0.1.0)",
        "FinTrack-Rustpy v0.1.0 does NOT implement SQLCipher database encryption, password login, or application-level "
        "authentication. The SQLite database (finance.sqlite3), timestamped backups, and CSV exports are stored as "
        "plaintext files inside your Windows user profile. Protecting device-level access via Windows login security "
        "and BitLocker / Device Encryption is the user's responsibility.",
        styles,
        warn=True,
    )
    add_table(
        story,
        ["Asset", "Windows Path &amp; Protection"],
        [
            ("Program Binaries", "%LOCALAPPDATA%\\Programs\\FinTrack\\ (per-user; separate from financial records)."),
            ("Active Ledger &amp; Settings", "%APPDATA%\\PersonalFinanceManager\\PersonalFinanceManager\\data\\<br/>finance.sqlite3 (all app preferences, themes, shortcuts, and ledger tables reside in SQLite)."),
            ("Backups &amp; Safety Copies", "Stored in the same data directory as finance-backup-*.sqlite3 and finance.before-restore.sqlite3. Copy important snapshots to encrypted offline storage."),
            ("CSV Exports", "Stored as fintrack-export-*.csv with spreadsheet formula-injection neutralization (leading =, +, -, @ prefixed safely) and refusal to overwrite existing files."),
            ("File Permissions", "Inherits Windows user-profile ACLs on Windows; explicitly sets owner-only 0o600 permissions on Unix platforms."),
        ],
        [44, 122],
        styles,
    )

    add_h1(story, "7.3 Data Integrity and Defensive Input Validation", "sec-7-3", styles)
    add_bullets(
        story,
        [
            "<b>Parameterized SQL only:</b> Every query in <font name='Consolas' size='9'>src/db.rs</font> uses bound parameters (<font name='Consolas' size='9'>rusqlite::params!</font>), preventing SQL injection.",
            "<b>Relational &amp; atomic enforcement:</b> <font name='Consolas' size='9'>PRAGMA foreign_keys = ON</font>, <font name='Consolas' size='9'>journal_mode = WAL</font>, SQLite <font name='Consolas' size='9'>CHECK</font> constraints, and explicit multi-statement transactions ensure partial writes roll back cleanly on failure.",
            "<b>Path &amp; text validation:</b> <font name='Consolas' size='9'>validate_safe_path</font> rejects empty paths, control characters, and parent traversal (<font name='Consolas' size='9'>..</font>). <font name='Consolas' size='9'>sanitize_text</font> enforces length caps (40–500 chars) and strips/rejects control characters.",
            "<b>Restore verification:</b> Every restore checks regular-file metadata, <font name='Consolas' size='9'>PRAGMA integrity_check</font>, <font name='Consolas' size='9'>PRAGMA foreign_key_check</font>, schema version bounds, and required table presence before creating <font name='Consolas' size='9'>finance.before-restore.sqlite3</font>.",
            "<b>Terminal safety:</b> Panic hook restores raw mode and alternate screen so terminal sessions are not left corrupted.",
        ],
        styles,
    )

    add_h1(story, "7.4 Package Integrity, Signing, and Safe Data Deletion", "sec-7-4", styles)
    add_bullets(
        story,
        [
            "<b>SHA-256 checksums:</b> Every release ships <font name='Consolas' size='9'>FinTrack-v0.1.0-SHA256SUMS.txt</font> verified independently after packaging.",
            "<b>Authenticode &amp; MSIX signing:</b> The signing pipeline (<font name='Consolas' size='9'>packaging/windows/sign-release.ps1</font>) supports SHA-256 + RFC 3161 timestamping exclusively via environment variables or Windows Certificate Store—never storing private keys or passwords in Git or release archives. When no production CA certificate is configured (as in the local v0.1.0 build), packages are explicitly marked unsigned.",
            "<b>Least-privilege packaging:</b> Inno Setup uses <font name='Consolas' size='9'>PrivilegesRequired=lowest</font>; MSIX requests only <font name='Consolas' size='9'>runFullTrust</font> with zero network/device capabilities; GitHub repository enforces branch protection, CodeQL (Rust + Actions), Dependabot, and RustSec dependency audits.",
            "<b>Known dependency advisory (v0.1.0):</b> RustSec <font name='Consolas' size='9'>RUSTSEC-2026-0459</font> (<font name='Consolas' size='9'>CVE-2026-119375</font>) affects bundled <font name='Consolas' size='9'>libsqlite3-sys 0.30.1</font> (<font name='Consolas' size='9'>rusqlite 0.32</font>) only if opening an untrusted DB paired with a crafted mismatched <font name='Consolas' size='9'>-wal</font> file; tracked for upgrade to <font name='Consolas' size='9'>rusqlite &gt;= 0.41</font>.",
            "<b>Safe uninstallation:</b> Normal uninstall (Option A) never deletes financial records; Complete Removal (Option B) displays the exact managed directory and requires two explicit confirmations while never deleting user exports outside the managed folder.",
        ],
        styles,
    )


def append_part_8(story: list, styles: dict, first_part: bool = False) -> None:
    add_part(story, "Part VIII", "Technical Architecture", "part-8", styles, page_break=not first_part)

    add_h1(story, "8.1 High-Level System Architecture and Stack", "sec-8-1", styles)
    add_p(
        story,
        "FinTrack-Rustpy follows a clean four-layer architecture written entirely in Rust (Edition 2024, "
        "single binary crate <font name='Consolas' size='9'>personal-finance-manager</font>) with six runtime "
        "crates and one dev-only test crate (<font name='Consolas' size='9'>tempfile 3.27</font>):",
        styles,
    )
    add_table(
        story,
        ["Crate", "Version", "Role in FinTrack-Rustpy"],
        [
            ("ratatui", "0.29.0", "Immediate-mode terminal UI layout, widgets, tables, blocks, and TestBackend frame rendering."),
            ("crossterm", "0.28.1", "Cross-platform raw mode, alternate screen, keyboard/mouse events, and Windows console VT support."),
            ("rusqlite", "0.32", "Embedded SQLite 3 database driver (features: bundled, backup) with Online Backup API."),
            ("chrono", "0.4.46", "Local wall-clock time, calendar month arithmetic, and strict ISO YYYY-MM-DD date parsing."),
            ("directories", "6.0", "OS-native user data directory resolution (ProjectDirs -> Windows %APPDATA%)."),
            ("thiserror", "2.0", "Ergonomic typed error definitions for DbError."),
            ("tempfile (dev)", "3.27", "Isolated temporary SQLite databases for the 35-test automated suite (not linked into release)."),
        ],
        [34, 18, 114],
        styles,
        code_cols={0, 1},
    )
    add_diagram(
        story,
        draw_architecture_diagram(),
        "Figure 8.1: Four-layer technical architecture of FinTrack-Rustpy.",
        styles,
    )

    add_h1(story, "8.2 Event Handling, Keyboard Dispatch, and Modal Priority", "sec-8-2", styles)
    add_p(
        story,
        "The event loop in <font name='Consolas' size='9'>src/main.rs</font> polls Crossterm events with a 1-second "
        "clock budget so the utility bar clock refreshes cleanly without redundant full-screen redraws. On supported "
        "terminals, <font name='Consolas' size='9'>KeyboardEnhancementFlags::REPORT_EVENT_TYPES</font> is enabled "
        "best-effort so live shortcut recording can distinguish key press and key release.",
        styles,
    )
    add_p(
        story,
        "Every render cycle clears <font name='Consolas' size='9'>app.hitboxes</font>, draws the active screen and "
        "overlays in strict z-order (Popups &gt; Confirmations &gt; Forms &gt; Tools/Settings Modals &gt; Workspace "
        "Screen), and registers exact <font name='Consolas' size='9'>Rect &rarr; UiAction</font> hitboxes for both "
        "mouse hit-testing and keyboard Tab focus. Input routing in <font name='Consolas' size='9'>src/app.rs</font> "
        "enforces identical modal priority: background screens never receive keyboard or mouse events while a modal "
        "or popup is active.",
        styles,
    )
    add_diagram(
        story,
        draw_event_flow_diagram(),
        "Figure 8.2: Application event-handling, modal priority gate, persistence, and render loop.",
        styles,
    )

    add_h1(story, "8.3 Database Schema and Entity Relationships (Schema v2)", "sec-8-3", styles)
    add_p(
        story,
        "Migrations are embedded at compile time via <font name='Consolas' size='9'>include_str!</font> "
        "(<font name='Consolas' size='9'>migrations/0001_initial.sql</font> and "
        "<font name='Consolas' size='9'>migrations/0002_accounting_periods.sql</font>) and tracked via "
        "<font name='Consolas' size='9'>PRAGMA user_version = 2</font> and "
        "<font name='Consolas' size='9'>schema_migrations</font>. Eleven tables comprise the verified schema:",
        styles,
    )
    schema_rows = [
        ("categories", "id, name (UNIQUE), created_at", "Normalized transaction categories referenced by transactions.category_id."),
        ("persons", "id, name (UNIQUE), notes, created_at", "Debtor, lender, and contribution counterparty registry."),
        ("transactions", "id, kind (6 CHECK values), amount_cents > 0, date, description, category_id, person_id, loan_id, notes", "Core cash-flow ledger indexed on date, (kind, date), category_id, person_id."),
        ("loans", "id, direction (lent/borrowed), person_id, principal_cents, repaid_cents, lent_on, due_on", "Personal receivables & liabilities with CHECK (repaid_cents <= principal_cents)."),
        ("repayments", "id, loan_id, transaction_id (UNIQUE), amount_cents > 0, date", "1:1 bridge linking each repayment transaction to its parent loan."),
        ("contributions", "id, nature (5 CHECK values), amount_cents, outstanding_cents, date, contributor_id, recipient_id", "Shared/custodial group contributions isolated from personal cash flow."),
        ("settings", "key (PK), value", "Key-value store for currency, date_format, theme_preset, custom colors, and 24 keybinds."),
        ("period_balances", "period (YYYY-MM PK), opening_cents, source, source_period, effective_date, reason, locked", "Monthly opening cash balances and period lock state."),
        ("accounting_audit_log", "id, period, action (6 CHECK values), previous_cents, new_cents, reason, created_at", "Immutable audit trail of carry-forwards, adjustments, locks, and reconciliations."),
        ("reconciliations", "id, period, expected_cents, calculated_cents, difference_cents, status, notes", "Recorded comparisons between observed real balances and ledger balances."),
        ("schema_migrations", "version (PK), applied_at", "Tracks applied migration versions alongside PRAGMA user_version."),
    ]
    add_table(story, ["Table", "Key Columns &amp; Constraints", "Purpose"], schema_rows, [41, 59, 66], styles, code_cols={0})
    add_diagram(
        story,
        draw_schema_er_diagram(),
        "Figure 8.3: Entity-relationship overview of the FinTrack-Rustpy SQLite v2 database schema.",
        styles,
    )

    add_h1(story, "8.4 Backup, Restore, Configuration, and Windows Integration", "sec-8-4", styles)
    add_p(
        story,
        "Configuration (currency, date format, scroll speed, theme preset, custom RGB slots, and all 24 custom "
        "keybindings) is stored in the <font name='Consolas' size='9'>settings</font> SQLite table with safe "
        "fallback defaults if any individual key is missing or malformed. Backups use "
        "<font name='Consolas' size='9'>rusqlite::backup::Backup</font> (64 pages/step, 10 ms pause) to produce "
        "consistent snapshots even under active WAL journaling.",
        styles,
    )
    add_diagram(
        story,
        draw_backup_restore_diagram(),
        "Figure 8.4: Atomic SQLite backup, five-stage pre-restore validation, and safety-copy recovery flow.",
        styles,
    )
    add_p(
        story,
        "<b>Windows integration:</b> <font name='Consolas' size='9'>build.rs</font> compiles "
        "<font name='Consolas' size='9'>packaging/windows/fintrack.rc</font> via <font name='Consolas' size='9'>windres</font> "
        "(GNU target) or <font name='Consolas' size='9'>rc.exe</font> (MSVC target) with zero extra build-dependency crates, "
        "embedding the multi-resolution Midnight <font name='Consolas' size='9'>.ico</font> and standard Windows "
        "<font name='Consolas' size='9'>VS_VERSION_INFO</font> block directly into the PE binary.",
        styles,
    )


def append_part_9(story: list, styles: dict, first_part: bool = False) -> None:
    add_part(story, "Part IX", "Developer and Build Documentation", "part-9", styles, page_break=not first_part)

    add_h1(story, "9.1 Repository Structure and Prerequisites", "sec-9-1", styles)
    add_table(
        story,
        ["Directory / File", "Responsibility"],
        [
            ("src/main.rs, src/app.rs", "CLI flags (--version, --print-data-dir, --help), terminal lifecycle, event loop, App state & dispatch."),
            ("src/db.rs, migrations/*.sql", "SQLite persistence, schema migrations v1/v2, validation, backup/restore, CSV export."),
            ("src/finance.rs, src/models.rs", "Exact integer Money(i64) parsing/formatting, period arithmetic, domain structs."),
            ("src/keybindings.rs", "24 BindableAction definitions, serialization, live capture, conflict validation."),
            ("src/ui/*.rs", "Ratatui screens (home, dashboard, screens, dialogs, settings, tools, calendar, components, theme, logo)."),
            ("build.rs", "Cross-toolchain Windows resource compilation (windres / rc.exe) embedding icon & VersionInfo."),
            ("FinTrack Logo/", "Unmodified official branding sources (Midnight icons, Monochrome icon, Primary lockup)."),
            ("packaging/windows/", "generate_assets.py, FinTrack.iss, msix/AppxManifest.xml, sign-release.ps1, build-release.ps1."),
            ("docs/manual/", "Editorial PDF publishing engine, vector diagrams, Inter TTFs, synthetic screenshots, build_all_pdfs.py."),
            (".github/workflows/", "ci.yml (Win/Linux/macOS matrix), security.yml (RustSec), release-windows.yml (tag release pipeline)."),
        ],
        [44, 122],
        styles,
        code_cols={0},
    )
    add_p(
        story,
        "<b>Prerequisites:</b> Rust stable toolchain (Edition 2024, tested with <font name='Consolas' size='9'>rustc 1.99.1</font>), "
        "Python 3.10+ with <font name='Consolas' size='9'>pillow</font> and <font name='Consolas' size='9'>reportlab</font> "
        "(for asset &amp; PDF generation), Inno Setup 6 (<font name='Consolas' size='9'>ISCC.exe</font>), and Windows SDK "
        "Build Tools (<font name='Consolas' size='9'>makeappx.exe</font>, <font name='Consolas' size='9'>signtool.exe</font>). "
        "Native compilation on Windows is recommended; cross-compiling Windows binaries from Linux is not verified in CI.",
        styles,
    )

    story.append(__import__("reportlab.platypus", fromlist=["CondPageBreak"]).CondPageBreak(55 * 2.83465))
    add_h1(story, "9.2 Development, Testing, and Release Build Commands", "sec-9-2", styles)
    add_code_block(
        story,
        "# 1. Formatting, compilation, Clippy (strict), and full 35-test suite\n"
        "cargo fmt --all -- --check\n"
        "cargo check --all-targets\n"
        "cargo clippy --all-targets -- -D warnings\n"
        "cargo test --all-targets\n\n"
        "# 2. Optimized Windows x64 release build (opt-level=3, thin LTO, stripped symbols)\n"
        "cargo build --release\n\n"
        "# 3. Reproducible Windows packaging (EXE Setup, MSIX, Portable ZIP, PDFs, SHA256SUMS)\n"
        "powershell -ExecutionPolicy Bypass -File packaging\\windows\\build-release.ps1 -Version 0.1.0\n\n"
        "# 4. Regenerate all four official documentation PDFs\n"
        "python docs\\manual\\build_all_pdfs.py",
        styles,
        caption="Listing 9.1: Verified developer quality-gate and release-engineering commands.",
    )

    add_h1(story, "9.3 Environment Variables, CI/CD, Tagging, and Signing", "sec-9-3", styles)
    env_rows = [
        ("FINTRACK_DATA_DIR", "Runtime (optional)", "Overrides default SQLite data directory (rejects '..' traversal). Used by Portable local-data mode and QA."),
        ("FINTRACK_DUMP_FRAMES", "Test-only", "When set during cargo test, exports TestBackend cell buffers for visual screenshot verification."),
        ("FINTRACK_SIGN_PFX_PATH", "Release signing", "Path to PFX code-signing certificate (never committed to Git)."),
        ("FINTRACK_SIGN_PFX_PASSWORD", "Release signing", "Certificate password read strictly from environment / GitHub Secret (never logged)."),
        ("FINTRACK_SIGN_THUMBPRINT", "Release signing", "Optional SHA-1 thumbprint in Cert:\\CurrentUser\\My as an alternative to PFX."),
        ("WIN_SIGN_PFX_BASE64 / PASSWORD", "GitHub Secrets", "Encrypted Actions secrets decoded into RUNNER_TEMP and deleted with if: always()."),
    ]
    add_table(story, ["Variable", "Scope", "Purpose"], env_rows, [50, 28, 88], styles, code_cols={0})
    add_p(
        story,
        "<b>GitHub Actions &amp; Release Tagging:</b> Pushing a semantic version tag (<font name='Consolas' size='9'>git tag -a v0.1.0 -m \"Release v0.1.0\" &amp;&amp; git push origin v0.1.0</font>) "
        "triggers <font name='Consolas' size='9'>.github/workflows/release-windows.yml</font>, which runs all Rust "
        "quality gates, builds and verifies the per-user EXE installer, MSIX, Portable ZIP, documentation PDFs, and "
        "SHA-256 checksums, tests silent install/uninstall on a clean Windows runner, and publishes the GitHub Release. "
        "WinGet manifest updates follow each published GitHub Release tag by referencing the new installer URL and verified SHA-256 hash.",
        styles,
    )


def append_part_10(story: list, styles: dict, first_part: bool = False) -> None:
    add_part(story, "Part X", "License, Support, and Maintenance", "part-10", styles, page_break=not first_part)

    add_h1(story, "10.1 License and Third-Party Notices", "sec-10-1", styles)
    add_p(
        story,
        "<b>FinTrack-Rustpy</b> is open-source software distributed under the <b>MIT License</b>, "
        "Copyright &copy; 2026 <b>Ashwin Chhawaniya (Java-Mx)</b>. Full license text is shipped in "
        "<font name='Consolas' size='9'>LICENSE</font> (and <font name='Consolas' size='9'>licenses\\LICENSE.txt</font> "
        "in Windows packages). Third-party Rust crate attributions (<font name='Consolas' size='9'>ratatui</font>, "
        "<font name='Consolas' size='9'>crossterm</font>, <font name='Consolas' size='9'>rusqlite</font>/SQLite, "
        "<font name='Consolas' size='9'>chrono</font>, <font name='Consolas' size='9'>directories</font>, "
        "<font name='Consolas' size='9'>thiserror</font>, <font name='Consolas' size='9'>tempfile</font>) are "
        "documented in <font name='Consolas' size='9'>ACKNOWLEDGMENTS.md</font>. The Inter heading typeface used "
        "in this documentation is licensed under the SIL Open Font License 1.1.",
        styles,
    )

    add_h1(story, "10.2 Support, Bug Reports, Feature Requests, and Security Disclosure", "sec-10-2", styles)
    add_table(
        story,
        ["Channel", "Official Procedure &amp; Verified URL"],
        [
            ("Project Repository", '<link href="https://github.com/Java-Mx/fintrack-rustpy" color="#1D4ED8">https://github.com/Java-Mx/fintrack-rustpy</link> (Maintainer: Ashwin Chhawaniya / @Java-Mx).'),
            ("Bug Reports", 'Use the structured Bug Report form at <link href="https://github.com/Java-Mx/fintrack-rustpy/issues/new/choose" color="#1D4ED8">GitHub Issues</link>. Include Windows version, terminal emulator, FinTrack.exe --version, and reproduction steps—never attach personal SQLite databases.'),
            ("Feature Requests", 'Submit proposals using the Feature Request template at <link href="https://github.com/Java-Mx/fintrack-rustpy/issues/new/choose" color="#1D4ED8">GitHub Issues</link>.'),
            ("Security Vulnerabilities", 'Do NOT open public issues for security bugs. Report privately via GitHub Private Vulnerability Reporting (<link href="https://github.com/Java-Mx/fintrack-rustpy/security/advisories/new" color="#1D4ED8">Security Advisories</link>) per SECURITY.md.'),
        ],
        [40, 126],
        styles,
    )

    add_h1(story, "10.3 Version History and Known Limitations", "sec-10-3", styles)
    add_bullets(
        story,
        [
            "<b>v0.1.0 (2026-12-22):</b> Initial public Windows x64 release featuring the offline-first Rust/Ratatui/SQLite personal finance manager, 35 automated tests, per-user Inno Setup installer, MSIX package, Portable ZIP, official documentation suite, and automated GitHub release workflow.",
            "<b>Known limitations:</b> Plaintext local SQLite storage at rest; no production EV/OV Authenticode certificate bundled in initial build (unsigned EXE/MSIX disclosure); WinGet community manifest pending post-release submission; single-user local ledger with no multi-currency FX conversion; upstream <font name='Consolas' size='9'>RUSTSEC-2026-0459</font> tracked for <font name='Consolas' size='9'>rusqlite</font> upgrade.",
        ],
        styles,
    )
