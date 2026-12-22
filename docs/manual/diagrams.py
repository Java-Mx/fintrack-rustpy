"""Crisp vector architecture, event-flow, schema ER, backup/restore, and installation
diagrams built natively with ReportLab Graphics primitives (infinitely sharp in PDF)."""

from reportlab.graphics.shapes import Drawing, Line, Polygon, Rect, String
from reportlab.lib import colors

C_BG = colors.white
C_BOX = colors.HexColor("#F8FAFC")
C_BOX_HI = colors.HexColor("#EFF4FF")
C_BOX_WARN = colors.HexColor("#FFFBF0")
C_STROKE = colors.HexColor("#94A3B8")
C_BLUE = colors.HexColor("#1D4ED8")
C_CHARCOAL = colors.HexColor("#111827")
C_MUTED = colors.HexColor("#475569")
C_WARN = colors.HexColor("#B45309")


def _box(d: Drawing, x: float, y: float, w: float, h: float, title: str, lines: list[str],
         fill=C_BOX, stroke=C_STROKE, title_color=C_CHARCOAL, rx: float = 4):
    d.add(Rect(x, y, w, h, rx=rx, ry=rx, fillColor=fill, strokeColor=stroke, strokeWidth=0.85))
    d.add(String(x + w / 2, y + h - 13, title, textAnchor="middle", fontName="Inter-SemiBold", fontSize=8.0, fillColor=title_color))
    cy = y + h - 24
    for ln in lines:
        d.add(String(x + w / 2, cy, ln, textAnchor="middle", fontName="Consolas", fontSize=6.8, fillColor=C_MUTED))
        cy -= 9.5


def _arrow(d: Drawing, x1: float, y1: float, x2: float, y2: float, color=C_BLUE):
    d.add(Line(x1, y1, x2, y2, strokeColor=color, strokeWidth=0.9))
    # Simple directional arrowhead
    dx, dy = x2 - x1, y2 - y1
    length = max((dx * dx + dy * dy) ** 0.5, 1e-6)
    ux, uy = dx / length, dy / length
    px, py = -uy, ux
    size = 4.2
    p1 = (x2, y2)
    p2 = (x2 - ux * size + px * 2.3, y2 - uy * size + py * 2.3)
    p3 = (x2 - ux * size - px * 2.3, y2 - uy * size - py * 2.3)
    d.add(Polygon([p1[0], p1[1], p2[0], p2[1], p3[0], p3[1]], fillColor=color, strokeColor=color, strokeWidth=0.3))


def draw_architecture_diagram() -> Drawing:
    w, h = 468, 224
    d = Drawing(w, h)
    d.add(Rect(0, 0, w, h, fillColor=C_BG, strokeColor=colors.HexColor("#E2E8F0"), strokeWidth=0.6))

    # Layer 1: Terminal UI
    _box(d, 14, 162, 440, 48, "Terminal Presentation Layer  (src/main.rs, src/ui/*)",
         ["Crossterm (raw mode, alternate screen, mouse capture, panic hook)",
          "Ratatui (home, dashboard, screens, dialogs, settings, tools, calendar, components)"],
         fill=C_BOX_HI, stroke=C_BLUE, title_color=C_BLUE)

    # Layer 2: Application Controller
    _box(d, 14, 96, 212, 50, "Application State & Dispatch  (src/app.rs)",
         ["Navigation stack, modal priority, hitboxes",
          "Contextual focus, form state, auto-tab"],
         fill=C_BOX, stroke=C_STROKE)
    _box(d, 242, 96, 212, 50, "Input, Themes & Domain Core",
         ["keybindings.rs (24 remappable actions)",
          "theme.rs (5 presets) | finance.rs (i64 cents)"],
         fill=C_BOX, stroke=C_STROKE)

    # Layer 3: SQLite Storage
    _box(d, 14, 16, 286, 62, "Local Persistence Engine  (src/db.rs, rusqlite bundled SQLite 3)",
         ["PRAGMA foreign_keys = ON | journal_mode = WAL | synchronous = NORMAL",
          "migrations/0001_initial.sql + 0002_accounting_periods.sql (user_version = 2)",
          "Atomic transactions, path traversal guards, backup & CSV export"],
         fill=C_BOX, stroke=C_CHARCOAL)
    _box(d, 314, 16, 140, 62, "Windows Local Files",
         ["%APPDATA%\\...\\data\\",
          "finance.sqlite3",
          "finance-backup-*.sqlite3",
          "fintrack-export-*.csv"],
         fill=C_BOX_WARN, stroke=C_WARN, title_color=C_WARN)

    _arrow(d, 120, 162, 120, 146)
    _arrow(d, 348, 146, 348, 162)
    _arrow(d, 226, 121, 242, 121)
    _arrow(d, 120, 96, 120, 78)
    _arrow(d, 300, 47, 314, 47, color=C_WARN)
    return d


def draw_event_flow_diagram() -> Drawing:
    w, h = 468, 134
    d = Drawing(w, h)
    d.add(Rect(0, 0, w, h, fillColor=C_BG, strokeColor=colors.HexColor("#E2E8F0"), strokeWidth=0.6))

    steps = [
        (10, "1. Poll Input", ["event::poll(1s)", "Key / Mouse", "Resize / Clock"]),
        (102, "2. Priority Gate", ["Popup > Confirm", "> Form > Modal", "> Active Screen"]),
        (194, "3. Dispatch", ["handle_key_event", "handle_mouse", "UiAction enum"]),
        (286, "4. Persist", ["Validate input", "SQLite Txn", "app.refresh()"]),
        (378, "5. Render", ["hitboxes.clear()", "ui::draw(frame)", "Crossterm flush"]),
    ]
    for x, title, lines in steps:
        _box(d, x, 38, 82, 66, title, lines, fill=C_BOX_HI if "Priority" in title else C_BOX,
             stroke=C_BLUE if "Priority" in title else C_STROKE)
    for x in (92, 184, 276, 368):
        _arrow(d, x, 71, x + 10, 71)

    # Loop-back return line
    d.add(Line(419, 38, 419, 18, strokeColor=C_MUTED, strokeWidth=0.8))
    d.add(Line(419, 18, 51, 18, strokeColor=C_MUTED, strokeWidth=0.8))
    _arrow(d, 51, 18, 51, 38, color=C_MUTED)
    d.add(String(234, 8, "Event Loop continues until UiAction::Quit (terminal raw mode & alternate screen always restored)",
                 textAnchor="middle", fontName="Inter", fontSize=7.2, fillColor=C_MUTED))
    return d


def draw_schema_er_diagram() -> Drawing:
    w, h = 468, 220
    d = Drawing(w, h)
    d.add(Rect(0, 0, w, h, fillColor=C_BG, strokeColor=colors.HexColor("#E2E8F0"), strokeWidth=0.6))

    # Row 1: Core lookup & transaction entities
    _box(d, 10, 146, 98, 60, "categories", ["PK id", "UNIQUE name", "created_at"], fill=C_BOX)
    _box(d, 126, 134, 138, 72, "transactions",
         ["PK id | kind (6 types)", "amount_cents > 0 | date", "FK category_id, person_id", "loan_id | description"],
         fill=C_BOX_HI, stroke=C_BLUE, title_color=C_BLUE)
    _box(d, 282, 146, 96, 60, "persons", ["PK id", "UNIQUE name", "notes"], fill=C_BOX)
    _box(d, 390, 146, 68, 60, "settings", ["PK key", "value", "(KV store)"], fill=C_BOX)

    # Row 2: Loans, Repayments, Contributions
    _box(d, 10, 68, 126, 56, "repayments",
         ["PK id | FK loan_id", "UNIQUE FK transaction_id", "amount_cents > 0 | date"], fill=C_BOX)
    _box(d, 154, 60, 136, 64, "loans",
         ["PK id | direction (lent/borr)", "FK person_id | due_on", "principal_cents, repaid_cents", "CHECK repaid <= principal"],
         fill=C_BOX_WARN, stroke=C_WARN, title_color=C_WARN)
    _box(d, 308, 64, 150, 60, "contributions",
         ["PK id | nature (5 types)", "amount_cents, outstanding", "FK contributor_id, recipient_id"], fill=C_BOX)

    # Row 3: Accounting Period Tables (migration 0002)
    _box(d, 10, 10, 146, 44, "period_balances",
         ["PK period (YYYY-MM) | locked", "opening_cents | source"], fill=C_BOX)
    _box(d, 166, 10, 146, 44, "accounting_audit_log",
         ["PK id | period | action", "previous_cents -> new_cents"], fill=C_BOX)
    _box(d, 322, 10, 136, 44, "reconciliations",
         ["PK id | period | status", "expected vs calculated"], fill=C_BOX)

    # Foreign key arrows
    _arrow(d, 126, 176, 108, 176)         # transactions -> categories
    _arrow(d, 264, 176, 282, 176)         # transactions -> persons
    _arrow(d, 136, 96, 154, 96, C_WARN)   # repayments -> loans
    _arrow(d, 73, 124, 146, 148)          # repayments -> transactions
    _arrow(d, 250, 124, 310, 146, C_WARN) # loans -> persons
    _arrow(d, 360, 124, 336, 146)         # contributions -> persons
    return d


def draw_backup_restore_diagram() -> Drawing:
    w, h = 468, 128
    d = Drawing(w, h)
    d.add(Rect(0, 0, w, h, fillColor=C_BG, strokeColor=colors.HexColor("#E2E8F0"), strokeWidth=0.6))

    _box(d, 10, 34, 98, 68, "1. Source Backup", ["SQLite Online", "Backup API", "finance-backup-", "*.sqlite3"], fill=C_BOX_HI, stroke=C_BLUE)
    _box(d, 124, 24, 120, 86, "2. Pre-Restore Checks",
         ["Reject '..' & symlinks", "PRAGMA integrity_check", "PRAGMA foreign_key_check", "Check user_version <= 2", "Verify required tables"],
         fill=C_BOX_WARN, stroke=C_WARN, title_color=C_WARN)
    _box(d, 260, 34, 98, 68, "3. Safety Copy", ["Atomic snapshot", "finance.before-", "restore.sqlite3", "(auto recovery)"], fill=C_BOX)
    _box(d, 374, 34, 84, 68, "4. Restore", ["SQLite Backup", "into live DB", "app.refresh()", "Status report"], fill=C_BOX_HI, stroke=C_BLUE)

    _arrow(d, 108, 68, 124, 68)
    _arrow(d, 244, 68, 260, 68, C_WARN)
    _arrow(d, 358, 68, 374, 68)
    d.add(String(234, 9, "Any validation failure aborts restore cleanly before touching the active financial database.",
                 textAnchor="middle", fontName="Inter", fontSize=7.2, fillColor=C_MUTED))
    return d


def draw_install_lifecycle_diagram() -> Drawing:
    w, h = 468, 134
    d = Drawing(w, h)
    d.add(Rect(0, 0, w, h, fillColor=C_BG, strokeColor=colors.HexColor("#E2E8F0"), strokeWidth=0.6))

    _box(d, 10, 42, 96, 68, "1. Verify Hash", ["SHA256SUMS.txt", "Get-FileHash", "(Authenticode", "when signed)"], fill=C_BOX)
    _box(d, 120, 42, 110, 68, "2. Per-User Install", ["%LOCALAPPDATA%\\", "Programs\\FinTrack", "Start Menu + HKCU", "No Admin Needed"], fill=C_BOX_HI, stroke=C_BLUE)
    _box(d, 244, 42, 98, 68, "3. In-Place Upgrade", ["Same AppId GUID", "Updates binaries", "Ledger DB in", "%APPDATA% safe"], fill=C_BOX)
    _box(d, 356, 74, 102, 46, "4A. Normal Uninstall", ["Removes binaries", "Keeps finance.sqlite3"], fill=C_BOX_HI, stroke=C_BLUE)
    _box(d, 356, 18, 102, 46, "4B. Complete Removal", ["Double confirmation", "Deletes managed dir"], fill=C_BOX_WARN, stroke=C_WARN, title_color=C_WARN)

    _arrow(d, 106, 76, 120, 76)
    _arrow(d, 230, 76, 244, 76)
    _arrow(d, 342, 88, 356, 94)
    _arrow(d, 342, 62, 356, 44, C_WARN)
    d.add(String(175, 16, "Program files and user financial data remain strictly separated throughout lifecycle.",
                 textAnchor="middle", fontName="Inter", fontSize=7.2, fillColor=C_MUTED))
    return d
