# Architecture Overview — FinTrack-RustPy

This document describes the technical architecture, accounting model, database schema, event routing pipeline, and rendering design of **FinTrack-RustPy** (`fintrack-rustpy`).

---

## 1. High-Level Layers

FinTrack-RustPy is structured into four cleanly separated layers inside a single native Rust binary:

```text
┌───────────────────────────────────────────────────────────────────┐
│  src/main.rs                                                      │
│  Terminal Lifecycle · Event Loop · Panic Hook · Clock Tick        │
└───────────────────────────────┬───────────────────────────────────┘
                                │ KeyEvent / MouseEvent / Resize
                                ▼
┌───────────────────────────────────────────────────────────────────┐
│  src/app.rs  +  src/keybindings.rs  +  src/finance.rs             │
│  State Machine · Modal Isolation · Focus/Cursor · Workflows       │
└──────────────┬──────────────────────────────────┬─────────────────┘
               │ Read-only & hitbox state         │ Validated mutations
               ▼                                  ▼
┌──────────────────────────────┐   ┌────────────────────────────────┐
│  src/ui/*                    │   │  src/db.rs  +  src/models.rs   │
│  Ratatui Views · Theme ·     │   │  SQLite (WAL + FK ON) ·        │
│  Shared Nav/Button/Input     │   │  Migrations · Accounting Core  │
└──────────────────────────────┘   └────────────────────────────────┘
```

- **Strict separation of concerns**: Rendering modules (`src/ui/*`) never execute SQLite queries or blocking filesystem I/O; they render strictly from in-memory snapshots refreshed by `App::refresh(&database)`.
- **Offline-first boundary**: Zero networking crates exist in `Cargo.toml`.

---

## 2. Accounting & Financial Data Model

All monetary values are stored as exact signed 64-bit integer minor units (`i64`, e.g., cents/paise) bounded by `MAX_AMOUNT_CENTS = 99_999_999_999_999`. Floating-point arithmetic is never used for financial storage or totals.

### Financial Classifications

| Concept | Storage | Cash Effect | Accounting Meaning |
| --- | --- | --- | --- |
| `cash_received` | `transactions` | `+amount` | Period income received |
| `cash_given` | `transactions` | `-amount` | Period expense paid |
| `money_lent` | `transactions` + `loans` (`lent`) | `-amount` | Asset receivable (not an expense) |
| `money_borrowed` | `transactions` + `loans` (`borrowed`) | `+amount` | Liability owed (not income) |
| `repayment_received` | `transactions` + `repayments` | `+amount` | Principal recovery reducing receivable |
| `repayment_made` | `transactions` + `repayments` | `-amount` | Principal payment reducing liability |
| Contributions | `contributions` | Separate | Personal/shared pool tracking (separate from cash flow) |

### Period Balance & Carry-Forward Equation

For any accounting month `YYYY-MM`:

$$\text{Closing Cash Balance} = \text{Opening Cash Balance} + \text{Cash Inflows} - \text{Cash Outflows}$$

- Negative closing cash balances are preserved faithfully and never clamped to zero.
- **Carry Forward Balance** (`Database::carry_forward_balance`) creates or updates the next month's row in `period_balances` (`source = 'carried_forward'`) and appends an entry to `accounting_audit_log`. It is idempotent, never generates a fake income transaction, leaves historical transactions and outstanding debts intact, and refuses to execute if loan discrepancies exist or the target period is locked.
- **Balance Reconciliation** (`Database::record_reconciliation`) records `matched` or `discrepancy` snapshots in `reconciliations` + `accounting_audit_log` without silently creating adjustment transactions.

---

## 3. SQLite Schema & Migrations

Migrations live under `migrations/` and are embedded at compile time via `include_str!`. Versioning is tracked via both `PRAGMA user_version` and `schema_migrations`:

1. **`migrations/0001_initial.sql`** (v1):
   - `persons`, `categories`, `loans`, `transactions`, `repayments`, `contributions`, `settings`.
   - Enforces foreign keys (`PRAGMA foreign_keys = ON`), `CHECK` constraints on transaction kinds and positive amounts, and indexes on transaction dates/kinds.
2. **`migrations/0002_accounting_periods.sql`** (v2):
   - `period_balances` (opening balance, source, source period, effective date, reason, `locked` flag).
   - `reconciliations` (period, expected, calculated, difference, status, notes, timestamp).
   - `accounting_audit_log` (append-only audit trail for opening balances, carry-forwards, period locks, and reconciliations).

Migrations are strictly **append-only**: existing migrations are never edited in place, and database upgrades never delete user records.

---

## 4. Event Routing & Modal Keyboard Priority

`App::handle_key_event` processes `Press`, `Release`, and safe `Repeat` events through a strict priority stack so modals never leak keyboard events to background screens:

1. **Shortcut Recording (`shortcut_capture`)**: Captures complete key combinations (`Ctrl`/`Alt`/`Shift` + primary key), ignores modifier-only presses and repeat events, confirms on key release (when `REPORT_EVENT_TYPES` is supported) or `Enter` / `Ctrl+Enter` / clicking `Save`.
2. **Unsaved Changes Confirmation (`settings_discard_confirm`)**: `←`/`→`/`Tab` cycles `Save` / `Discard` / `Cancel`; `Enter` activates focused choice; `Esc` cancels.
3. **Delete Confirmation (`confirmation_id`)**: `←`/`→`/`Tab` toggles `Delete` / `Cancel`; `Enter` activates focused choice.
4. **Popups (`popup`)**: Dropdown pickers and interactive calendar (`←`/`→`/`↑`/`↓`/`PageUp`/`PageDown`/`Home`/`Enter`/`Esc`).
5. **Tools Modal (`tools_view`)**: Menu navigation, footer button focus, and text-cursor input for Opening Balance & Reconciliation forms.
6. **Form Dialogs (`form_mode`)**: Field focus, auto-tab progression, `←`/`→` Save/Cancel toggle, and UTF-8 safe mid-string cursor editing (`Left`/`Right`/`Home`/`End`/`Backspace`/`Delete`).
7. **Transaction Search (`searching`)**: Cursor-aware inline search query entry.
8. **Settings Modal (`is_in_settings()`)**: Isolated sidebar ↔ content arrow navigation and `Ctrl+Enter` atomic save — always returns early without reaching background shortcuts.
9. **Main Workspace Screens**: Contextual arrow navigation (`Dashboard` panes + `Shift+←/→` months; filter/view tab cycling on `Transactions`, `Contributions`, `Debtors`, `Reports`) followed by configurable `KeyBindings::resolve`.

---

## 5. UI Component & Theme Architecture

- **Dynamic Theme Engine (`src/ui/theme.rs`)**: 5 presets (`Midnight Blue` default, `Midnight Purple`, `Monochrome`, `Graphite`, `Deep Ocean`) + 10 customizable colour slots persisted in `settings`. Automatically adapts colour output based on detected terminal capability (`TrueColor`, `Ansi256`, `Basic16`).
- **Shared Navigation Strip (`src/ui/components.rs`)**: Both top header (`draw_utility_bar`) and bottom footer (`draw_footer_bar`) render through `draw_nav_strip_shell` at identical `NAV_STRIP_HEIGHT = 2`.
- **Hitbox Geometry**: Every interactive control registers its exact rendered `Rect` into `app.hitboxes` during the frame draw, ensuring mouse hover, click, and tooltip placement stay synchronized across terminal resizes.
