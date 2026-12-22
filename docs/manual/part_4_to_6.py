"""Parts IV, V, and VI: Complete Troubleshooting Handbook, FAQ & Error Reference,
and Financial & Accounting Reference for FinTrack-Rustpy v0.1.0."""

from pdf_engine import (
    add_bullets,
    add_callout,
    add_code_block,
    add_h1,
    add_h2,
    add_p,
    add_part,
    add_table,
)


def _add_troubleshoot_entry(
    story: list,
    styles: dict,
    title: str,
    symptoms: str,
    causes: str,
    diagnostics: str,
    resolution: str,
    verification: str,
    precautions: str,
) -> None:
    rows = [
        ("Symptoms", symptoms),
        ("Likely Causes", causes),
        ("Diagnostics", diagnostics),
        ("Resolution", resolution),
        ("Verification", verification),
        ("Precautions / Escalation", precautions),
    ]
    story.append(
        # Subheading kept with table
        __import__("reportlab.platypus", fromlist=["Paragraph"]).Paragraph(title, styles["h3"])
    )
    add_table(story, ["Field", "Operational Guidance"], rows, [36, 130], styles)


def append_install_troubleshooting(story: list, styles: dict) -> None:
    add_h1(story, "4.1 Installation Problems", "sec-4-1", styles)
    _add_troubleshoot_entry(
        story, styles,
        "Installer Will Not Open or Windows SmartScreen Blocks Execution",
        "Double-clicking FinTrack-v0.1.0-Windows-x64-Setup.exe displays 'Windows protected your PC' or fails silently.",
        "Unsigned v0.1.0 release binary (no EV/OV Authenticode certificate yet), partial download corruption, or Windows Zone.Identifier download block.",
        "Run Get-FileHash .\\FinTrack-v0.1.0-Windows-x64-Setup.exe -Algorithm SHA256 and compare against FinTrack-v0.1.0-SHA256SUMS.txt.",
        "If hashes do not match, re-download from official GitHub Releases. If hashes match identically, click 'More info -> Run anyway' (or Unblock-File on the verified installer). Never bypass SmartScreen on a mismatched hash.",
        "Setup wizard opens displaying FinTrack Midnight sidebar artwork and MIT License screen.",
        "Never disable Microsoft Defender or Windows SmartScreen globally. Escalate via GitHub Issues if official release hashes mismatch.",
    )
    _add_troubleshoot_entry(
        story, styles,
        "Installation Fails, Path Inaccessible, or Insufficient Storage",
        "Inno Setup aborts with 'Unable to create directory', 'Access is denied', or write failure.",
        "Target directory set to a privileged folder (e.g., C:\\Program Files) under per-user mode, locked FinTrack.exe process from an open terminal, or <20 MB free space on system drive.",
        "Check free disk space via Get-PSDrive C; verify no FinTrack.exe process is running via Get-Process FinTrack -ErrorAction SilentlyContinue.",
        "Close running FinTrack windows, free at least 50 MB of disk space, and keep the default per-user path %LOCALAPPDATA%\\Programs\\FinTrack.",
        "Setup completes with exit code 0 and %LOCALAPPDATA%\\Programs\\FinTrack\\FinTrack.exe exists.",
        "Do not run the per-user installer as Administrator to force installation into Program Files; use a user-writable path.",
    )
    _add_troubleshoot_entry(
        story, styles,
        "MSIX Installation Fails or Publisher Cannot Be Verified",
        "App Installer or Add-AppxPackage fails with 0x800B0109 (untrusted root), 0x80073CFF (sideload/signature), or publisher verification error.",
        "Unsigned v0.1.0 MSIX artifact, or self-signed test certificate not trusted by Windows.",
        "Run Get-AuthenticodeSignature .\\FinTrack-v0.1.0-Windows-x64.msix | Format-List Status, SignerCertificate.",
        "For end-user installation without a publicly signed MSIX, use FinTrack-v0.1.0-Windows-x64-Setup.exe or the Portable ZIP instead. Maintainers must sign MSIX with a trusted certificate matching CN=Ashwin Chhawaniya (Java-Mx).",
        "Get-AppxPackage JavaMx.FinTrackRustpy lists version 0.1.0.0 once installed from a properly signed MSIX.",
        "Never install untrusted root certificates from third parties into LocalMachine\\Root.",
    )
    _add_troubleshoot_entry(
        story, styles,
        "WinGet Cannot Find Package, Existing Install Conflict, or Missing Start Menu Shortcut",
        "winget install reports 'No package found'; Setup detects existing installation; Start Menu folder does not appear immediately.",
        "v0.1.0 WinGet community manifest not yet merged upstream; previous install still registered under AppId {A7C5E8F1-4B92-4D31-8E6F-9A2C1D7B5E04}; Windows Start Menu search index lag.",
        "Check %APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\FinTrack (Midnight)\\ directly in File Explorer; run winget source update.",
        "If WinGet does not yet list FinTrack-Rustpy, install directly via the GitHub Release Setup.exe. Re-running Setup.exe over an existing install safely upgrades binaries in place without duplicating entries. Sign out/in or search 'FinTrack' if Start Menu index lags.",
        "Start Menu\\Programs\\FinTrack (Midnight)\\FinTrack (Midnight).lnk launches FinTrack cleanly.",
        "Do not manually delete registry keys while an installation is active; use the registered uninstaller.",
    )


def append_part_4(story: list, styles: dict, first_part: bool = False) -> None:
    add_part(story, "Part IV", "Complete Troubleshooting Handbook", "part-4", styles, page_break=not first_part)
    add_p(
        story,
        "This handbook provides structured, source-verified diagnosis and recovery procedures for installation, "
        "startup, keyboard handling, transactions, contributions, debtors, SQLite database health, display "
        "rendering, updates, and uninstallation. When a problem remains unresolved after verification, gather "
        "your Windows build number, terminal emulator name, <font name='Consolas' size='9'>FinTrack.exe --version</font> "
        "output, and exact on-screen error text (never attach <font name='Consolas' size='9'>finance.sqlite3</font>), "
        "then open a report at <link href='https://github.com/Java-Mx/fintrack-rustpy/issues/new/choose' color='#1D4ED8'>"
        "GitHub Issues</link>.",
        styles,
    )

    # 8.1 Installation Problems
    append_install_troubleshooting(story, styles)

    # 8.2 Application Startup Problems
    add_h1(story, "4.2 Application Startup Problems", "sec-4-2", styles)
    _add_troubleshoot_entry(
        story, styles,
        "Application Fails to Launch, Exits Immediately, or Shows Blank Screen",
        "Console window flashes closed, exits immediately with an error message, or renders an empty black frame.",
        "Running inside a non-interactive redirected pipe, unsupported 32-bit Windows host, terminal smaller than 34 x 14, or database open failure.",
        "Launch from an open PowerShell/Windows Terminal window so stderr remains visible: & \"$env:LOCALAPPDATA\\Programs\\FinTrack\\FinTrack.exe\" --version; then run without flags.",
        "Ensure you are on 64-bit Windows 10/11, resize Windows Terminal to at least 80 x 24, and inspect any printed database error (e.g., invalid FINTRACK_DATA_DIR or locked database). Confirm FinTrack.exe --print-data-dir resolves to a writable folder.",
        "Homepage renders cleanly with FINTRACK pixel wordmark and Dashboard/Settings/Quit items.",
        "If a terminal session freezes or exits abnormally, run 'reset' or open a new Windows Terminal tab; FinTrack's panic hook restores raw mode on Rust panics.",
    )
    _add_troubleshoot_entry(
        story, styles,
        "Database Initialisation Failure on Startup",
        "Startup prints 'database error: ...', 'filesystem error: ...', or 'application data directory is unavailable'.",
        "Corrupted FINTRACK_DATA_DIR containing '..' traversal, missing %APPDATA% folder permissions, or database created by a newer schema version (> 2).",
        "Run FinTrack.exe --print-data-dir and inspect $env:FINTRACK_DATA_DIR. Check folder permissions on the printed path.",
        "Clear invalid FINTRACK_DATA_DIR ($env:FINTRACK_DATA_DIR = $null), ensure write access to the data folder, and upgrade FinTrack if the database reports a newer schema version.",
        "FinTrack starts cleanly and Settings -> DATA -> Database Info shows Discrepancies: 0.",
        "Never delete finance.sqlite3 to fix a startup error; copy the entire data directory to a safe backup first.",
    )

    # 8.3 Keyboard and Navigation Problems
    add_h1(story, "4.3 Keyboard and Navigation Problems", "sec-4-3", styles)
    _add_troubleshoot_entry(
        story, styles,
        "Arrow Keys, Enter, Tab, or Escape Do Not Respond as Expected",
        "Arrow keys fail to move list selection, Enter does not activate a control, or Escape does not close a dialog.",
        "Legacy console QuickEdit mode intercepting input, active text-input field capturing characters, active modal/popup holding exclusive input priority, or unsaved settings confirmation awaiting Save/Discard/Cancel.",
        "Check whether a modal, dropdown popup, or text cursor is currently active; verify terminal emulator is Windows Terminal (recommended) with modern VT input enabled.",
        "Press Esc once to close any open dropdown/calendar popup, or Tab to move out of a text field. Inside Settings, if unsaved changes exist, Esc opens the Save/Discard/Cancel dialog—choose an option explicitly. In legacy conhost, disable QuickEdit Mode in window properties.",
        "Up/Down arrows navigate lists and Settings sidebar; Left/Right navigate tabs/periods; Enter activates the focused control.",
        "Background screens intentionally ignore keyboard input while any modal is open to prevent accidental financial mutations.",
    )
    _add_troubleshoot_entry(
        story, styles,
        "Custom Keyboard Shortcuts Not Triggering, Conflicting, or Failing to Save",
        "Rebound key fails to trigger, status displays 'SHORTCUT ALREADY IN USE' or 'FAILED TO SAVE SHORTCUTS', or shortcut reverts after restart.",
        "Another action already holds that key combination; terminal intercepts OS-level combinations (e.g., Ctrl+C, Alt+F4, Win+key); or Settings modal was closed via Cancel/Discard instead of clicking Save.",
        "Open Settings -> INTERFACE -> Keyboard Shortcuts, inspect current bindings for duplicates, and verify the status line displays '[√] ALL CHANGES SAVED' after clicking Save.",
        "Choose a non-conflicting key combination supported by Windows Terminal, confirm capture on key release, resolve any conflict warning, and explicitly activate Save. Restart FinTrack to verify persistence.",
        "Reopen Settings -> Keyboard Shortcuts after restart and confirm the new binding appears and executes.",
        "Use Reset in Keyboard Shortcuts if bindings become confusing; Reset restores defaults only after you click Save.",
    )

    # 8.4 Transaction Problems
    add_h1(story, "4.4 Transaction Problems", "sec-4-4", styles)
    _add_troubleshoot_entry(
        story, styles,
        "Transaction Cannot Be Saved, Edited, or Deleted",
        "Form displays 'Enter a positive amount.', 'Use a non-negative amount with at most two decimal places.', 'period YYYY-MM is locked', or 'loan and repayment history is preserved'.",
        "Invalid numeric format (>2 decimal places, <=0, or exceeding max bounds), invalid ISO date, missing Person Name / Due Date on a Lent entry, locked accounting period, or attempting to edit/delete a loan-linked row on Transactions.",
        "Inspect the status bar message and verify Tools (M) -> Month-End Review to check if the transaction's month is Locked.",
        "Enter a positive amount with at most 2 decimals (e.g., 1250.50), valid YYYY-MM-DD date, and Person + Due Date when Type = Lent. For locked months, unlock the period in Tools first. Manage loans and repayments via the Debtors (B) screen.",
        "Status displays '[√] TRANSACTION SAVED' and the entry appears in the panel matching its actual transaction date.",
        "Transactions are grouped strictly by their entered date—not the currently viewed month. Switch to the entered month if a backdated entry does not appear in the current period.",
    )

    # 8.5 Contribution and Debtor Problems
    add_h1(story, "4.5 Contribution and Debtor Problems", "sec-4-5", styles)
    _add_troubleshoot_entry(
        story, styles,
        "Contribution Settlement Fails, Repayment Rejected, or Overdue/Receivable Totals Look Unexpected",
        "Error states 'settlement exceeds its outstanding amount', 'repayment cannot exceed the outstanding amount', or Receivables/Liabilities do not match monthly cash flow.",
        "Attempting to settle/repay more than remaining principal, missing contributor/recipient name, locked repayment month, system clock date mismatch affecting overdue calculation, or confusing all-time open Receivables with single-month Cash Received.",
        "Open Debtors (B) -> Repayments tab to audit exact repayment entries against Principal and Repaid columns; check Windows system date and Settings -> Database Info -> Discrepancies.",
        "Enter a positive repayment/settlement less than or equal to the remaining outstanding balance. Unlock the repayment month if locked. Run Settings -> Database Info -> Run Integrity Check to confirm 0 discrepancies.",
        "Outstanding balance decreases by the exact repayment/settlement amount and Repayments history shows the new entry.",
        "Remember that loan repayments reduce Receivables/Liabilities rather than counting as operating income; contributions stay isolated from personal cash flow.",
    )

    # 8.6 Database Problems
    add_h1(story, "4.6 Database, Backup, Restore, and Export Problems", "sec-4-6", styles)
    add_callout(
        story,
        "Golden Rule of Financial Database Recovery",
        "Never delete finance.sqlite3, finance.sqlite3-wal, or finance.sqlite3-shm as a routine troubleshooting step. "
        "Always copy the entire data directory to a separate folder before performing manual diagnostics or restoration.",
        styles,
        warn=True,
    )
    _add_troubleshoot_entry(
        story, styles,
        "Database Locked, Missing, Corrupted, or Migration Failed",
        "Error mentions 'database is locked', 'SQLite integrity check failed', 'foreign-key integrity check found ... violation(s)', or 'database schema version ... is newer'.",
        "Second FinTrack process holding a write transaction >5s, interrupted disk write/sync tool locking WAL files, moved data directory, or opening a newer-version DB with an older FinTrack binary.",
        "Close all FinTrack instances; verify file presence in FinTrack.exe --print-data-dir; run Settings -> Database Info -> Run Integrity Check.",
        "Close conflicting processes (and exclude the data directory from aggressive real-time cloud sync tools like OneDrive). If integrity_check fails, restore the latest verified snapshot via Settings -> Restore (which automatically preserves finance.before-restore.sqlite3). If schema version is newer, upgrade FinTrack.",
        "Run Integrity Check returns clean status with 0 foreign-key violations and 0 discrepancies.",
        "Keep external backups outside %APPDATA% so hardware failure cannot destroy both the active ledger and backups.",
    )
    _add_troubleshoot_entry(
        story, styles,
        "Backup, Restore, or CSV Export Fails",
        "Status reports 'backup destination already exists', 'export file already exists', 'backup integrity check failed', 'backup is missing required table', or 'file path traversal (\"..\") is not allowed'.",
        "Invoking two backups/exports within the same second (same timestamp filename), attempting to restore a truncated/non-FinTrack SQLite file, or an invalid FINTRACK_DATA_DIR path.",
        "Wait 2 seconds and retry timestamped backup/export; inspect Settings -> Restore for the detected backup path and verify file size > 0 bytes.",
        "Retry after 1–2 seconds for filename collisions. For invalid backups, select an earlier intact backup file by moving the corrupted backup out of the data folder (after copying it elsewhere) and retrying Restore.",
        "Backup/Export prints 'Success: ...' with the created file path; Restore refreshes the ledger and retains finance.before-restore.sqlite3.",
        "FinTrack refuses to overwrite existing backup, restore-safety, or CSV export files by design to protect against accidental data loss.",
    )

    # 8.7 Display and Theme Problems
    add_h1(story, "4.7 Display, Layout, and Theme Problems", "sec-4-7", styles)
    _add_troubleshoot_entry(
        story, styles,
        "Text Clipping, Cramped Tables, Flat Colours, or Theme Not Persisting",
        "Columns truncate aggressively, box-drawing characters look broken, colours appear 16-color, or theme resets after closing FinTrack.",
        "Terminal viewport narrower than 80 columns or shorter than 24 rows, legacy raster font lacking Unicode box characters, 16-color legacy console, or exiting Settings without clicking Save.",
        "Check terminal window size and font settings; open Settings -> Appearance and verify '[√] ALL CHANGES SAVED' appears after saving.",
        "Run FinTrack inside Windows Terminal sized to at least 120 x 40 using JetBrains Mono or Cascadia Code font. Select your theme/colours in Settings -> Appearance and explicitly activate Save.",
        "Restart FinTrack and confirm the chosen theme renders crisply with aligned borders and zero clipped figures.",
        "Financial currency codes and monetary digits are prioritized in column widths; widen the window if long descriptions truncate.",
    )

    # 8.8 Update Problems & 8.9 Uninstallation Problems
    add_h1(story, "4.8 Update and Uninstallation Problems", "sec-4-8", styles)
    _add_troubleshoot_entry(
        story, styles,
        "Upgrade Fails, Settings Appear Missing, or Version Mismatch",
        "Setup cannot overwrite FinTrack.exe, or running 'FinTrack' launches an older binary from another path.",
        "FinTrack.exe is still open during upgrade, or both Portable and Installed copies exist on PATH / Desktop pointing to different binaries.",
        "Run Get-Command FinTrack -All -ErrorAction SilentlyContinue and check FinTrack.exe --version on the exact shortcut target.",
        "Close all running FinTrack terminals, re-run the new FinTrack-vX.Y.Z-Windows-x64-Setup.exe (same AppId upgrades cleanly in place while preserving %APPDATA% database and settings), and remove stale manual shortcuts.",
        "FinTrack.exe --version matches the new release and all previous transactions, themes, and shortcuts remain intact.",
        "Create a timestamped backup in Settings -> Backup before any major version upgrade.",
    )
    _add_troubleshoot_entry(
        story, styles,
        "Uninstaller Fails, Shortcuts Remain, or Confusion Over Retained Financial Data",
        "Uninstall reports files in use, installation folder remains, or user notices finance.sqlite3 still exists after normal uninstall.",
        "FinTrack.exe or documentation PDF is currently open during uninstall; normal uninstall (Option A) intentionally preserves financial records.",
        "Close FinTrack and any open PDF viewer showing files from %LOCALAPPDATA%\\Programs\\FinTrack; re-run Uninstall Application.",
        "Understand the strict two-option design: Option A (Normal Uninstall — default) removes binaries, Start Menu, Desktop shortcut, and HKCU registry registration while keeping %APPDATA%\\PersonalFinanceManager\\PersonalFinanceManager\\data\\ safe. Choose Option B (Complete Removal) and confirm both warnings only if you genuinely wish to permanently delete your local ledger.",
        "After Option A: %LOCALAPPDATA%\\Programs\\FinTrack and Start Menu shortcuts are gone while finance.sqlite3 remains intact. After Option B: managed data directory is also removed.",
        "External exports and backups copied outside the managed data folder are never deleted by Option B.",
    )


def append_part_5(story: list, styles: dict) -> None:
    add_part(story, "Part V", "Frequently Asked Questions and Error Reference", "part-5", styles)

    add_h1(story, "5.1 Frequently Asked Questions", "sec-5-1", styles)
    faqs = [
        ("Is FinTrack-Rustpy usable without an internet connection?", "Yes. FinTrack is strictly offline-first. It makes zero network calls at startup, runtime, backup, or exit."),
        ("Where are my financial records stored on Windows?", "By default at %APPDATA%\\PersonalFinanceManager\\PersonalFinanceManager\\data\\finance.sqlite3. Run FinTrack.exe --print-data-dir to verify the exact active path (including when FINTRACK_DATA_DIR is set)."),
        ("Does reinstalling or upgrading delete my records?", "No. Program binaries live in %LOCALAPPDATA%\\Programs\\FinTrack while financial data lives in %APPDATA%. Reinstalling or upgrading never touches finance.sqlite3."),
        ("How do I change the display currency?", "Open Settings (S) -> GENERAL -> Currency, select one of the eight currency codes (INR, USD, EUR, GBP, JPY, CAD, AUD, AED), and click Save. Existing numbers are displayed with the new currency code without exchange-rate conversion."),
        ("How do I move my data to another computer?", "Create a fresh backup via Settings -> Backup (or close FinTrack cleanly), copy finance.sqlite3 (or the timestamped backup file) securely to the new machine's data directory (verify path via FinTrack.exe --print-data-dir), and rename to finance.sqlite3 if needed."),
        ("How do I back up and restore my database?", "Open Settings -> DATA -> Backup to create an atomic timestamped snapshot, and Settings -> DATA -> Restore to validate and restore the latest timestamped backup. An automatic finance.before-restore.sqlite3 safety copy is saved before every restore."),
        ("How do I transfer a month's closing balance to next month?", "Open Tools (M) -> Month-End Review -> Carry Forward Closing Balance. Ensure zero loan discrepancies and that the target month is unlocked, then confirm."),
        ("What happens when I uninstall FinTrack?", "Normal uninstall (Option A, default) removes binaries, shortcuts, and Windows registration while preserving your database and backups. Option B (Complete Removal) requires two explicit confirmations before deleting the managed data folder."),
        ("How do I update FinTrack?", "Close FinTrack, download and SHA-256-verify the newer Windows Setup.exe from GitHub Releases, and run it over your existing installation."),
        ("How do I reset settings or change keyboard shortcuts?", "In Settings (S), click Reset inside Appearance or Keyboard Shortcuts (then click Save). To rebind a shortcut, select the action in Keyboard Shortcuts, activate Change Shortcut, press your key combination, release, and click Save."),
    ]
    add_table(story, ["Question", "Verified Answer"], faqs, [56, 110], styles)

    add_h1(story, "5.2 Source-Verified Error Message Reference", "sec-5-2", styles)
    add_p(
        story,
        "FinTrack-Rustpy does not expose numeric error codes; instead, it reports structured domain errors via "
        "<font name='Consolas' size='9'>DbError</font> and inline status messages prefixed with "
        "<font name='Consolas' size='9'>[×]</font> (error) or <font name='Consolas' size='9'>[!]</font> (warning). "
        "The table below lists actual messages verified in the v0.1.0 Rust source.",
        styles,
    )
    err_rows = [
        ("Enter a positive amount. / Use a non-negative amount with at most two decimal places.", "models.rs / finance.rs", "Amount field empty, zero, negative, non-numeric, or >2 decimal digits.", "Enter a valid positive amount such as 500 or 1250.50."),
        ("Amount exceeds the maximum supported value.", "models.rs / finance.rs", "Entered value exceeds MAX_AMOUNT_CENTS (999,999,999,999 minor units).", "Verify decimal placement and enter an amount within bounds."),
        ("period YYYY-MM is locked; unlock it in Tools before adding/deleting entries", "db.rs", "Selected accounting month has locked = 1 in period_balances.", "Open Tools (M) -> Month-End Review and unlock the period if an authorized correction is required."),
        ("a person is required for a loan or borrowing / select a due date for money lent.", "db.rs / app.rs", "Lent/Borrowed entry missing required Person Name or Due Date.", "Populate both Person Name and Due Date (YYYY-MM-DD) before saving."),
        ("loan and repayment history is preserved and cannot be deleted here", "db.rs / app.rs", "Attempted to edit or delete a loan-linked transaction on History.", "Manage loan balances through Debtors (B) -> Record Repayment to maintain audit consistency."),
        ("repayment cannot exceed the outstanding amount", "db.rs", "Entered repayment is larger than (principal_cents - repaid_cents).", "Check remaining outstanding principal on Debtors (B) and enter a valid amount."),
        ("that category already exists / category 'X' is referenced by N transaction(s)", "db.rs", "Duplicate category name or deleting an in-use category.", "Choose a unique name; reassign or retain categories referenced by existing transactions."),
        ("SHORTCUT ALREADY IN USE: 'K' is bound to 'Action'", "keybindings.rs", "Recorded shortcut duplicates an existing action binding.", "Choose an unused key combination or rebind the conflicting action first."),
        ("database schema version N is newer than this application supports", "db.rs", "Opening a database migrated by a newer FinTrack release.", "Upgrade FinTrack-Rustpy to the version that created the database; do not downgrade."),
        ("SQLite integrity check failed / backup integrity check failed", "db.rs", "Corrupted SQLite page or non-SQLite file supplied to Restore.", "Preserve a copy of the folder and restore an earlier valid backup snapshot."),
        ("backup has N foreign-key violation(s) / backup is missing required table 'T'", "db.rs", "Backup file failed schema or relational integrity validation.", "Do not force-load the file; restore an earlier intact FinTrack backup."),
        ("backup destination already exists / export file already exists", "db.rs", "No-overwrite guard triggered (same second timestamp or existing file).", "Wait 2 seconds and retry Backup or Export."),
        ("file path traversal ('..') is not allowed", "db.rs", "FINTRACK_DATA_DIR or file path contains '..' parent segments.", "Use a clean canonical directory path without '..' components."),
        ("cannot carry forward while N loan/repayment discrepancy(ies) exist", "db.rs / tools.rs", "Loans/repayments consistency check found mismatched totals.", "Run Settings -> Database Info -> Run Integrity Check and resolve discrepancies before carry-forward."),
    ]
    add_table(story, ["Exact Application Message", "Module", "Cause", "Recommended Action"], err_rows, [48, 22, 42, 54], styles, code_cols={1})


def append_part_6(story: list, styles: dict) -> None:
    add_part(story, "Part VI", "Financial and Accounting Reference", "part-6", styles)
    add_callout(
        story,
        "Scope Disclaimer",
        "FinTrack-Rustpy is a personal cash-flow and informal-debt tracking ledger. It is NOT a certified double-entry "
        "accounting system, GAAP/IFRS reporting platform, or tax-compliance filing product. Consult a qualified "
        "accountant for formal tax or statutory reporting.",
        styles,
        warn=True,
    )

    add_h1(story, "6.1 Core Financial Concepts and Exact Formulas", "sec-6-1", styles)
    add_p(
        story,
        "All monetary values inside FinTrack are stored as exact 64-bit signed integer minor units "
        "(<font name='Consolas' size='9'>Money(i64)</font>, where 100 minor units = 1.00 major currency unit). "
        "Every summation uses Rust checked arithmetic (<font name='Consolas' size='9'>checked_add</font>, "
        "<font name='Consolas' size='9'>checked_sub</font>) so silent integer wrap-around cannot occur.",
        styles,
    )
    formulas = [
        ("Monthly Cash Inflows (Received)", "Sum of cash_received + money_borrowed + repayment_received within YYYY-MM."),
        ("Monthly Cash Outflows (Paid)", "Sum of cash_given + money_lent + repayment_made within YYYY-MM."),
        ("Operating Income vs. Expenses", "Operating Income = sum(cash_received); Operating Expenses = sum(cash_given). Displayed separately in Month-End Review and Cash Flow reports."),
        ("Monthly Net Cash Flow", "Net Cash Flow = Monthly Cash Inflows - Monthly Cash Outflows."),
        ("Closing Cash Balance", "Closing Cash Balance = Opening Cash Balance + Monthly Net Cash Flow."),
        ("Outstanding Loan Balance", "Outstanding = Principal - Repaid (enforced: 0 <= Repaid <= Principal)."),
        ("Total Receivables", "Sum of Outstanding across all open loans where direction = 'lent'."),
        ("Total Liabilities", "Sum of Outstanding across all open loans where direction = 'borrowed'."),
        ("Reconciliation Difference", "Difference = Observed Expected Balance - Calculated Closing Cash Balance (status = 'matched' when Difference == 0, else 'discrepancy')."),
    ]
    add_table(story, ["Metric", "Implemented Formula &amp; Invariant"], formulas, [48, 118], styles)

    add_h1(story, "6.2 Critical Accounting Distinctions", "sec-6-2", styles)
    dist = [
        ("Cash Flow vs. Profit", "Monthly Net Cash Flow measures actual money entering and leaving your possession during a calendar month, including loan disbursements and repayments. It is not accrual-basis business profit."),
        ("Receivables vs. Available Cash", "Money you lent to a friend is a Receivable (someone owes you principal), NOT spendable cash on hand. When you lend money, cash decreases immediately and Receivables increase by the same principal."),
        ("Liabilities vs. Expenses", "Money you borrowed increases available cash now and creates a Liability; it is not earned income. Repaying that loan reduces cash and reduces Liabilities rather than counting as an ordinary expense."),
        ("Contributions vs. Ordinary Income", "Shared group funds (received, distributed, or held) are stored in the dedicated contributions table so custodial group money never inflates your personal income or expense reports."),
        ("Outstanding Principal vs. Repayments", "Each repayment writes a row in repayments and increments loans.repaid_cents without modifying loans.principal_cents, preserving original loan principal for full auditability."),
        ("Ledger Closing Balance vs. Bank Balance", "FinTrack's Closing Cash Balance is computed strictly from Opening Balance + recorded ledger transactions. Use Tools -> Balance Reconciliation to compare this calculated balance against your real bank/wallet statement."),
    ]
    add_table(story, ["Distinction", "How FinTrack-Rustpy Treats Both Concepts"], dist, [46, 120], styles)
