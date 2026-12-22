"""Parts I, II, and III of the FinTrack-Rustpy v0.1.0 Official Product Documentation."""

from pdf_engine import (
    add_bullets,
    add_callout,
    add_code_block,
    add_diagram,
    add_h1,
    add_h2,
    add_h3,
    add_p,
    add_part,
    add_screenshot,
    add_table,
)
from diagrams import draw_install_lifecycle_diagram


def append_part_1(story: list, styles: dict, first_part: bool = False) -> None:
    add_part(story, "Part I", "Introduction and Getting Started", "part-1", styles, page_break=not first_part)

    # 5.1 Application Overview
    add_h1(story, "1.1 Application Overview", "sec-1-1", styles)
    add_p(
        story,
        "<b>FinTrack-Rustpy</b> (crate name <font name='Consolas' size='9'>personal-finance-manager</font>, "
        "on-screen brand mark <b>FINTRACK</b>) is a native, offline-first personal finance manager designed for "
        "terminal environments. Written in Rust using the Ratatui interface library, Crossterm terminal input "
        "abstraction, and an embedded SQLite 3 database engine (<font name='Consolas' size='9'>rusqlite</font>), "
        "the application records cash inflows, cash outflows, personal loans and borrowings, loan repayments, "
        "shared group contributions, and monthly period-closing reconciliations.",
        styles,
    )
    add_p(
        story,
        "FinTrack-Rustpy serves individuals who require deterministic local control over personal financial "
        "records without subscribing to cloud services, exposing banking credentials, or relying on browser-based "
        "dashboards. Every calculation operates on signed 64-bit integer minor units (cents or paise), avoiding "
        "binary floating-point rounding drift.",
        styles,
    )
    add_table(
        story,
        ["Dimension", "Verified Implementation in v0.1.0"],
        [
            ("Target Audience", "Individual users, students, freelancers, and technically proficient operators tracking personal cash flow, shared expenses, and informal personal loans."),
            ("Core Use Cases", "Monthly income/expense ledger, debtor and liability tracking with due-date reminders, group contribution settlement, month-end closing balance carry-forward, and CSV export."),
            ("Supported Platforms", "Official packaged release targets Windows 10 (2004+) and Windows 11 (x86_64). Source code also compiles on Linux and macOS."),
            ("Offline-First Guarantee", "Zero outbound network sockets, zero telemetry, zero update pings, and zero user account requirements."),
            ("Current Limitations", "Single-user local ledger; SQLite database, backups, and CSV exports are stored unencrypted on disk; no bank feeds, multi-currency FX conversion, or tax-filing module."),
        ],
        [40, 126],
        styles,
    )

    # 5.2 System Requirements
    add_h1(story, "1.2 System Requirements", "sec-1-2", styles)
    add_p(
        story,
        "The following requirements reflect verified runtime characteristics of the compiled Windows x64 binary "
        "(<font name='Consolas' size='9'>FinTrack.exe</font>, 3.06 MB stripped release executable). No artificial "
        "minimum RAM figure has been benchmarked as a hard floor; typical interactive memory usage is modest.",
        styles,
    )
    add_table(
        story,
        ["Component", "Requirement & Verified Technical Notes"],
        [
            ("Operating System", "Windows 10 version 2004 (Build 19041) or later, or Windows 11, 64-bit."),
            ("CPU Architecture", "64-bit x86_64 (AMD64). 32-bit x86 and ARM64 binaries are not shipped in v0.1.0."),
            ("Storage Space", "Approximately 15 MB for installed binaries, assets, and documentation, plus local disk space for the SQLite database and timestamped backups."),
            ("Runtime Dependencies", "None. PE import inspection confirms FinTrack.exe links exclusively against built-in Windows OS DLLs (KERNEL32, USER32, ntdll, shell32, combase, bcryptprimitives, msvcrt, api-ms-win-core-synch-l1-2-0). SQLite 3 is compiled statically into the binary."),
            ("Terminal Host", "Windows Terminal (recommended for full UTF-8 box-drawing, 24-bit TrueColor, and mouse tracking) or Windows Console Host (conhost.exe). Minimum viewport: 80 x 24; recommended: 120 x 40."),
            ("Recommended Font", "JetBrains Mono (terminal-configured). Fallbacks: Cascadia Code, Consolas, DejaVu Sans Mono."),
            ("User Privileges", "Standard non-administrator Windows account. Per-user installation and Portable mode never require UAC elevation."),
            ("Optional Components", "Windows BitLocker or Device Encryption is recommended to protect unencrypted local ledger files at rest."),
        ],
        [42, 124],
        styles,
    )

    # 5.3 Installation
    add_h1(story, "1.3 Installation Methods", "sec-1-3", styles)
    add_p(
        story,
        "FinTrack-Rustpy v0.1.0 provides three directly built Windows distribution formats—the Per-User EXE Installer, "
        "the Portable ZIP archive, and the MSIX package—along with documented WinGet manifest readiness. Before "
        "running any downloaded artifact, verify its SHA-256 digest against the official "
        "<font name='Consolas' size='9'>FinTrack-v0.1.0-SHA256SUMS.txt</font> manifest published on GitHub Releases.",
        styles,
    )
    add_code_block(
        story,
        "Get-FileHash .\\FinTrack-v0.1.0-Windows-x64-Setup.exe -Algorithm SHA256\n"
        "Get-Content  .\\FinTrack-v0.1.0-SHA256SUMS.txt",
        styles,
        caption="Listing 1.1: Verifying SHA-256 integrity on Windows PowerShell prior to installation.",
    )
    add_diagram(
        story,
        draw_install_lifecycle_diagram(),
        "Figure 1.1: Windows installation, in-place upgrade, and two-option safe uninstallation lifecycle.",
        styles,
    )

    # 5.3.1 EXE Installer
    add_h2(story, "1.3.1 Per-User Windows Installer (.exe) — Recommended", "sec-1-3-1", styles)
    add_bullets(
        story,
        [
            "<b>Where to obtain:</b> Download <font name='Consolas' size='9'>FinTrack-v0.1.0-Windows-x64-Setup.exe</font> and <font name='Consolas' size='9'>FinTrack-v0.1.0-SHA256SUMS.txt</font> from <link href='https://github.com/Java-Mx/fintrack-rustpy/releases' color='#1D4ED8'>GitHub Releases</link>.",
            "<b>Integrity verification:</b> Compare <font name='Consolas' size='9'>Get-FileHash</font> output against <font name='Consolas' size='9'>FinTrack-v0.1.0-SHA256SUMS.txt</font>. If a signed release is published, confirm <font name='Consolas' size='9'>Get-AuthenticodeSignature</font> reports <font name='Consolas' size='9'>Valid</font>.",
            "<b>Installation procedure:</b> Double-click the setup executable, review the MIT License, accept or customize the installation directory, optionally enable the desktop shortcut, and click <b>Install</b>. Silent installation is supported via <font name='Consolas' size='9'>/VERYSILENT /SUPPRESSMSGBOXES /NORESTART</font>.",
            "<b>What happens during installation:</b> Extracts <font name='Consolas' size='9'>Fintrack.exe</font>, Midnight and Monochrome icons, licenses, and documentation; creates the Start Menu folder <b>Fintrack</b> (ordered cleanly: Applications &rarr; PDFs &rarr; .txt files, including monochrome <b>Fintrack Uninstaller</b>); and writes a single per-user uninstall record under <font name='Consolas' size='9'>HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall</font>. No administrator elevation, services, drivers, or auto-start entries are added.",
            "<b>Installation directory:</b> <font name='Consolas' size='9'>%LOCALAPPDATA%\\Programs\\Fintrack\\</font>.",
            "<b>User data storage:</b> Kept strictly separate from program files at <font name='Consolas' size='9'>%APPDATA%\\PersonalFinanceManager\\PersonalFinanceManager\\data\\finance.sqlite3</font>.",
            "<b>Launching:</b> Open <b>Start Menu &rarr; Fintrack &rarr; Fintrack</b>, use the optional desktop shortcut, or run <font name='Consolas' size='9'>%LOCALAPPDATA%\\Programs\\Fintrack\\Fintrack.exe</font> in Windows Terminal.",
            "<b>Common problems:</b> If Windows SmartScreen warns about an unrecognized publisher on an unsigned v0.1.0 build, verify the SHA-256 hash first before selecting <i>More info &rarr; Run anyway</i>. See <link href='#sec-4-1' color='#1D4ED8'>Section 4.1</link> for full diagnostics.",
        ],
        styles,
    )

    # 5.3.2 MSIX Package
    add_h2(story, "1.3.2 MSIX Package (.msix)", "sec-1-3-2", styles)
    add_bullets(
        story,
        [
            "<b>Where to obtain:</b> Download <font name='Consolas' size='9'>FinTrack-v0.1.0-Windows-x64.msix</font> from GitHub Releases.",
            "<b>Integrity &amp; trust requirement:</b> Verify SHA-256 first. Windows enforces strict Authenticode trust on every MSIX package: the signing certificate must chain to a Windows-trusted root and match manifest Publisher <font name='Consolas' size='9'>CN=Ashwin Chhawaniya (Java-Mx)</font>. Unsigned v0.1.0 MSIX builds cannot be installed by Windows until signed with a trusted certificate (see <link href='#sec-7-4' color='#1D4ED8'>Section 7.4</link>).",
            "<b>Installation procedure (signed builds):</b> Double-click the <font name='Consolas' size='9'>.msix</font> file in App Installer, or run <font name='Consolas' size='9'>Add-AppxPackage .\\FinTrack-v0.1.0-Windows-x64.msix</font> in PowerShell.",
            "<b>What happens during installation:</b> Windows registers package identity <font name='Consolas' size='9'>JavaMx.FinTrackRustpy</font>, installs the read-only payload under <font name='Consolas' size='9'>%ProgramFiles%\\WindowsApps</font>, creates Start Menu tiles, and registers the <font name='Consolas' size='9'>fintrack.exe</font> App Execution Alias. Only <font name='Consolas' size='9'>runFullTrust</font> capability is requested; no network, camera, location, or broad filesystem capabilities are declared.",
            "<b>User data storage:</b> Standard per-user data directory under <font name='Consolas' size='9'>%APPDATA%\\PersonalFinanceManager\\PersonalFinanceManager\\data\\</font> (or package-virtualized AppData per Windows MSIX policy).",
            "<b>Launching:</b> Run <font name='Consolas' size='9'>fintrack</font> from Windows Terminal or click <b>FinTrack-Rustpy</b> in the Start Menu.",
            "<b>Common problems:</b> Error <font name='Consolas' size='9'>0x800B0109</font> or <font name='Consolas' size='9'>0x80073CFF</font> indicates an unsigned package or untrusted root certificate; see <link href='#sec-4-1' color='#1D4ED8'>Section 4.1</link>.",
        ],
        styles,
    )

    # 5.3.3 WinGet
    add_h2(story, "1.3.3 Windows Package Manager (WinGet)", "sec-1-3-3", styles)
    add_callout(
        story,
        "WinGet Publication Status for v0.1.0",
        "FinTrack-Rustpy v0.1.0 is the initial public release; submission to the community microsoft/winget-pkgs "
        "repository requires the published GitHub Release URL and final SHA-256 hash first. Until the manifest PR "
        "is merged upstream, WinGet searches will not yet resolve the package and users should install via the "
        "Per-User EXE Installer or Portable ZIP.",
        styles,
        warn=True,
    )
    add_bullets(
        story,
        [
            "<b>Where obtained once published:</b> Official community <font name='Consolas' size='9'>microsoft/winget-pkgs</font> catalog referencing the GitHub Release EXE installer and its SHA-256 hash.",
            "<b>Integrity verification:</b> WinGet automatically verifies the installer SHA-256 digest declared in the package manifest before invoking the per-user Inno Setup installer.",
            "<b>Installation &amp; upgrade commands (post-publication):</b> <font name='Consolas' size='9'>winget install --id JavaMx.FinTrackRustpy --scope user</font> and <font name='Consolas' size='9'>winget upgrade --id JavaMx.FinTrackRustpy</font>.",
            "<b>Locations &amp; launch:</b> Identical to the Per-User EXE Installer (<font name='Consolas' size='9'>%LOCALAPPDATA%\\Programs\\FinTrack</font> and <font name='Consolas' size='9'>%APPDATA%\\PersonalFinanceManager\\PersonalFinanceManager\\data</font>).",
            "<b>Common problems:</b> If WinGet reports <i>No package found</i>, refresh sources (<font name='Consolas' size='9'>winget source update</font>) or download the EXE directly from GitHub Releases.",
        ],
        styles,
    )

    # 5.3.4 Portable ZIP
    add_h2(story, "1.3.4 Portable Edition (.zip)", "sec-1-3-4", styles)
    add_bullets(
        story,
        [
            "<b>Where to obtain:</b> Download <font name='Consolas' size='9'>FinTrack-v0.1.0-Windows-x64-Portable.zip</font> from GitHub Releases.",
            "<b>Integrity verification:</b> Verify with <font name='Consolas' size='9'>Get-FileHash .\\FinTrack-v0.1.0-Windows-x64-Portable.zip -Algorithm SHA256</font>.",
            "<b>Installation procedure:</b> Extract to any writable folder (for example, <font name='Consolas' size='9'>C:\\Tools\\FinTrack\\</font> or removable media). No installer executes and zero registry entries or shortcuts are written.",
            "<b>User data storage:</b> Running <font name='Consolas' size='9'>FinTrack.exe</font> directly uses the standard Windows user data folder (<font name='Consolas' size='9'>%APPDATA%\\PersonalFinanceManager\\PersonalFinanceManager\\data\\finance.sqlite3</font>). Running <font name='Consolas' size='9'>Launch-Portable-LocalData.bat</font> sets <font name='Consolas' size='9'>FINTRACK_DATA_DIR=.\\data</font> so the database, backups, and CSV exports stay self-contained inside the extracted folder.",
            "<b>Launching &amp; verification:</b> Run <font name='Consolas' size='9'>.\\FinTrack.exe --print-data-dir</font> to confirm the exact database directory before entering records.",
            "<b>Common problems:</b> Extracting into a read-only location (such as <font name='Consolas' size='9'>C:\\Program Files</font>) prevents <font name='Consolas' size='9'>Launch-Portable-LocalData.bat</font> from creating <font name='Consolas' size='9'>.\\data</font>; extract to a user-writable directory instead.",
        ],
        styles,
    )

    # 5.4 First Launch
    add_h1(story, "1.4 First Launch and Initial Configuration", "sec-1-4", styles)
    add_p(
        story,
        "When <font name='Consolas' size='9'>FinTrack.exe</font> starts for the first time, it performs automatic "
        "database bootstrap before entering raw terminal mode:",
        styles,
    )
    add_bullets(
        story,
        [
            "<b>Database initialisation:</b> Creates the data directory if absent, opens <font name='Consolas' size='9'>finance.sqlite3</font>, configures <font name='Consolas' size='9'>busy_timeout = 5000 ms</font>, enables <font name='Consolas' size='9'>PRAGMA foreign_keys = ON</font>, switches to <font name='Consolas' size='9'>journal_mode = WAL</font> and <font name='Consolas' size='9'>synchronous = NORMAL</font>, and applies embedded migrations <font name='Consolas' size='9'>0001_initial.sql</font> and <font name='Consolas' size='9'>0002_accounting_periods.sql</font> (setting <font name='Consolas' size='9'>user_version = 2</font>).",
            "<b>Seeded defaults:</b> Display currency <font name='Consolas' size='9'>USD</font>, date format <font name='Consolas' size='9'>%Y-%m-%d</font> (ISO 8601), Midnight Blue theme, reminders enabled, and 24 default keyboard bindings.",
            "<b>Homepage arrival:</b> The terminal switches to the alternate screen buffer and renders the centered Homepage with <b>Dashboard [D]</b>, <b>Settings [S]</b>, and <b>Quit [Q]</b>.",
            "<b>Recommended first-use setup:</b> Press <b>S</b> to open Settings, set your preferred display currency under <b>Currency</b> (display code only—existing figures are never exchange-rate converted), verify date/time formatting under <b>Date &amp; Time</b>, add personal categories under <b>Categories</b>, select a theme under <b>Appearance</b>, and click <b>Save</b>.",
            "<b>Safe exit:</b> Always exit via <b>Quit [Q]</b> or Escape from Homepage so Crossterm restores normal terminal mode cleanly. A Rust panic hook also restores raw mode and alternate screen if an unexpected crash occurs.",
        ],
        styles,
    )


def append_part_2(story: list, styles: dict) -> None:
    add_part(story, "Part II", "Complete User Manual", "part-2", styles)

    # 6.1 Homepage
    add_h1(story, "2.1 Homepage", "sec-2-1", styles)
    add_p(
        story,
        "FinTrack-Rustpy launches into a minimalist, borderless Homepage designed to separate application entry "
        "from active financial data. The centered header renders the pixel-art <b>FINTRACK</b> wordmark with a "
        "blue-to-purple gradient (adapting gracefully to terminal color capabilities), followed by the product "
        "subtitle and version (<font name='Consolas' size='9'>v0.1.0</font>).",
        styles,
    )
    add_p(
        story,
        "Exactly three interactive options appear: <b>Dashboard [D]</b>, <b>Settings [S]</b>, and <b>Quit [Q]</b>. "
        "Use Up/Down arrows (or Tab/Shift+Tab) to move selection, Enter to activate, direct shortcut keys "
        "(<font name='Consolas' size='9'>D</font>, <font name='Consolas' size='9'>S</font>, <font name='Consolas' size='9'>Q</font>), "
        "or mouse hover and click. Selection and hover states use restrained foreground colour and bold emphasis "
        "without borders, background rectangles, or underlines. Secondary modules (Transactions, Contributions, "
        "Debtors, Reports, Tools) are intentionally accessed from the Dashboard rather than cluttering the Homepage.",
        styles,
    )
    add_screenshot(story, "01-homepage.png", "Figure 2.1: FinTrack-Rustpy Homepage (borderless navigation, Midnight Blue theme).", styles)

    # 6.2 Dashboard
    add_h1(story, "2.2 Dashboard", "sec-2-2", styles)
    add_p(
        story,
        "The Dashboard presents a monthly cash-flow workspace structured into four aligned regions with consistent "
        "padding and zero duplicate navigation controls:",
        styles,
    )
    add_bullets(
        story,
        [
            "<b>Compact Utility Bar (Top):</b> Anchors <b>Home</b> on the left, period controls (<font name='Consolas' size='9'>&lt;&lt;</font>, <font name='Consolas' size='9'>&lt; Previous</font>, active <b>MONTH YEAR</b>, <font name='Consolas' size='9'>Next &gt;</font>, <font name='Consolas' size='9'>&gt;&gt;</font>, and <b>Calendar</b>) centered, and the live local clock on the right.",
            "<b>Dual Equal-Width Ledger Panels:</b> The left panel displays <b>RECEIVED</b> (blue heading integrated into the outer border, period total directly beneath, columns: Date, Description, Category, Amount). The right panel displays <b>PAID</b> (purple heading and total, identical columns). Both panels support scrolling and render explicit empty-state messages when no entries exist for the period.",
            "<b>Six Summary Cards:</b> Displays <b>Received</b>, <b>Paid</b>, <b>Net Cash Flow</b>, <b>Receivables</b>, <b>Liabilities</b>, and <b>Transactions</b> count.",
            "<b>Centered Action Footer:</b> Provides single authoritative buttons for <b>+ Add Entry</b>, <b>History</b>, <b>Contributions</b>, <b>Debtors</b>, <b>Reports</b>, <b>Tools</b>, and <b>Settings</b>, followed by a quiet status and overdue-reminder line.",
        ],
        styles,
    )
    add_table(
        story,
        ["Dashboard Metric", "Exact Source-Code Calculation (src/db.rs)"],
        [
            ("Received", "Sum of amount_cents for transactions in the selected YYYY-MM period with kind IN ('cash_received', 'money_borrowed', 'repayment_received') for cash inflows displayed in the Incoming panel."),
            ("Paid", "Sum of amount_cents for transactions in the selected YYYY-MM period with kind IN ('cash_given', 'money_lent', 'repayment_made') displayed in the Outgoing panel."),
            ("Net Cash Flow", "Received minus Paid for the selected calendar month (signed 64-bit integer minor units; distinct from cumulative cash balance)."),
            ("Receivables", "Sum of (principal_cents - repaid_cents) across all loans with direction = 'lent' where repaid_cents < principal_cents (all-time open balance)."),
            ("Liabilities", "Sum of (principal_cents - repaid_cents) across all loans with direction = 'borrowed' where repaid_cents < principal_cents (all-time open balance)."),
            ("Transactions", "Total count of transaction records whose date falls within the selected YYYY-MM period."),
        ],
        [36, 130],
        styles,
    )
    add_screenshot(story, "02-dashboard.png", "Figure 2.2: Monthly Dashboard displaying RECEIVED/PAID panels, six summary cards, and centered footer.", styles)

    # 6.3 Transactions
    add_h1(story, "2.3 Transactions and History", "sec-2-3", styles)
    add_p(
        story,
        "Press <b>A</b> (or click <b>+ Add Entry</b>) from the Dashboard or Transactions screen to open the centered "
        "<b>NEW TRANSACTION</b> modal. The dialog enforces an intelligent auto-tab sequence: pressing Enter on a valid "
        "field or dropdown option automatically advances focus to the next field without accidentally submitting early "
        "(<font name='Consolas' size='9'>Ctrl+Enter</font> saves directly; <font name='Consolas' size='9'>Tab</font> / "
        "<font name='Consolas' size='9'>Shift+Tab</font> move forward/backward; <font name='Consolas' size='9'>Esc</font> cancels).",
        styles,
    )
    add_table(
        story,
        ["Order", "Field", "Validation, Default &amp; Behaviour"],
        [
            ("1", "Amount", "Positive decimal with at most two fractional digits, parsed into exact integer minor units (1 to 999,999,999,999 cents). Rejects zero, negative, non-numeric, or >2 decimal inputs."),
            ("2", "Type", "Dropdown with three choices: Received (cash_received), Paid (cash_given), and Lent (money_lent). Arrow keys/Enter select; selecting Lent dynamically reveals Person Name and Due Date."),
            ("3", "Category", "Dropdown populated from configured categories in Settings -> Categories (optional)."),
            ("4", "Description", "Defaults to N/A; editable free text up to 200 characters (control characters rejected)."),
            ("5", "Date", "Defaults to current local date (YYYY-MM-DD). Supports direct entry or interactive Calendar popup."),
            ("6*", "Person Name", "Shown only when Type = Lent. Required (up to 80 characters); automatically creates or matches a row in the persons table."),
            ("7*", "Due Date", "Shown only when Type = Lent. Required ISO date (YYYY-MM-DD) via Calendar or manual input; used to flag overdue reminders."),
        ],
        [14, 30, 122],
        styles,
    )
    add_screenshot(story, "04-add-transaction.png", "Figure 2.3: Centered New Transaction dialog with auto-tab focus order.", styles, max_w_mm=148)
    add_p(
        story,
        "Opening <b>History [T]</b> displays the full Transactions workspace with type filters (All, Received, Paid, "
        "Lent, Repaid), live text search (<b>/</b>), date sort toggle (<b>O</b>: newest-first or oldest-first by actual "
        "transaction date), scope toggle (<b>Y</b>: Selected Period vs. All History), and centered footer actions "
        "(<b>← Back</b>, <b>+ Add Entry</b>, <b>Edit [E]</b>, <b>Delete [X]</b>). Ordinary cash transactions can be "
        "edited or deleted (with explicit confirmation), provided their month is not locked in Tools. Loan and "
        "repayment rows are intentionally protected from ad-hoc cash edits or deletion to preserve debtor ledger integrity.",
        styles,
    )
    add_screenshot(story, "03-transactions.png", "Figure 2.4: Transactions & History workspace with search, filter, sort, and centered actions.", styles)

    # 6.4 Contributions
    add_h1(story, "2.4 Contributions", "sec-2-4", styles)
    add_p(
        story,
        "The <b>Contributions [C]</b> module manages shared expenses, pooled group funds, and custodial money "
        "independently from personal cash flow so group money never distorts personal income or expense totals. "
        "Five database-backed contribution natures are supported:",
        styles,
    )
    add_table(
        story,
        ["Nature (UI / DB)", "Meaning &amp; Required Parties"],
        [
            ("Personal (personal)", "Your own direct contribution toward a shared pool or group expense."),
            ("Received (from_other)", "Funds received from another contributor for shared use (requires contributor name)."),
            ("Distributed (distributed)", "Shared funds paid out to a recipient (requires recipient name)."),
            ("Held (held_by_other)", "Custodial funds currently held on your behalf by another person (tracks outstanding_cents until settled)."),
            ("Owed Back (owed_back)", "Shared contribution balance owed back to a contributor (tracks outstanding_cents until settled)."),
        ],
        [44, 122],
        styles,
    )
    add_p(
        story,
        "Filter views along the top toolbar switch between <b>Period</b>, <b>Personal</b>, <b>Received</b>, "
        "<b>Distributed</b>, <b>Held</b>, and <b>Summary</b>. Press <b>N</b> to add a contribution and <b>U</b> "
        "(Settle) to reduce <font name='Consolas' size='9'>outstanding_cents</font> on an unsettled contribution. "
        "FinTrack rejects settlement amounts that are non-positive or exceed the remaining outstanding balance.",
        styles,
    )
    add_screenshot(story, "05-contributions.png", "Figure 2.5: Contributions ledger tracking pooled funds and outstanding custodial balances.", styles)

    # 6.5 Debtors and Liabilities
    add_h1(story, "2.5 Debtors and Liabilities", "sec-2-5", styles)
    add_p(
        story,
        "The <b>Debtors [B]</b> screen unifies personal lending (<b>Receivables</b>, <font name='Consolas' size='9'>direction = 'lent'</font>) "
        "and personal borrowing (<b>Liabilities</b>, <font name='Consolas' size='9'>direction = 'borrowed'</font>). "
        "Top filter pills switch between <b>Outstanding</b>, <b>Overdue</b>, <b>Repaid</b>, and <b>Repayments</b> "
        "(chronological repayment history), with a live summary header displaying total Receivables, total Liabilities, "
        "and Overdue loan count.",
        styles,
    )
    add_bullets(
        story,
        [
            "<b>Add Debtor / Lent [L]:</b> Opens the lending workflow requiring amount, person name, date, and due date. Inserts both a <font name='Consolas' size='9'>loans</font> row and a linked <font name='Consolas' size='9'>money_lent</font> transaction inside one SQLite transaction.",
            "<b>Record Borrowing [W]:</b> Creates a <font name='Consolas' size='9'>borrowed</font> liability record and linked <font name='Consolas' size='9'>money_borrowed</font> transaction.",
            "<b>Record Repayment [P]:</b> Records a partial or full repayment against the selected open loan. Enforces <font name='Consolas' size='9'>repaid_cents &lt;= principal_cents</font> at both application and SQLite CHECK constraint levels, writes a <font name='Consolas' size='9'>repayments</font> row linked 1:1 with a <font name='Consolas' size='9'>repayment_received</font> or <font name='Consolas' size='9'>repayment_made</font> transaction, and updates the loan's outstanding principal immediately.",
            "<b>Overdue detection:</b> Any open loan whose <font name='Consolas' size='9'>due_on</font> date is earlier than the current local date is highlighted in yellow/amber and surfaced in the status bar when Reminders are enabled.",
        ],
        styles,
    )
    add_screenshot(story, "06-debtors.png", "Figure 2.6: Debtors & Liabilities ledger with Outstanding/Overdue status and repayment controls.", styles)

    # 6.6 Reports
    add_h1(story, "2.6 Reports", "sec-2-6", styles)
    add_p(
        story,
        "The <b>Reports [R]</b> workspace computes live read-only analytical views directly from SQLite using checked "
        "integer arithmetic (protecting against overflow). Six report views are implemented in "
        "<font name='Consolas' size='9'>src/ui/screens.rs</font>:",
        styles,
    )
    add_table(
        story,
        ["Report Tab", "Scope &amp; Metrics Displayed"],
        [
            ("Monthly", "Selected YYYY-MM period totals: Opening Balance, Cash Received, Expenses Paid, Net Cash Flow, Closing Balance, Category breakdown (incoming &amp; outgoing), and period lock status."),
            ("Annual", "Full calendar year aggregation (January–December of selected year) across all 12 months with annual totals and checked overflow protection."),
            ("Cash Flow", "Dedicated breakdown separating ordinary income/expenses from loan disbursements, borrowings, and loan repayments so operating cash flow is transparent."),
            ("Contributions", "Summary of Personal, Received, Distributed, Held, and Owed Back contributions alongside remaining unsettled amounts."),
            ("Debt", "Open Receivables, open Liabilities, overdue count, repaid totals, and individual debtor exposure."),
            ("Statistics", "Transaction counts, averages, largest inflows/outflows, and period activity counts for the active view."),
        ],
        [32, 134],
        styles,
    )
    add_p(
        story,
        "<b>Exporting &amp; limitations:</b> Transaction data can be exported to CSV via <b>Settings &rarr; Export</b> "
        "(see <link href='#sec-3-9' color='#1D4ED8'>Section 3.9</link>). Direct PDF/Excel report export and custom "
        "arbitrary multi-date range reports are not implemented in v0.1.0.",
        styles,
    )
    add_screenshot(story, "07-reports.png", "Figure 2.7: Reports workspace showing Monthly, Annual, Cash Flow, Contributions, Debt, and Statistics views.", styles)

    # 6.7 Tools
    add_h1(story, "2.7 Accounting Tools and Month-End Operations", "sec-2-7", styles)
    add_p(
        story,
        "Press <b>M</b> (or click <b>Tools</b> in the Dashboard footer) to open the centered Accounting Tools modal. "
        "These tools operate on the <font name='Consolas' size='9'>period_balances</font>, "
        "<font name='Consolas' size='9'>reconciliations</font>, and <font name='Consolas' size='9'>accounting_audit_log</font> tables:",
        styles,
    )
    add_bullets(
        story,
        [
            "<b>Month-End Review:</b> Displays selected period status (Open/Locked), Opening Cash Balance, Total Received (and operating Income), Total Paid (and operating Expenses), Net Cash Flow, Closing Cash Balance, Outstanding Receivables, Outstanding Liabilities, and Outstanding Debtor Count.",
            "<b>Carry Forward Closing Balance:</b> Copies the current period's calculated Closing Cash Balance into next month's <font name='Consolas' size='9'>opening_cents</font> with <font name='Consolas' size='9'>source = 'carried_forward'</font>. Prerequisites: zero unreconciled loan/repayment discrepancies and an unlocked target period. Requires explicit confirmation; if the target period already has an opening balance, FinTrack warns before updating and logs both previous and new values in <font name='Consolas' size='9'>accounting_audit_log</font>.",
            "<b>Lock / Unlock Period:</b> Toggles <font name='Consolas' size='9'>period_balances.locked</font> for the selected month. Locked periods reject new transactions, cash edits, deletions, repayments, and opening-balance adjustments until explicitly unlocked. Every lock/unlock transition is recorded in the audit log.",
            "<b>Set / Adjust Opening Balance:</b> Allows initializing or correcting a period's opening cash balance with a mandatory reason recorded in <font name='Consolas' size='9'>accounting_audit_log</font>.",
            "<b>Balance Reconciliation:</b> Accepts your observed real-world cash/bank balance, compares it against FinTrack's calculated Closing Cash Balance, computes <font name='Consolas' size='9'>difference_cents = expected_cents - calculated_cents</font>, and records a <font name='Consolas' size='9'>matched</font> or <font name='Consolas' size='9'>discrepancy</font> snapshot in <font name='Consolas' size='9'>reconciliations</font>.",
        ],
        styles,
    )
    add_callout(
        story,
        "Accounting Precision Note on Carry-Forward",
        "Month-to-month cash carry-forward transfers only your cumulative cash closing balance into the next period's "
        "opening cash balance. It is not a universal double-entry closing entry: open Receivables (money lent) and "
        "Liabilities (money borrowed) remain tracked independently on the Debtors ledger and are never folded into "
        "cash on hand until an actual repayment occurs.",
        styles,
        warn=False,
    )
    add_screenshot(story, "08-tools-month-end.png", "Figure 2.8: Accounting Tools — Month-End Review modal with Carry Forward and Lock Period controls.", styles)


def append_part_3(story: list, styles: dict) -> None:
    add_part(story, "Part III", "Settings and Customisation", "part-3", styles)
    add_p(
        story,
        "Press <b>S</b> from the Homepage or Dashboard (or click <b>Settings</b> in the Dashboard footer) to open the "
        "centered Settings modal overlay. The active workspace remains visible behind a dimmed backdrop. Fifteen "
        "categories are organized into five left-sidebar groups. All staged changes show "
        "<font name='Consolas' size='9'>[!] UNSAVED CHANGES</font> until you activate <b>Save</b> "
        "(persisting to SQLite and displaying <font name='Consolas' size='9'>[√] ALL CHANGES SAVED</font>), "
        "<b>Cancel</b> (discarding staged edits), or <b>Reset</b> (restoring defaults where applicable). Pressing "
        "<font name='Consolas' size='9'>Esc</font> with unsaved edits opens an explicit Save / Discard / Cancel guard.",
        styles,
    )
    add_screenshot(story, "09-settings-general.png", "Figure 3.1: Centered Settings modal showing the 15-section sidebar and General Preferences.", styles)

    # General, Currency, Date & Time
    add_h1(story, "3.1 General, Currency, and Date & Time", "sec-3-1", styles)
    add_bullets(
        story,
        [
            "<b>General:</b> Displays active summary configuration (current currency, theme preset, date format, reminders status) with quick links to Currency and Appearance.",
            "<b>Currency:</b> Selects the display currency code from eight supported codes: <b>INR</b>, <b>USD</b> (initial seeded default), <b>EUR</b>, <b>GBP</b>, <b>JPY</b>, <b>CAD</b>, <b>AUD</b>, and <b>AED</b>. Precision is fixed at two decimal places (integer minor units). Changing currency updates the display symbol/code only—stored amounts are <i>never</i> exchange-rate converted.",
            "<b>Date &amp; Time:</b> Chooses the display date format among <font name='Consolas' size='9'>YYYY-MM-DD (ISO)</font> (default), <font name='Consolas' size='9'>DD/MM/YYYY</font>, and <font name='Consolas' size='9'>MM/DD/YYYY</font>. Internally, SQLite always stores canonical ISO <font name='Consolas' size='9'>YYYY-MM-DD</font> strings for reliable chronological sorting. Also toggles 24-hour vs. 12-hour clock display in the top utility bar.",
        ],
        styles,
    )

    # Appearance
    add_h1(story, "3.2 Appearance and Live Theme Preview", "sec-3-2", styles)
    add_p(
        story,
        "Under <b>GENERAL &rarr; Appearance</b>, FinTrack provides five built-in themes and eight customizable "
        "colour slots. Selecting a preset or cycling any colour slot immediately updates the <b>LIVE THEME PREVIEW</b> "
        "panel (showing Normal, Hovered, and Selected button states alongside Incoming, Outgoing, and Warning examples) "
        "before you save.",
        styles,
    )
    add_table(
        story,
        ["Built-In Theme Preset", "Visual Character &amp; Key Palette"],
        [
            ("Midnight Blue (Default)", "Deep #080A0F main canvas, #0F121C/#141824 surfaces, #58A6FF blue incoming/primary accent, #BC8CFF purple outgoing accent, #E3B341 amber debt/warning."),
            ("Midnight Purple", "Midnight dark canvas with #BC8CFF purple primary emphasis and balanced blue/amber semantic cues."),
            ("Monochrome", "High-contrast neutral grayscale palette with restrained brightness hierarchy for distraction-free terminals."),
            ("Graphite", "Neutral slate-charcoal surfaces with soft blue and violet semantic indicators."),
            ("Deep Ocean", "Cool deep-navy surfaces tuned for low-glare extended sessions."),
        ],
        [44, 122],
        styles,
    )
    add_p(
        story,
        "Custom colour slots exposed in the UI are: <i>Background</i>, <i>Primary Accent</i>, <i>Secondary Accent</i>, "
        "<i>Incoming Colour</i>, <i>Outgoing Colour</i>, <i>Debt / Warning</i>, <i>Normal Text</i>, <i>Muted Text</i>, "
        "<i>Border Colour</i>, and <i>Selected Bg</i>. Note: compact/comfortable interface density toggle is not "
        "currently exposed as a separate setting in v0.1.0; layout spacing adapts automatically to terminal dimensions.",
        styles,
    )
    add_screenshot(story, "10-settings-appearance.png", "Figure 3.2: Appearance settings with five presets, custom colour slots, and Live Theme Preview.", styles)

    # Keyboard Shortcuts
    add_h1(story, "3.3 Keyboard Shortcuts", "sec-3-3", styles)
    add_p(
        story,
        "Under <b>INTERFACE &rarr; Keyboard Shortcuts</b>, all 24 global actions can be rebound using live "
        "key-combination capture. Select an action, click or press Enter on <b>Change Shortcut</b>, press the desired "
        "key or modifier combination (<font name='Consolas' size='9'>Ctrl</font>, <font name='Consolas' size='9'>Alt</font>, "
        "<font name='Consolas' size='9'>Shift</font> + primary key), release to confirm (or press <font name='Consolas' size='9'>Esc</font> "
        "to cancel), and click <b>Save</b> to persist to SQLite. Modifier-only presses are ignored, and duplicate bindings "
        "trigger an immediate conflict warning (<font name='Consolas' size='9'>SHORTCUT ALREADY IN USE</font>) and block "
        "saving until resolved. Use <b>Reset</b> to restore defaults.",
        styles,
    )
    kb_rows = [
        ("Open Dashboard", "D", "keybind.open_dashboard", "Add Entry", "A", "keybind.add_transaction"),
        ("Open Transactions", "T", "keybind.open_transactions", "Search Transactions", "/", "keybind.search_transactions"),
        ("Open Contributions", "C", "keybind.open_contributions", "Toggle Date Sort", "O", "keybind.toggle_sort"),
        ("Open Debtors", "B", "keybind.open_debtors", "Toggle All History", "Y", "keybind.toggle_history"),
        ("Open Reports", "R", "keybind.open_reports", "Edit Transaction", "E", "keybind.edit_selected"),
        ("Open Tools", "M", "keybind.open_tools", "Delete Transaction", "X", "keybind.delete_selected"),
        ("Open Settings", "S", "keybind.open_settings", "Add Contribution", "N", "keybind.add_contribution"),
        ("Open Homepage", "H", "keybind.open_home", "Settle Contribution", "U", "keybind.settle_contribution"),
        ("Previous Month", "[", "keybind.prev_month", "Add Debtor (Lent)", "L", "keybind.add_debtor"),
        ("Next Month", "]", "keybind.next_month", "Record Borrowing", "W", "keybind.record_borrowing"),
        ("Previous Year", "{", "keybind.prev_year", "Record Repayment", "P", "keybind.record_repayment"),
        ("Next Year", "}", "keybind.next_year", "Quit Application", "Q", "keybind.quit"),
    ]
    add_table(
        story,
        ["Action", "Key", "Setting Key", "Action", "Key", "Setting Key"],
        kb_rows,
        [30, 10, 43, 30, 10, 43],
        styles,
        code_cols={1, 2, 4, 5},
    )

    # Mouse, Navigation, Financial, Data, About
    add_h1(story, "3.4 Mouse, Navigation, and Financial Preferences", "sec-3-4", styles)
    add_bullets(
        story,
        [
            "<b>Mouse Settings:</b> Mouse capture is automatically active for all buttons, table rows, dropdowns, and calendar dates. Users can toggle <b>Show Keyboard Shortcut on Hover</b> (compact non-overlapping hover tooltips) and cycle <b>Scroll Wheel Speed</b> (<font name='Consolas' size='9'>scroll_step</font> lines per wheel notch).",
            "<b>Navigation Preferences:</b> Configures default <b>Transaction Date Ordering</b> (Newest First / Oldest First), <b>Transactions Scope</b> (Selected Month / All History), and <b>Debtors Default View</b> (Outstanding / All). Screen transitions maintain a navigation stack so <font name='Consolas' size='9'>← Back</font> and <font name='Consolas' size='9'>Esc</font> restore prior context cleanly without exiting the application.",
            "<b>Categories:</b> Click <b>+ Add Category</b> to add a trimmed, unique category name; click any existing category chip (<font name='Consolas' size='9'>Name ×</font>) to remove it. Categories currently referenced by transactions cannot be deleted.",
            "<b>Transaction Preferences:</b> Displays default sort direction, default description (<font name='Consolas' size='9'>N/A</font>), actual-date grouping policy, and the debt audit protection rule.",
            "<b>Reminder Settings:</b> Toggles <b>Status Bar Debt Reminders</b>. When enabled, FinTrack highlights loans that are overdue or due within 7 days in the bottom status bar.",
        ],
        styles,
    )

    add_h1(story, "3.5 Data Management and Application Information", "sec-3-9", styles)
    add_bullets(
        story,
        [
            "<b>Database Info:</b> Displays the resolved database file path, engine summary (bundled SQLite, WAL journaling, Foreign Keys ON), current loan/repayment discrepancy count, and a <b>Run Integrity Check</b> button executing <font name='Consolas' size='9'>PRAGMA integrity_check</font> and <font name='Consolas' size='9'>PRAGMA foreign_key_check</font>.",
            "<b>Backup:</b> Displays the latest detected backup path and creates a new atomic snapshot (<font name='Consolas' size='9'>finance-backup-YYYYMMDD-HHMMSS.sqlite3</font>) using SQLite's Online Backup API.",
            "<b>Restore:</b> Validates the latest timestamped backup (regular file, integrity check, foreign-key check, schema version &le; 2, required tables), writes an automatic recovery snapshot (<font name='Consolas' size='9'>finance.before-restore.sqlite3</font>), and restores atomically.",
            "<b>Export:</b> Exports transactions to <font name='Consolas' size='9'>fintrack-export-YYYYMMDD-HHMMSS.csv</font> with spreadsheet formula-injection neutralization and no-overwrite protection.",
            "<b>About &amp; Version:</b> Displays product version (<font name='Consolas' size='9'>v0.1.0</font>), offline-first Rust/Ratatui/SQLite stack summary, and MIT License attribution.",
        ],
        styles,
    )
    add_screenshot(story, "11-settings-backup.png", "Figure 3.3: Settings -> DATA -> Backup panel for atomic SQLite snapshots.", styles)
