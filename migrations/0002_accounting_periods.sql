CREATE TABLE period_balances (
    period TEXT PRIMARY KEY CHECK (period GLOB '????-??'),
    opening_cents INTEGER NOT NULL DEFAULT 0,
    source TEXT NOT NULL CHECK (source IN ('initial', 'carried_forward', 'manual_adjustment')),
    source_period TEXT CHECK (source_period IS NULL OR source_period GLOB '????-??'),
    effective_date TEXT NOT NULL CHECK (effective_date GLOB '????-??-??'),
    reason TEXT NOT NULL DEFAULT '',
    locked INTEGER NOT NULL DEFAULT 0 CHECK (locked IN (0, 1)),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE accounting_audit_log (
    id INTEGER PRIMARY KEY,
    period TEXT NOT NULL CHECK (period GLOB '????-??'),
    action TEXT NOT NULL CHECK (action IN (
        'carry_forward', 'opening_balance_set', 'opening_balance_adjusted',
        'reconciliation', 'period_locked', 'period_unlocked'
    )),
    previous_cents INTEGER,
    new_cents INTEGER,
    reason TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX accounting_audit_period_idx ON accounting_audit_log(period, id);

CREATE TABLE reconciliations (
    id INTEGER PRIMARY KEY,
    period TEXT NOT NULL CHECK (period GLOB '????-??'),
    expected_cents INTEGER NOT NULL,
    calculated_cents INTEGER NOT NULL,
    difference_cents INTEGER NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('matched', 'discrepancy')),
    notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX reconciliations_period_idx ON reconciliations(period, id);
