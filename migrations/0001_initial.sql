CREATE TABLE categories (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE persons (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE transactions (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN (
        'cash_received', 'cash_given', 'money_lent', 'money_borrowed',
        'repayment_received', 'repayment_made'
    )),
    amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
    date TEXT NOT NULL CHECK (date GLOB '????-??-??'),
    description TEXT NOT NULL,
    category_id INTEGER REFERENCES categories(id),
    person_id INTEGER REFERENCES persons(id),
    loan_id INTEGER,
    notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX transactions_date_idx ON transactions(date);
CREATE INDEX transactions_kind_date_idx ON transactions(kind, date);
CREATE INDEX transactions_category_idx ON transactions(category_id);
CREATE INDEX transactions_person_idx ON transactions(person_id);

CREATE TABLE loans (
    id INTEGER PRIMARY KEY,
    direction TEXT NOT NULL CHECK (direction IN ('lent', 'borrowed')),
    person_id INTEGER NOT NULL REFERENCES persons(id),
    principal_cents INTEGER NOT NULL CHECK (principal_cents > 0),
    repaid_cents INTEGER NOT NULL DEFAULT 0 CHECK (repaid_cents >= 0),
    lent_on TEXT NOT NULL CHECK (lent_on GLOB '????-??-??'),
    due_on TEXT CHECK (due_on IS NULL OR due_on GLOB '????-??-??'),
    description TEXT NOT NULL,
    notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    CHECK (repaid_cents <= principal_cents)
);

CREATE INDEX loans_person_idx ON loans(person_id);
CREATE INDEX loans_due_idx ON loans(due_on);
CREATE INDEX loans_direction_idx ON loans(direction);

CREATE TABLE repayments (
    id INTEGER PRIMARY KEY,
    loan_id INTEGER NOT NULL REFERENCES loans(id),
    transaction_id INTEGER NOT NULL UNIQUE REFERENCES transactions(id),
    amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
    date TEXT NOT NULL CHECK (date GLOB '????-??-??'),
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE contributions (
    id INTEGER PRIMARY KEY,
    nature TEXT NOT NULL CHECK (nature IN (
        'personal', 'from_other', 'distributed', 'held_by_other', 'owed_back'
    )),
    amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
    outstanding_cents INTEGER NOT NULL DEFAULT 0 CHECK (
        outstanding_cents >= 0 AND outstanding_cents <= amount_cents
    ),
    date TEXT NOT NULL CHECK (date GLOB '????-??-??'),
    contributor_id INTEGER REFERENCES persons(id),
    recipient_id INTEGER REFERENCES persons(id),
    description TEXT NOT NULL,
    notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX contributions_date_idx ON contributions(date);
CREATE INDEX contributions_nature_date_idx ON contributions(nature, date);
CREATE INDEX contributions_contributor_idx ON contributions(contributor_id);
CREATE INDEX contributions_recipient_idx ON contributions(recipient_id);

CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

INSERT INTO settings (key, value) VALUES
    ('currency', 'USD'),
    ('date_format', '%Y-%m-%d'),
    ('theme', 'dark_navy'),
    ('default_category', ''),
    ('reminders_enabled', 'true');
