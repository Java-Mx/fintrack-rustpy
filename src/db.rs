use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Component, Path, PathBuf},
    time::Duration,
};

use chrono::{Local, NaiveDate};
use directories::ProjectDirs;
use rusqlite::{Connection, OpenFlags, OptionalExtension, Transaction, backup::Backup, params};
use thiserror::Error;

use crate::{
    finance::{next_month, prev_month},
    models::{
        AuditLogEntry, CarryForwardOutcome, ContributionNature, ContributionRecord,
        ContributionShare, DashboardSummary, LoanRecord, MAX_AMOUNT_CENTS, MonthEndReview,
        MonthlyReport, NewContribution, NewTransaction, PeriodBalanceRecord, ReconciliationRecord,
        RepaymentRecord, TransactionKind, TransactionRecord,
    },
};

const INITIAL_MIGRATION: &str = include_str!("../migrations/0001_initial.sql");
const ACCOUNTING_MIGRATION: &str = include_str!("../migrations/0002_accounting_periods.sql");
const CURRENT_SCHEMA_VERSION: i64 = 2;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid financial operation: {0}")]
    Invalid(String),
    #[error("application data directory is unavailable")]
    DataDirectory,
}

pub struct Database {
    connection: Connection,
    path: PathBuf,
}

impl Database {
    pub fn default_data_dir() -> Result<PathBuf, DbError> {
        if let Ok(custom) = std::env::var("FINTRACK_DATA_DIR") {
            let trimmed = custom.trim();
            if !trimmed.is_empty() {
                let path = PathBuf::from(trimmed);
                validate_safe_path(&path)?;
                return Ok(path);
            }
        }
        let project_dirs =
            ProjectDirs::from("com", "PersonalFinanceManager", "PersonalFinanceManager")
                .ok_or(DbError::DataDirectory)?;
        Ok(project_dirs.data_dir().to_path_buf())
    }

    pub fn open_default() -> Result<Self, DbError> {
        let data_dir = Self::default_data_dir()?;
        fs::create_dir_all(&data_dir)?;
        Self::open(data_dir.join("finance.sqlite3"))
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        let path = path.as_ref().to_path_buf();
        validate_safe_path(&path)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let connection = Connection::open(&path)?;
        restrict_file_permissions(&path);
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        Self::migrate(&connection)?;
        Ok(Self { connection, path })
    }

    fn migrate(connection: &Connection) -> Result<(), DbError> {
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL DEFAULT (datetime('now'))
            );",
        )?;
        let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version > CURRENT_SCHEMA_VERSION {
            return Err(DbError::Invalid(format!(
                "database schema version {version} is newer than this application supports"
            )));
        }
        if version < 1 {
            let transaction = connection.unchecked_transaction()?;
            transaction.execute_batch(INITIAL_MIGRATION)?;
            transaction.execute("INSERT INTO schema_migrations (version) VALUES (1)", [])?;
            transaction.pragma_update(None, "user_version", 1)?;
            transaction.commit()?;
        }
        if version < 2 {
            let transaction = connection.unchecked_transaction()?;
            transaction.execute_batch(ACCOUNTING_MIGRATION)?;
            transaction.execute("INSERT INTO schema_migrations (version) VALUES (2)", [])?;
            transaction.pragma_update(None, "user_version", 2)?;
            transaction.commit()?;
        }
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn add_transaction(&mut self, input: &NewTransaction) -> Result<i64, DbError> {
        let description = sanitize_text("description", &input.description, 200, true)?;
        let notes = sanitize_text("notes", &input.notes, 500, false)?;
        let category_clean = sanitize_text("category", &input.category, 40, false)?;
        let person_clean = match input.person.as_deref() {
            Some(p) if !p.trim().is_empty() => Some(sanitize_text("person name", p, 80, true)?),
            _ => None,
        };
        if input.amount.0 <= 0 || input.amount.0 > MAX_AMOUNT_CENTS {
            return Err(DbError::Invalid(
                "amount must be positive and within supported bounds".into(),
            ));
        }
        let period_key = input.date.format("%Y-%m").to_string();
        if self.is_period_locked(&period_key)? {
            return Err(DbError::Invalid(format!(
                "period {period_key} is locked; unlock it in Tools before adding entries"
            )));
        }
        let transaction = self.connection.transaction()?;
        let person_id = match person_clean.as_deref() {
            Some(name) => Some(find_or_create_person(&transaction, name)?),
            None => None,
        };
        let category_id = match category_clean.as_str() {
            "" => None,
            name => {
                transaction.execute(
                    "INSERT INTO categories(name) VALUES (?1) ON CONFLICT(name) DO NOTHING",
                    [name],
                )?;
                Some(transaction.query_row(
                    "SELECT id FROM categories WHERE name = ?1",
                    [name],
                    |row| row.get::<_, i64>(0),
                )?)
            }
        };
        let date = input.date.format("%Y-%m-%d").to_string();
        let record_id = if matches!(
            input.kind,
            TransactionKind::RepaymentReceived | TransactionKind::RepaymentMade
        ) {
            record_repayment(&transaction, input, &date)?
        } else {
            transaction.execute(
                "INSERT INTO transactions
                    (kind, amount_cents, date, description, category_id, person_id, notes)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    input.kind.as_db(),
                    input.amount.0,
                    date,
                    description.as_str(),
                    category_id,
                    person_id,
                    notes.as_str()
                ],
            )?;
            let transaction_id = transaction.last_insert_rowid();
            if matches!(
                input.kind,
                TransactionKind::MoneyLent | TransactionKind::MoneyBorrowed
            ) {
                let person_id = person_id.ok_or_else(|| {
                    DbError::Invalid("a person is required for a loan or borrowing".into())
                })?;
                let direction = if input.kind == TransactionKind::MoneyLent {
                    "lent"
                } else {
                    "borrowed"
                };
                transaction.execute(
                    "INSERT INTO loans
                        (direction, person_id, principal_cents, lent_on, due_on, description, notes)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![
                        direction,
                        person_id,
                        input.amount.0,
                        date,
                        input.due_date.map(|d| d.format("%Y-%m-%d").to_string()),
                        description.as_str(),
                        notes.as_str()
                    ],
                )?;
                let loan_id = transaction.last_insert_rowid();
                transaction.execute(
                    "UPDATE transactions SET loan_id = ?1 WHERE id = ?2",
                    params![loan_id, transaction_id],
                )?;
            }
            transaction_id
        };
        transaction.commit()?;
        Ok(record_id)
    }

    pub fn add_contribution(&mut self, input: &NewContribution) -> Result<i64, DbError> {
        let description = sanitize_text("description", &input.description, 200, true)?;
        let notes = sanitize_text("notes", &input.notes, 500, false)?;
        if input.amount.0 <= 0 || input.amount.0 > MAX_AMOUNT_CENTS {
            return Err(DbError::Invalid(
                "a description and positive amount within bounds are required".into(),
            ));
        }
        let contributor_clean = match input.contributor.as_deref() {
            Some(p) if !p.trim().is_empty() => Some(sanitize_text("contributor", p, 80, true)?),
            _ => None,
        };
        let recipient_clean = match input.recipient.as_deref() {
            Some(p) if !p.trim().is_empty() => Some(sanitize_text("recipient", p, 80, true)?),
            _ => None,
        };
        if input.nature == ContributionNature::FromOther && contributor_clean.is_none() {
            return Err(DbError::Invalid(
                "identify the person making this contribution".into(),
            ));
        }
        if matches!(
            input.nature,
            ContributionNature::Distributed
                | ContributionNature::HeldByOther
                | ContributionNature::OwedBack
        ) && recipient_clean.is_none()
        {
            return Err(DbError::Invalid(
                "identify the person receiving or holding this contribution".into(),
            ));
        }
        let transaction = self.connection.transaction()?;
        let contributor = contributor_clean
            .as_deref()
            .map(|name| find_or_create_person(&transaction, name))
            .transpose()?;
        let recipient = recipient_clean
            .as_deref()
            .map(|name| find_or_create_person(&transaction, name))
            .transpose()?;
        let date = input.date.format("%Y-%m-%d").to_string();
        transaction.execute(
            "INSERT INTO contributions
                (nature, amount_cents, outstanding_cents, date, contributor_id, recipient_id, description, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                input.nature.as_db(),
                input.amount.0,
                if matches!(
                    input.nature,
                    ContributionNature::HeldByOther | ContributionNature::OwedBack
                ) {
                    input.amount.0
                } else {
                    0
                },
                date,
                contributor,
                recipient,
                description.as_str(),
                notes.as_str()
            ],
        )?;
        let id = transaction.last_insert_rowid();
        transaction.commit()?;
        Ok(id)
    }

    pub fn dashboard(&self, date: NaiveDate) -> Result<DashboardSummary, DbError> {
        let month = date.format("%Y-%m").to_string();
        let mut summary = DashboardSummary::default();
        let mut statement = self.connection.prepare(
            "SELECT kind, COALESCE(SUM(amount_cents), 0), COUNT(*)
             FROM transactions WHERE substr(date, 1, 7) = ?1 GROUP BY kind",
        )?;
        let rows = statement.query_map([&month], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?;
        for row in rows {
            let (kind, total, count) = row?;
            summary.transaction_count = summary
                .transaction_count
                .checked_add(count)
                .ok_or_else(|| DbError::Invalid("monthly transaction count overflow".into()))?;
            if let Some(kind) = TransactionKind::from_db(&kind) {
                if kind.cash_effect() > 0 {
                    add_total(&mut summary.incoming_cents, total)?;
                } else {
                    add_total(&mut summary.outgoing_cents, total)?;
                }
            }
        }
        summary.net_cents = summary
            .incoming_cents
            .checked_sub(summary.outgoing_cents)
            .ok_or_else(|| DbError::Invalid("monthly cash flow total overflow".into()))?;
        summary.outstanding_receivables = self.outstanding_total("lent")?;
        summary.discrepancies = self.discrepancy_count()?;
        summary.incoming = self.list_transactions(Some(&month), None, true)?;
        summary.outgoing = self.list_transactions(Some(&month), None, false)?;
        Ok(summary)
    }

    pub fn list_transactions(
        &self,
        month: Option<&str>,
        search: Option<&str>,
        incoming: bool,
    ) -> Result<Vec<TransactionRecord>, DbError> {
        let effect = if incoming { 1 } else { -1 };
        let query = search.unwrap_or("").trim();
        let mut statement = self.connection.prepare(
            "SELECT t.id, t.kind, t.amount_cents, t.date, t.description,
                    COALESCE(c.name, ''), COALESCE(p.name, '')
             FROM transactions t
             LEFT JOIN categories c ON c.id = t.category_id
             LEFT JOIN persons p ON p.id = t.person_id
             WHERE (?1 IS NULL OR substr(t.date, 1, 7) = ?1)
               AND (?2 = '' OR t.description LIKE '%' || ?2 || '%'
                    OR COALESCE(p.name, '') LIKE '%' || ?2 || '%'
                    OR COALESCE(c.name, '') LIKE '%' || ?2 || '%')
               AND ((?3 = 1 AND t.kind IN
                    ('cash_received','money_borrowed','repayment_received'))
                 OR (?3 = -1 AND t.kind IN
                    ('cash_given','money_lent','repayment_made')))
             ORDER BY t.date DESC, t.id DESC",
        )?;
        let rows = statement.query_map(params![month, query, effect], |row| {
            let date: String = row.get(3)?;
            let kind: String = row.get(1)?;
            Ok((
                row.get::<_, i64>(0)?,
                kind,
                row.get::<_, i64>(2)?,
                date,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?;
        rows.map(|row| {
            let (id, kind, amount, date, description, category, person) = row?;
            Ok(TransactionRecord {
                id,
                kind: TransactionKind::from_db(&kind)
                    .ok_or_else(|| DbError::Invalid(format!("unknown transaction type: {kind}")))?,
                amount: crate::models::Money(amount),
                date: NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                    .map_err(|e| DbError::Invalid(e.to_string()))?,
                description,
                category,
                person,
            })
        })
        .collect()
    }

    pub fn monthly_report(&self, year: i32, month: u32) -> Result<MonthlyReport, DbError> {
        let prefix = format!("{year:04}-{month:02}");
        let mut report = MonthlyReport::default();
        let mut statement = self.connection.prepare(
            "SELECT kind, COALESCE(SUM(amount_cents), 0), COUNT(*)
             FROM transactions WHERE substr(date, 1, 7) = ?1 GROUP BY kind",
        )?;
        let rows = statement.query_map([&prefix], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?;
        for row in rows {
            let (kind, amount, count) = row?;
            report.transaction_count = report
                .transaction_count
                .checked_add(count)
                .ok_or_else(|| DbError::Invalid("monthly transaction count overflow".into()))?;
            match kind.as_str() {
                "cash_received" => add_total(&mut report.cash_received, amount)?,
                "cash_given" => add_total(&mut report.expenses, amount)?,
                "money_lent" => add_total(&mut report.money_lent, amount)?,
                "money_borrowed" => add_total(&mut report.money_borrowed, amount)?,
                "repayment_received" => add_total(&mut report.repayments_received, amount)?,
                "repayment_made" => add_total(&mut report.repayments_made, amount)?,
                _ => {}
            }
        }
        report.contributions = self.connection.query_row(
            "SELECT COALESCE(SUM(amount_cents), 0) FROM contributions
             WHERE substr(date, 1, 7) = ?1",
            [&prefix],
            |row| row.get::<_, i64>(0),
        )?;
        let inflow = checked_sum([
            report.cash_received,
            report.money_borrowed,
            report.repayments_received,
        ])?;
        let outflow = checked_sum([report.expenses, report.money_lent, report.repayments_made])?;
        report.net_cash_flow = inflow
            .checked_sub(outflow)
            .ok_or_else(|| DbError::Invalid("monthly cash flow total overflow".into()))?;
        if !(1..=12).contains(&month) {
            return Err(DbError::Invalid("invalid report month".into()));
        }
        let month_end = format!("{year:04}-{month:02}-31");
        report.receivables = self.outstanding_as_of("lent", &month_end)?;
        report.liabilities = self.outstanding_as_of("borrowed", &month_end)?;
        let opening = self.period_balance(year, month)?.opening_cents;
        report.opening_balance = opening;
        report.closing_balance = opening
            .checked_add(report.net_cash_flow)
            .ok_or_else(|| DbError::Invalid("closing cash balance overflow".into()))?;
        Ok(report)
    }

    pub fn list_contributions(
        &self,
        month: Option<&str>,
    ) -> Result<Vec<ContributionRecord>, DbError> {
        let mut statement = self.connection.prepare(
            "SELECT c.id, c.nature, c.amount_cents, c.outstanding_cents, c.date,
                    COALESCE(p1.name, ''), COALESCE(p2.name, ''), c.description
             FROM contributions c
             LEFT JOIN persons p1 ON p1.id = c.contributor_id
             LEFT JOIN persons p2 ON p2.id = c.recipient_id
             WHERE (?1 IS NULL OR substr(c.date, 1, 7) = ?1)
             ORDER BY c.date DESC, c.id DESC",
        )?;
        let rows = statement.query_map([month], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
            ))
        })?;
        rows.map(|row| {
            let (id, nature, amount, outstanding, date, contributor, recipient, description) = row?;
            let nature = ContributionNature::ALL
                .into_iter()
                .find(|candidate| candidate.as_db() == nature)
                .ok_or_else(|| DbError::Invalid("unknown contribution nature".into()))?;
            Ok(ContributionRecord {
                id,
                nature,
                amount: crate::models::Money(amount),
                outstanding: crate::models::Money(outstanding),
                date: NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                    .map_err(|error| DbError::Invalid(error.to_string()))?,
                contributor,
                recipient,
                description,
            })
        })
        .collect()
    }

    pub fn contribution_shares(
        &self,
        month: Option<&str>,
    ) -> Result<Vec<ContributionShare>, DbError> {
        let total: i64 = self.connection.query_row(
            "SELECT COALESCE(SUM(amount_cents), 0) FROM contributions
             WHERE nature IN ('personal', 'from_other')
               AND (?1 IS NULL OR substr(date, 1, 7) = ?1)",
            [month],
            |row| row.get(0),
        )?;
        if total == 0 {
            return Ok(Vec::new());
        }
        let mut statement = self.connection.prepare(
            "SELECT CASE WHEN c.nature = 'personal' THEN 'You' ELSE p.name END,
                    SUM(c.amount_cents)
             FROM contributions c
             LEFT JOIN persons p ON p.id = c.contributor_id
             WHERE c.nature IN ('personal', 'from_other')
               AND (?1 IS NULL OR substr(c.date, 1, 7) = ?1)
             GROUP BY CASE WHEN c.nature = 'personal' THEN 'You' ELSE p.name END
             ORDER BY SUM(c.amount_cents) DESC",
        )?;
        let rows = statement.query_map([month], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        rows.map(|row| {
            let (person, amount_cents) = row?;
            let basis_points = ((amount_cents as i128 * 10_000) / total as i128) as i64;
            Ok(ContributionShare {
                person,
                amount_cents,
                basis_points,
            })
        })
        .collect()
    }

    pub fn settle_contribution(&mut self, id: i64, amount_cents: i64) -> Result<(), DbError> {
        if amount_cents <= 0 {
            return Err(DbError::Invalid("settlement must be positive".into()));
        }
        let changed = self.connection.execute(
            "UPDATE contributions SET outstanding_cents = outstanding_cents - ?1
             WHERE id = ?2 AND outstanding_cents >= ?1",
            params![amount_cents, id],
        )?;
        if changed != 1 {
            return Err(DbError::Invalid(
                "contribution was not found or settlement exceeds its outstanding amount".into(),
            ));
        }
        Ok(())
    }

    pub fn latest_backup(&self) -> Result<Option<PathBuf>, DbError> {
        let parent = self
            .path
            .parent()
            .ok_or_else(|| DbError::Invalid("database path has no parent directory".into()))?;
        let mut backups = fs::read_dir(parent)?
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("finance-backup-")
                    && entry.path().extension().is_some_and(|ext| ext == "sqlite3")
            })
            .filter_map(|entry| {
                let modified = entry.metadata().ok()?.modified().ok()?;
                Some((modified, entry.path()))
            })
            .collect::<Vec<_>>();
        backups.sort_by_key(|(modified, _)| *modified);
        Ok(backups.pop().map(|(_, path)| path))
    }

    pub fn delete_transaction(&mut self, id: i64) -> Result<(), DbError> {
        let tx = self.connection.transaction()?;
        let (kind, loan_id, date_str): (String, Option<i64>, String) = tx
            .query_row(
                "SELECT kind, loan_id, date FROM transactions WHERE id = ?1",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?
            .ok_or_else(|| DbError::Invalid("transaction was not found".into()))?;
        let period_key = &date_str[..7.min(date_str.len())];
        if is_period_locked_tx(&tx, period_key)? {
            return Err(DbError::Invalid(format!(
                "period {period_key} is locked; unlock it in Tools before deleting entries"
            )));
        }
        if loan_id.is_some()
            || matches!(
                kind.as_str(),
                "money_lent" | "money_borrowed" | "repayment_received" | "repayment_made"
            )
        {
            return Err(DbError::Invalid(
                "loan and repayment history is preserved and cannot be deleted here".into(),
            ));
        }
        tx.execute("DELETE FROM transactions WHERE id = ?1", [id])?;
        tx.commit()?;
        Ok(())
    }

    pub fn update_cash_transaction(
        &mut self,
        id: i64,
        input: &NewTransaction,
    ) -> Result<(), DbError> {
        if !matches!(
            input.kind,
            TransactionKind::CashReceived | TransactionKind::CashGiven
        ) {
            return Err(DbError::Invalid(
                "only ordinary cash transactions can be edited".into(),
            ));
        }
        let description = sanitize_text("description", &input.description, 200, true)?;
        let notes = sanitize_text("notes", &input.notes, 500, false)?;
        let category_clean = sanitize_text("category", &input.category, 40, false)?;
        let person_clean = match input.person.as_deref() {
            Some(p) if !p.trim().is_empty() => Some(sanitize_text("person name", p, 80, true)?),
            _ => None,
        };
        if input.amount.0 <= 0 || input.amount.0 > MAX_AMOUNT_CENTS {
            return Err(DbError::Invalid(
                "a description and positive amount within bounds are required".into(),
            ));
        }
        let tx = self.connection.transaction()?;
        let (old_kind, old_date): (String, String) = tx
            .query_row(
                "SELECT kind, date FROM transactions WHERE id = ?1 AND loan_id IS NULL",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| DbError::Invalid("transaction is missing or linked to a loan".into()))?;
        let old_period = &old_date[..7.min(old_date.len())];
        let new_period = input.date.format("%Y-%m").to_string();
        if is_period_locked_tx(&tx, old_period)? || is_period_locked_tx(&tx, &new_period)? {
            return Err(DbError::Invalid(
                "cannot modify an entry in a locked accounting period".into(),
            ));
        }
        if !matches!(old_kind.as_str(), "cash_received" | "cash_given") {
            return Err(DbError::Invalid(
                "only ordinary cash transactions can be edited".into(),
            ));
        }
        let person_id = person_clean
            .as_deref()
            .map(|name| find_or_create_person(&tx, name))
            .transpose()?;
        let category_id = if category_clean.is_empty() {
            None
        } else {
            tx.execute(
                "INSERT INTO categories(name) VALUES (?1) ON CONFLICT(name) DO NOTHING",
                [category_clean.as_str()],
            )?;
            Some(tx.query_row(
                "SELECT id FROM categories WHERE name = ?1",
                [category_clean.as_str()],
                |row| row.get::<_, i64>(0),
            )?)
        };
        tx.execute(
            "UPDATE transactions SET kind = ?1, amount_cents = ?2, date = ?3,
                    description = ?4, category_id = ?5, person_id = ?6, notes = ?7
             WHERE id = ?8",
            params![
                input.kind.as_db(),
                input.amount.0,
                input.date.format("%Y-%m-%d").to_string(),
                description.as_str(),
                category_id,
                person_id,
                notes.as_str(),
                id
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn list_loans(&self) -> Result<Vec<LoanRecord>, DbError> {
        let today = Local::now().date_naive();
        let mut statement = self.connection.prepare(
            "SELECT l.id, l.direction, p.name, l.principal_cents, l.repaid_cents,
                    l.lent_on, l.due_on, l.description
             FROM loans l JOIN persons p ON p.id = l.person_id
             ORDER BY CASE WHEN l.due_on IS NULL THEN 1 ELSE 0 END, l.due_on, l.id DESC",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, String>(7)?,
            ))
        })?;
        rows.map(|row| {
            let (id, direction, person, principal, repaid, lent_on, due_on, description) = row?;
            let lent_on = NaiveDate::parse_from_str(&lent_on, "%Y-%m-%d")
                .map_err(|e| DbError::Invalid(e.to_string()))?;
            let due_on = due_on
                .map(|value| NaiveDate::parse_from_str(&value, "%Y-%m-%d"))
                .transpose()
                .map_err(|e| DbError::Invalid(e.to_string()))?;
            let outstanding = principal - repaid;
            let status = if outstanding == 0 {
                "Fully Repaid"
            } else if due_on.is_some_and(|date| date < today) {
                "Overdue"
            } else if repaid > 0 {
                "Partially Repaid"
            } else {
                "Outstanding"
            };
            Ok(LoanRecord {
                id,
                direction,
                person,
                principal: crate::models::Money(principal),
                repaid: crate::models::Money(repaid),
                outstanding: crate::models::Money(outstanding),
                lent_on,
                due_on,
                description,
                status: status.into(),
            })
        })
        .collect()
    }

    pub fn add_repayment(
        &mut self,
        loan_id: i64,
        amount_cents: i64,
        date: NaiveDate,
        description: &str,
        notes: &str,
    ) -> Result<i64, DbError> {
        if amount_cents <= 0 {
            return Err(DbError::Invalid("repayment must be positive".into()));
        }
        let period_key = date.format("%Y-%m").to_string();
        if self.is_period_locked(&period_key)? {
            return Err(DbError::Invalid(format!(
                "period {period_key} is locked; unlock it in Tools before recording repayments"
            )));
        }
        let tx = self.connection.transaction()?;
        let (direction, principal, repaid): (String, i64, i64) = tx
            .query_row(
                "SELECT direction, principal_cents, repaid_cents FROM loans WHERE id = ?1",
                [loan_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?
            .ok_or_else(|| DbError::Invalid("loan was not found".into()))?;
        if amount_cents > principal - repaid {
            return Err(DbError::Invalid(
                "repayment cannot exceed the outstanding amount".into(),
            ));
        }
        let kind = if direction == "lent" {
            TransactionKind::RepaymentReceived
        } else {
            TransactionKind::RepaymentMade
        };
        let date_string = date.format("%Y-%m-%d").to_string();
        tx.execute(
            "INSERT INTO transactions
                (kind, amount_cents, date, description, person_id, loan_id, notes)
             SELECT ?1, ?2, ?3, ?4, person_id, id, ?5 FROM loans WHERE id = ?6",
            params![
                kind.as_db(),
                amount_cents,
                date_string,
                description.trim(),
                notes.trim(),
                loan_id
            ],
        )?;
        let transaction_id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO repayments (loan_id, transaction_id, amount_cents, date)
             VALUES (?1, ?2, ?3, ?4)",
            params![loan_id, transaction_id, amount_cents, date_string],
        )?;
        tx.execute(
            "UPDATE loans SET repaid_cents = repaid_cents + ?1 WHERE id = ?2",
            params![amount_cents, loan_id],
        )?;
        tx.commit()?;
        Ok(transaction_id)
    }

    pub fn list_repayments(&self, loan_id: Option<i64>) -> Result<Vec<RepaymentRecord>, DbError> {
        let mut statement = self.connection.prepare(
            "SELECT r.id, r.loan_id, l.direction, p.name, r.amount_cents, r.date,
                    COALESCE(t.description, l.description)
             FROM repayments r
             JOIN loans l ON l.id = r.loan_id
             JOIN persons p ON p.id = l.person_id
             LEFT JOIN transactions t ON t.id = r.transaction_id
             WHERE (?1 IS NULL OR r.loan_id = ?1)
             ORDER BY r.date DESC, r.id DESC",
        )?;
        let rows = statement.query_map([loan_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?;
        rows.map(|row| {
            let (_id, loan_id, direction, person, amount, date, description) = row?;
            Ok(RepaymentRecord {
                loan_id,
                direction,
                person,
                amount: crate::models::Money(amount),
                date: NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                    .map_err(|e| DbError::Invalid(e.to_string()))?,
                description,
            })
        })
        .collect()
    }

    pub fn setting(&self, key: &str) -> Result<String, DbError> {
        Ok(self.connection.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            [key],
            |row| row.get(0),
        )?)
    }

    pub fn list_categories(&self) -> Result<Vec<String>, DbError> {
        let mut statement = self
            .connection
            .prepare("SELECT name FROM categories ORDER BY name COLLATE NOCASE")?;
        let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn add_category(&mut self, name: &str) -> Result<(), DbError> {
        let name = sanitize_text("category name", name, 40, true)?;
        let inserted = self.connection.execute(
            "INSERT INTO categories(name) VALUES (?1) ON CONFLICT(name) DO NOTHING",
            [name.as_str()],
        )?;
        if inserted == 0 {
            return Err(DbError::Invalid("that category already exists".into()));
        }
        Ok(())
    }

    pub fn delete_category(&mut self, name: &str) -> Result<(), DbError> {
        let name = name.trim();
        let in_use: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM transactions t
             JOIN categories c ON c.id = t.category_id
             WHERE c.name = ?1",
            [name],
            |row| row.get(0),
        )?;
        if in_use > 0 {
            return Err(DbError::Invalid(format!(
                "category '{name}' is referenced by {in_use} transaction(s)"
            )));
        }
        let removed = self
            .connection
            .execute("DELETE FROM categories WHERE name = ?1", [name])?;
        if removed == 0 {
            return Err(DbError::Invalid("category was not found".into()));
        }
        Ok(())
    }

    pub fn set_setting(&mut self, key: &str, value: &str) -> Result<(), DbError> {
        let key = sanitize_text("setting key", key, 64, true)?;
        let value = sanitize_text("setting value", value, 256, false)?;
        self.connection.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key.as_str(), value.as_str()],
        )?;
        Ok(())
    }

    /// Atomically persists a batch of settings in a single SQLite transaction so a partial failure
    /// rolls back completely and never leaves inconsistent preferences or keybindings.
    pub fn set_settings_batch(&mut self, pairs: &[(&str, &str)]) -> Result<(), DbError> {
        let mut validated = Vec::with_capacity(pairs.len());
        for &(k, v) in pairs {
            validated.push((
                sanitize_text("setting key", k, 64, true)?,
                sanitize_text("setting value", v, 256, false)?,
            ));
        }
        let tx = self.connection.transaction()?;
        for (k, v) in validated {
            tx.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![k, v],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn integrity_check(&self) -> Result<(), DbError> {
        let result: String = self
            .connection
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        if result != "ok" {
            return Err(DbError::Invalid(format!(
                "SQLite integrity check failed: {result}"
            )));
        }
        let foreign_key_errors: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM pragma_foreign_key_check",
            [],
            |row| row.get(0),
        )?;
        if foreign_key_errors > 0 {
            return Err(DbError::Invalid(format!(
                "foreign-key integrity check found {foreign_key_errors} violation(s)"
            )));
        }
        Ok(())
    }

    pub fn backup_to(&self, destination: impl AsRef<Path>) -> Result<(), DbError> {
        let destination = destination.as_ref();
        validate_safe_path(destination)?;
        if destination.exists() {
            return Err(DbError::Invalid(
                "backup destination already exists; choose a different filename".into(),
            ));
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut backup = Connection::open(destination)?;
        restrict_file_permissions(destination);
        let result = Backup::new(&self.connection, &mut backup)
            .and_then(|backup| backup.run_to_completion(64, Duration::from_millis(10), None));
        if let Err(error) = result {
            drop(backup);
            let _ = fs::remove_file(destination);
            return Err(error.into());
        }
        Ok(())
    }

    pub fn restore_from(&mut self, source: impl AsRef<Path>) -> Result<(), DbError> {
        let source = source.as_ref();
        validate_safe_path(source)?;
        let meta = fs::metadata(source)
            .map_err(|_| DbError::Invalid("backup file does not exist or cannot be read".into()))?;
        if !meta.is_file() {
            return Err(DbError::Invalid(
                "backup source must be a regular SQLite file".into(),
            ));
        }
        let candidate = Connection::open_with_flags(
            source,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )?;
        let check: String = candidate.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        if check != "ok" {
            return Err(DbError::Invalid(format!(
                "backup integrity check failed: {check}"
            )));
        }
        let fk_errors: i64 =
            candidate.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
                row.get(0)
            })?;
        if fk_errors > 0 {
            return Err(DbError::Invalid(format!(
                "backup has {fk_errors} foreign-key violation(s)"
            )));
        }
        let version: i64 = candidate.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if !(1..=CURRENT_SCHEMA_VERSION).contains(&version) {
            return Err(DbError::Invalid(format!(
                "backup schema version {version} is not supported"
            )));
        }
        for required_table in [
            "transactions",
            "loans",
            "repayments",
            "contributions",
            "settings",
        ] {
            let exists: i64 = candidate.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [required_table],
                |row| row.get(0),
            )?;
            if exists != 1 {
                return Err(DbError::Invalid(format!(
                    "backup is missing required table '{required_table}'"
                )));
            }
        }
        let safety_copy = self.path.with_extension("before-restore.sqlite3");
        if safety_copy.exists() {
            return Err(DbError::Invalid(format!(
                "restore safety copy already exists at {}",
                safety_copy.display()
            )));
        }
        self.backup_to(&safety_copy)?;
        let result = Backup::new(&candidate, &mut self.connection)
            .and_then(|backup| backup.run_to_completion(64, Duration::from_millis(10), None));
        if let Err(error) = result {
            let safety = Connection::open(&safety_copy)?;
            Backup::new(&safety, &mut self.connection)?.run_to_completion(
                64,
                Duration::from_millis(10),
                None,
            )?;
            return Err(error.into());
        }
        Self::migrate(&self.connection)?;
        self.integrity_check()?;
        Ok(())
    }

    pub fn export_transactions_csv(&self, destination: impl AsRef<Path>) -> Result<usize, DbError> {
        let destination = destination.as_ref();
        validate_safe_path(destination)?;
        if destination.exists() {
            return Err(DbError::Invalid(
                "export file already exists; retry in a moment".into(),
            ));
        }
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut incoming = self.list_transactions(None, None, true)?;
        let mut outgoing = self.list_transactions(None, None, false)?;
        incoming.append(&mut outgoing);
        incoming.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
        let mut csv = String::from("id,date,kind,amount_cents,category,person,description\n");
        for row in &incoming {
            csv.push_str(&format!(
                "{},{},{},{},{},{},{}\n",
                row.id,
                row.date.format("%Y-%m-%d"),
                row.kind.as_db(),
                row.amount.0,
                csv_safe_cell(&row.category),
                csv_safe_cell(&row.person),
                csv_safe_cell(&row.description),
            ));
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination)?;
        restrict_file_permissions(destination);
        file.write_all(csv.as_bytes())?;
        Ok(incoming.len())
    }

    fn outstanding_total(&self, direction: &str) -> Result<i64, DbError> {
        Ok(self.connection.query_row(
            "SELECT COALESCE(SUM(principal_cents - repaid_cents), 0)
             FROM loans WHERE direction = ?1",
            [direction],
            |row| row.get(0),
        )?)
    }

    fn outstanding_as_of(&self, direction: &str, through: &str) -> Result<i64, DbError> {
        Ok(self.connection.query_row(
            "SELECT COALESCE(SUM(l.principal_cents - COALESCE(
                (SELECT SUM(r.amount_cents) FROM repayments r
                 WHERE r.loan_id = l.id AND r.date <= ?2), 0
             )), 0)
             FROM loans l WHERE l.direction = ?1 AND l.lent_on <= ?2",
            params![direction, through],
            |row| row.get(0),
        )?)
    }

    fn discrepancy_count(&self) -> Result<i64, DbError> {
        Ok(self.connection.query_row(
            "SELECT COUNT(*) FROM loans l
             WHERE l.repaid_cents != COALESCE(
                (SELECT SUM(r.amount_cents) FROM repayments r WHERE r.loan_id = l.id), 0
             )",
            [],
            |row| row.get(0),
        )?)
    }

    pub fn is_period_locked(&self, period_key: &str) -> Result<bool, DbError> {
        let locked: Option<i64> = self
            .connection
            .query_row(
                "SELECT locked FROM period_balances WHERE period = ?1",
                [period_key],
                |row| row.get(0),
            )
            .optional()?;
        Ok(locked == Some(1))
    }

    pub fn period_balance(&self, year: i32, month: u32) -> Result<PeriodBalanceRecord, DbError> {
        if !(1..=12).contains(&month) {
            return Err(DbError::Invalid("invalid accounting month".into()));
        }
        let period = format!("{year:04}-{month:02}");
        let row: Option<(i64, String, Option<String>, String, String, i64)> = self
            .connection
            .query_row(
                "SELECT opening_cents, source, source_period, effective_date, reason, locked
                 FROM period_balances WHERE period = ?1",
                [&period],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                    ))
                },
            )
            .optional()?;
        if let Some((opening_cents, source, source_period, effective_date, reason, locked)) = row {
            Ok(PeriodBalanceRecord {
                period,
                opening_cents,
                source,
                source_period,
                effective_date,
                reason,
                locked: locked == 1,
                is_explicit: true,
            })
        } else {
            Ok(PeriodBalanceRecord {
                period,
                opening_cents: 0,
                source: "uninitialized".into(),
                source_period: None,
                effective_date: format!("{year:04}-{month:02}-01"),
                reason: String::new(),
                locked: false,
                is_explicit: false,
            })
        }
    }

    pub fn month_end_review(&self, year: i32, month: u32) -> Result<MonthEndReview, DbError> {
        if !(1..=12).contains(&month) {
            return Err(DbError::Invalid("invalid period month".into()));
        }
        let period_key = format!("{year:04}-{month:02}");
        let month_end = format!("{year:04}-{month:02}-31");
        let report = self.monthly_report(year, month)?;
        let opening = self.period_balance(year, month)?;
        let total_inflows_cents = checked_sum([
            report.cash_received,
            report.money_borrowed,
            report.repayments_received,
        ])?;
        let total_outflows_cents =
            checked_sum([report.expenses, report.money_lent, report.repayments_made])?;
        let closing_cents = opening
            .opening_cents
            .checked_add(report.net_cash_flow)
            .ok_or_else(|| DbError::Invalid("closing balance overflow".into()))?;
        let outstanding_debtor_count: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM loans l
             WHERE l.lent_on <= ?1
               AND (l.principal_cents - COALESCE(
                   (SELECT SUM(r.amount_cents) FROM repayments r
                    WHERE r.loan_id = l.id AND r.date <= ?1), 0
               )) > 0",
            [&month_end],
            |row| row.get(0),
        )?;
        let (prev_year, prev_month_num) = prev_month(year, month).map_err(DbError::Invalid)?;
        let previous_period_key = format!("{prev_year:04}-{prev_month_num:02}");
        let previous_month_closing_cents = self
            .monthly_report(prev_year, prev_month_num)?
            .closing_balance;
        let (target_year, target_month) = next_month(year, month).map_err(DbError::Invalid)?;
        let target_period_key = format!("{target_year:04}-{target_month:02}");
        let target_bal = self.period_balance(target_year, target_month)?;
        Ok(MonthEndReview {
            period_key,
            previous_period_key,
            previous_month_closing_cents,
            opening_cents: opening.opening_cents,
            opening_source: opening.source,
            locked: opening.locked,
            cash_received_cents: report.cash_received,
            expenses_cents: report.expenses,
            total_inflows_cents,
            total_outflows_cents,
            net_cash_flow_cents: report.net_cash_flow,
            closing_cents,
            receivables_cents: report.receivables,
            liabilities_cents: report.liabilities,
            outstanding_debtor_count,
            contributions_cents: report.contributions,
            discrepancies: self.discrepancy_count()?,
            target_period_key,
            target_existing_opening_cents: if target_bal.is_explicit {
                Some(target_bal.opening_cents)
            } else {
                None
            },
            target_locked: target_bal.locked,
        })
    }

    /// Idempotent, auditable Carry Forward Balance operation:
    /// Carries the selected month's Closing Cash Balance into the next month's Opening Cash Balance.
    /// Never creates duplicate transactions, never counts carried balance as income, and preserves all debts.
    pub fn carry_forward_balance(
        &mut self,
        year: i32,
        month: u32,
    ) -> Result<CarryForwardOutcome, DbError> {
        let review = self.month_end_review(year, month)?;
        if review.discrepancies > 0 {
            return Err(DbError::Invalid(format!(
                "cannot carry forward while {} loan/repayment discrepancy(ies) exist",
                review.discrepancies
            )));
        }
        if review.target_locked {
            return Err(DbError::Invalid(format!(
                "target period {} is locked; unlock it before carrying forward",
                review.target_period_key
            )));
        }
        let (target_year, target_month) = next_month(year, month).map_err(DbError::Invalid)?;
        let effective_date = format!("{target_year:04}-{target_month:02}-01");
        let reason = format!("Carried forward closing balance from {}", review.period_key);

        let tx = self.connection.transaction()?;
        let existing: Option<(i64, String, Option<String>, i64)> = tx
            .query_row(
                "SELECT opening_cents, source, source_period, locked
                 FROM period_balances WHERE period = ?1",
                [&review.target_period_key],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;

        let outcome = if let Some((prev_cents, prev_source, prev_src_period, locked)) = existing {
            if locked == 1 {
                return Err(DbError::Invalid(format!(
                    "target period {} is locked",
                    review.target_period_key
                )));
            }
            if prev_cents == review.closing_cents
                && prev_source == "carried_forward"
                && prev_src_period.as_deref() == Some(review.period_key.as_str())
            {
                CarryForwardOutcome::AlreadyCurrent {
                    source_period: review.period_key,
                    target_period: review.target_period_key,
                    amount_cents: review.closing_cents,
                }
            } else {
                tx.execute(
                    "UPDATE period_balances
                     SET opening_cents = ?1, source = 'carried_forward', source_period = ?2,
                         effective_date = ?3, reason = ?4, updated_at = datetime('now')
                     WHERE period = ?5",
                    params![
                        review.closing_cents,
                        &review.period_key,
                        &effective_date,
                        &reason,
                        &review.target_period_key
                    ],
                )?;
                tx.execute(
                    "INSERT INTO accounting_audit_log
                        (period, action, previous_cents, new_cents, reason)
                     VALUES (?1, 'carry_forward', ?2, ?3, ?4)",
                    params![
                        &review.target_period_key,
                        Some(prev_cents),
                        Some(review.closing_cents),
                        &reason
                    ],
                )?;
                CarryForwardOutcome::Updated {
                    source_period: review.period_key,
                    target_period: review.target_period_key,
                    previous_cents: prev_cents,
                    new_cents: review.closing_cents,
                }
            }
        } else {
            tx.execute(
                "INSERT INTO period_balances
                    (period, opening_cents, source, source_period, effective_date, reason, locked)
                 VALUES (?1, ?2, 'carried_forward', ?3, ?4, ?5, 0)",
                params![
                    &review.target_period_key,
                    review.closing_cents,
                    &review.period_key,
                    &effective_date,
                    &reason
                ],
            )?;
            tx.execute(
                "INSERT INTO accounting_audit_log
                    (period, action, previous_cents, new_cents, reason)
                 VALUES (?1, 'carry_forward', NULL, ?2, ?3)",
                params![
                    &review.target_period_key,
                    Some(review.closing_cents),
                    &reason
                ],
            )?;
            CarryForwardOutcome::Created {
                source_period: review.period_key,
                target_period: review.target_period_key,
                amount_cents: review.closing_cents,
            }
        };
        tx.commit()?;
        Ok(outcome)
    }

    pub fn set_opening_balance(
        &mut self,
        year: i32,
        month: u32,
        amount_cents: i64,
        effective_date: NaiveDate,
        reason: &str,
    ) -> Result<(), DbError> {
        if !(1..=12).contains(&month) {
            return Err(DbError::Invalid("invalid period month".into()));
        }
        if amount_cents.abs() > MAX_AMOUNT_CENTS {
            return Err(DbError::Invalid(
                "opening balance exceeds the maximum supported magnitude".into(),
            ));
        }
        let reason_clean = sanitize_text("reason", reason, 500, true)?;
        let reason = reason_clean.as_str();
        let period = format!("{year:04}-{month:02}");
        let eff = effective_date.format("%Y-%m-%d").to_string();
        let tx = self.connection.transaction()?;
        let existing: Option<(i64, i64)> = tx
            .query_row(
                "SELECT opening_cents, locked FROM period_balances WHERE period = ?1",
                [&period],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((prev_cents, locked)) = existing {
            if locked == 1 {
                return Err(DbError::Invalid(format!(
                    "period {period} is locked; unlock it before adjusting its opening balance"
                )));
            }
            tx.execute(
                "UPDATE period_balances
                 SET opening_cents = ?1, source = 'manual_adjustment', source_period = NULL,
                     effective_date = ?2, reason = ?3, updated_at = datetime('now')
                 WHERE period = ?4",
                params![amount_cents, &eff, reason, &period],
            )?;
            tx.execute(
                "INSERT INTO accounting_audit_log
                    (period, action, previous_cents, new_cents, reason)
                 VALUES (?1, 'opening_balance_adjusted', ?2, ?3, ?4)",
                params![&period, Some(prev_cents), Some(amount_cents), reason],
            )?;
        } else {
            tx.execute(
                "INSERT INTO period_balances
                    (period, opening_cents, source, source_period, effective_date, reason, locked)
                 VALUES (?1, ?2, 'initial', NULL, ?3, ?4, 0)",
                params![&period, amount_cents, &eff, reason],
            )?;
            tx.execute(
                "INSERT INTO accounting_audit_log
                    (period, action, previous_cents, new_cents, reason)
                 VALUES (?1, 'opening_balance_set', NULL, ?2, ?3)",
                params![&period, Some(amount_cents), reason],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn toggle_period_lock(
        &mut self,
        year: i32,
        month: u32,
        reason: &str,
    ) -> Result<bool, DbError> {
        if !(1..=12).contains(&month) {
            return Err(DbError::Invalid("invalid period month".into()));
        }
        let period = format!("{year:04}-{month:02}");
        let current = self.period_balance(year, month)?;
        let new_locked = !current.locked;
        let reason_text = if reason.trim().is_empty() {
            if new_locked {
                "Period locked via Tools"
            } else {
                "Period unlocked via Tools"
            }
        } else {
            reason.trim()
        };
        let tx = self.connection.transaction()?;
        if current.is_explicit {
            tx.execute(
                "UPDATE period_balances SET locked = ?1, updated_at = datetime('now')
                 WHERE period = ?2",
                params![i64::from(new_locked), &period],
            )?;
        } else {
            tx.execute(
                "INSERT INTO period_balances
                    (period, opening_cents, source, source_period, effective_date, reason, locked)
                 VALUES (?1, 0, 'initial', NULL, ?2, ?3, ?4)",
                params![
                    &period,
                    format!("{year:04}-{month:02}-01"),
                    reason_text,
                    i64::from(new_locked)
                ],
            )?;
        }
        tx.execute(
            "INSERT INTO accounting_audit_log (period, action, previous_cents, new_cents, reason)
             VALUES (?1, ?2, ?3, ?3, ?4)",
            params![
                &period,
                if new_locked {
                    "period_locked"
                } else {
                    "period_unlocked"
                },
                Some(current.opening_cents),
                reason_text
            ],
        )?;
        tx.commit()?;
        Ok(new_locked)
    }

    pub fn record_reconciliation(
        &mut self,
        year: i32,
        month: u32,
        expected_cents: i64,
        notes: &str,
    ) -> Result<ReconciliationRecord, DbError> {
        if expected_cents.abs() > MAX_AMOUNT_CENTS {
            return Err(DbError::Invalid(
                "expected balance exceeds the maximum supported magnitude".into(),
            ));
        }
        let review = self.month_end_review(year, month)?;
        let calculated_cents = review.closing_cents;
        let difference_cents = expected_cents
            .checked_sub(calculated_cents)
            .ok_or_else(|| DbError::Invalid("reconciliation difference overflow".into()))?;
        let status = if difference_cents == 0 {
            "matched"
        } else {
            "discrepancy"
        };
        let notes_trimmed = sanitize_text("reconciliation notes", notes, 500, false)?;
        let tx = self.connection.transaction()?;
        tx.execute(
            "INSERT INTO reconciliations
                (period, expected_cents, calculated_cents, difference_cents, status, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                &review.period_key,
                expected_cents,
                calculated_cents,
                difference_cents,
                status,
                &notes_trimmed
            ],
        )?;
        let id = tx.last_insert_rowid();
        let created_at: String = tx.query_row(
            "SELECT created_at FROM reconciliations WHERE id = ?1",
            [id],
            |r| r.get(0),
        )?;
        tx.execute(
            "INSERT INTO accounting_audit_log (period, action, previous_cents, new_cents, reason)
             VALUES (?1, 'reconciliation', ?2, ?3, ?4)",
            params![
                &review.period_key,
                Some(calculated_cents),
                Some(expected_cents),
                if notes_trimmed.is_empty() {
                    format!("Reconciliation ({status})")
                } else {
                    format!("Reconciliation ({status}): {notes_trimmed}")
                }
            ],
        )?;
        tx.commit()?;
        Ok(ReconciliationRecord {
            id,
            period: review.period_key,
            expected_cents,
            calculated_cents,
            difference_cents,
            status: status.into(),
            notes: notes_trimmed,
            created_at,
        })
    }

    pub fn list_period_balances(&self) -> Result<Vec<PeriodBalanceRecord>, DbError> {
        let mut stmt = self.connection.prepare(
            "SELECT period, opening_cents, source, source_period, effective_date, reason, locked
             FROM period_balances ORDER BY period DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(PeriodBalanceRecord {
                period: r.get(0)?,
                opening_cents: r.get(1)?,
                source: r.get(2)?,
                source_period: r.get(3)?,
                effective_date: r.get(4)?,
                reason: r.get(5)?,
                locked: r.get::<_, i64>(6)? == 1,
                is_explicit: true,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn list_reconciliations(
        &self,
        period: Option<&str>,
    ) -> Result<Vec<ReconciliationRecord>, DbError> {
        let mut stmt = self.connection.prepare(
            "SELECT id, period, expected_cents, calculated_cents, difference_cents, status, notes, created_at
             FROM reconciliations
             WHERE (?1 IS NULL OR period = ?1)
             ORDER BY id DESC LIMIT 50",
        )?;
        let rows = stmt.query_map([period], |r| {
            Ok(ReconciliationRecord {
                id: r.get(0)?,
                period: r.get(1)?,
                expected_cents: r.get(2)?,
                calculated_cents: r.get(3)?,
                difference_cents: r.get(4)?,
                status: r.get(5)?,
                notes: r.get(6)?,
                created_at: r.get(7)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn list_audit_log(&self, limit: usize) -> Result<Vec<AuditLogEntry>, DbError> {
        let mut stmt = self.connection.prepare(
            "SELECT id, period, action, previous_cents, new_cents, reason, created_at
             FROM accounting_audit_log ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([limit as i64], |r| {
            Ok(AuditLogEntry {
                id: r.get(0)?,
                period: r.get(1)?,
                action: r.get(2)?,
                previous_cents: r.get(3)?,
                new_cents: r.get(4)?,
                reason: r.get(5)?,
                created_at: r.get(6)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }
}

/// Validates a filesystem path against traversal (`..`), NUL bytes, and control characters.
fn validate_safe_path(path: &Path) -> Result<(), DbError> {
    let raw = path.as_os_str().to_string_lossy();
    if raw.trim().is_empty() {
        return Err(DbError::Invalid("file path cannot be empty".into()));
    }
    if raw.chars().any(|c| c == '\0' || c.is_control()) {
        return Err(DbError::Invalid(
            "file path contains invalid control characters".into(),
        ));
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(DbError::Invalid(
            "file path traversal ('..') is not allowed".into(),
        ));
    }
    Ok(())
}

/// Restricts sensitive local database/export files to owner-only permissions on Unix platforms.
#[cfg(unix)]
fn restrict_file_permissions(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(meta) = fs::metadata(path) {
        let mut perms = meta.permissions();
        perms.set_mode(0o600);
        let _ = fs::set_permissions(path, perms);
    }
}

#[cfg(not(unix))]
fn restrict_file_permissions(_path: &Path) {}

/// Validates and trims user-controlled text fields: rejects control characters (including ANSI
/// escape sequences and NUL bytes) and Unicode bidi overrides, and enforces maximum character bounds.
fn sanitize_text(
    label: &str,
    value: &str,
    max_chars: usize,
    required: bool,
) -> Result<String, DbError> {
    let trimmed = value.trim();
    if required && trimmed.is_empty() {
        return Err(DbError::Invalid(format!("{label} is required")));
    }
    if trimmed.chars().count() > max_chars {
        return Err(DbError::Invalid(format!(
            "{label} must be {max_chars} characters or fewer"
        )));
    }
    if trimmed.chars().any(is_disallowed_char) {
        return Err(DbError::Invalid(format!(
            "{label} contains disallowed control characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn is_disallowed_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}'
        )
}

/// RFC-4180 CSV escaping with OWASP formula-injection (CWE-1236) neutralization.
fn csv_safe_cell(s: &str) -> String {
    let neutralized = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{s}")
    } else {
        s.to_string()
    };
    if neutralized.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", neutralized.replace('"', "\"\""))
    } else {
        neutralized
    }
}

fn is_period_locked_tx(tx: &Transaction<'_>, period_key: &str) -> Result<bool, DbError> {
    let locked: Option<i64> = tx
        .query_row(
            "SELECT locked FROM period_balances WHERE period = ?1",
            [period_key],
            |r| r.get(0),
        )
        .optional()?;
    Ok(locked == Some(1))
}

fn add_total(total: &mut i64, amount: i64) -> Result<(), DbError> {
    *total = total
        .checked_add(amount)
        .ok_or_else(|| DbError::Invalid("financial total overflow".into()))?;
    Ok(())
}

fn checked_sum(values: [i64; 3]) -> Result<i64, DbError> {
    values.into_iter().try_fold(0_i64, |total, amount| {
        total
            .checked_add(amount)
            .ok_or_else(|| DbError::Invalid("financial total overflow".into()))
    })
}

fn find_or_create_person(tx: &Transaction<'_>, name: &str) -> Result<i64, DbError> {
    tx.execute(
        "INSERT INTO persons(name) VALUES (?1) ON CONFLICT(name) DO NOTHING",
        [name],
    )?;
    Ok(
        tx.query_row("SELECT id FROM persons WHERE name = ?1", [name], |row| {
            row.get(0)
        })?,
    )
}

fn record_repayment(
    tx: &Transaction<'_>,
    input: &NewTransaction,
    date: &str,
) -> Result<i64, DbError> {
    let loan_id = input
        .loan_id
        .ok_or_else(|| DbError::Invalid("select a loan for this repayment".into()))?;
    let (direction, principal, repaid): (String, i64, i64) = tx
        .query_row(
            "SELECT direction, principal_cents, repaid_cents FROM loans WHERE id = ?1",
            [loan_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?
        .ok_or_else(|| DbError::Invalid("loan was not found".into()))?;
    let expected_direction = if input.kind == TransactionKind::RepaymentReceived {
        "lent"
    } else {
        "borrowed"
    };
    if direction != expected_direction || input.amount.0 > principal - repaid {
        return Err(DbError::Invalid(
            "repayment does not match the selected loan or exceeds its balance".into(),
        ));
    }
    tx.execute(
        "INSERT INTO transactions
            (kind, amount_cents, date, description, person_id, loan_id, notes)
         SELECT ?1, ?2, ?3, ?4, person_id, id, ?5 FROM loans WHERE id = ?6",
        params![
            input.kind.as_db(),
            input.amount.0,
            date,
            input.description.trim(),
            input.notes.trim(),
            loan_id
        ],
    )?;
    let transaction_id = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO repayments (loan_id, transaction_id, amount_cents, date)
         VALUES (?1, last_insert_rowid(), ?2, ?3)",
        params![loan_id, input.amount.0, date],
    )?;
    tx.execute(
        "UPDATE loans SET repaid_cents = repaid_cents + ?1 WHERE id = ?2",
        params![input.amount.0, loan_id],
    )?;
    Ok(transaction_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Money, NewTransaction};

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 3, day).expect("valid fixture date")
    }

    fn entry(kind: TransactionKind, amount: i64, description: &str) -> NewTransaction {
        NewTransaction {
            kind,
            amount: Money(amount),
            date: date(10),
            description: description.into(),
            category: String::new(),
            person: None,
            notes: String::new(),
            loan_id: None,
            due_date: None,
        }
    }

    #[test]
    fn categories_are_trimmed_listed_and_duplicates_are_reported() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();

        database.add_category("  Groceries  ").unwrap();

        assert_eq!(database.list_categories().unwrap(), vec!["Groceries"]);
        assert!(database.add_category("Groceries").is_err());
        assert!(database.add_category("   ").is_err());
    }

    #[test]
    fn monthly_cash_flow_uses_exact_minor_units_and_persists() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("finance.sqlite3");
        {
            let mut database = Database::open(&path).unwrap();
            database
                .add_transaction(&entry(TransactionKind::CashReceived, 1025, "Pay"))
                .unwrap();
            database
                .add_transaction(&entry(TransactionKind::CashGiven, 310, "Lunch"))
                .unwrap();
            let summary = database.dashboard(date(10)).unwrap();
            assert_eq!(summary.incoming_cents, 1025);
            assert_eq!(summary.outgoing_cents, 310);
            assert_eq!(summary.net_cents, 715);
            assert_eq!(summary.transaction_count, 2);
            database.integrity_check().unwrap();
        }
        let database = Database::open(&path).unwrap();
        assert_eq!(database.dashboard(date(10)).unwrap().net_cents, 715);
    }

    #[test]
    fn loan_repayments_update_balances_and_remain_separate_from_income() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut loan = entry(TransactionKind::MoneyLent, 10_000, "Emergency loan");
        loan.person = Some("Alex".into());
        loan.due_date = Some(NaiveDate::from_ymd_opt(2027, 1, 20).unwrap());
        database.add_transaction(&loan).unwrap();

        database
            .add_repayment(1, 2_500, date(15), "Repayment", "")
            .unwrap();
        let loans = database.list_loans().unwrap();
        assert_eq!(loans[0].outstanding.0, 7_500);
        assert_eq!(loans[0].status, "Partially Repaid");
        assert!(
            database
                .add_repayment(1, 7_501, date(16), "Repayment", "")
                .is_err()
        );
        let report = database.monthly_report(2026, 3).unwrap();
        assert_eq!(report.money_lent, 10_000);
        assert_eq!(report.repayments_received, 2_500);
        assert_eq!(report.cash_received, 0);
        assert_eq!(report.receivables, 7_500);
        assert_eq!(database.dashboard(date(20)).unwrap().discrepancies, 0);
    }

    #[test]
    fn contributions_track_shares_and_settlement_without_becoming_cash_flow() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut external = NewContribution {
            nature: ContributionNature::FromOther,
            amount: Money(7_500),
            date: date(10),
            contributor: Some("Jordan".into()),
            recipient: None,
            description: "Shared trip".into(),
            notes: String::new(),
        };
        database.add_contribution(&external).unwrap();
        external.nature = ContributionNature::Personal;
        external.amount = Money(2_500);
        external.contributor = None;
        database.add_contribution(&external).unwrap();

        let shares = database.contribution_shares(Some("2026-03")).unwrap();
        assert_eq!(shares.len(), 2);
        assert_eq!(shares[0].basis_points, 7_500);
        assert_eq!(
            database.monthly_report(2026, 3).unwrap().contributions,
            10_000
        );
        assert_eq!(database.dashboard(date(20)).unwrap().transaction_count, 0);

        let mut held = external;
        held.nature = ContributionNature::HeldByOther;
        held.amount = Money(5_000);
        held.recipient = Some("Casey".into());
        held.description = "Temporarily held".into();
        let held_id = database.add_contribution(&held).unwrap();
        assert_eq!(
            database.list_contributions(Some("2026-03")).unwrap()[0]
                .outstanding
                .0,
            5_000
        );
        database.settle_contribution(held_id, 2_000).unwrap();
        assert_eq!(
            database.list_contributions(Some("2026-03")).unwrap()[0]
                .outstanding
                .0,
            3_000
        );
        assert!(database.settle_contribution(held_id, 4_000).is_err());
    }

    #[test]
    fn backup_restore_keeps_a_safety_copy_and_restores_verified_data() {
        let directory = tempfile::tempdir().unwrap();
        let database_path = directory.path().join("finance.sqlite3");
        let backup_path = directory.path().join("finance-backup-20260310.sqlite3");
        let mut database = Database::open(&database_path).unwrap();
        database
            .add_transaction(&entry(TransactionKind::CashReceived, 1200, "Original"))
            .unwrap();
        database.backup_to(&backup_path).unwrap();
        database
            .add_transaction(&entry(TransactionKind::CashReceived, 3400, "Later"))
            .unwrap();
        database.restore_from(&backup_path).unwrap();
        assert_eq!(database.dashboard(date(10)).unwrap().transaction_count, 1);
        assert!(
            directory
                .path()
                .join("finance.before-restore.sqlite3")
                .exists()
        );
        database.integrity_check().unwrap();
    }

    #[test]
    fn accounting_carry_forward_opening_balances_reconciliation_and_debts_full_suite() {
        let directory = tempfile::tempdir().unwrap();
        let db_path = directory.path().join("finance.sqlite3");
        let mut db = Database::open(&db_path).unwrap();

        let ymd = |y: i32, m: u32, d: u32| NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let tx = |kind, amount, d, desc: &str, person: Option<&str>| NewTransaction {
            kind,
            amount: Money(amount),
            date: d,
            description: desc.into(),
            category: String::new(),
            person: person.map(String::from),
            notes: String::new(),
            loan_id: None,
            due_date: None,
        };

        // 1. Positive closing balance + Borrowed + Lent + Repayment in Dec 2026
        // Income: +25,000.00, Expense: -5,000.00, Borrowed: +4,000.00, Lent: -3,000.00, Repayment In: +1,000.00
        // Total inflows = 30,000.00, Total outflows = 8,000.00 -> Net = +22,000.00 -> Closing = +22,000.00
        db.add_transaction(&tx(
            TransactionKind::CashReceived,
            2_500_000,
            ymd(2026, 12, 1),
            "Salary",
            None,
        ))
        .unwrap();
        db.add_transaction(&tx(
            TransactionKind::CashGiven,
            500_000,
            ymd(2026, 12, 2),
            "Rent",
            None,
        ))
        .unwrap();
        db.add_transaction(&tx(
            TransactionKind::MoneyBorrowed,
            400_000,
            ymd(2026, 12, 3),
            "Short loan in",
            Some("Kabir"),
        ))
        .unwrap();
        db.add_transaction(&tx(
            TransactionKind::MoneyLent,
            300_000,
            ymd(2026, 12, 4),
            "Loan out",
            Some("Rohan"),
        ))
        .unwrap();
        let rohan_loan_id = db
            .list_loans()
            .unwrap()
            .into_iter()
            .find(|l| l.person == "Rohan")
            .unwrap()
            .id;
        db.add_repayment(
            rohan_loan_id,
            100_000,
            ymd(2026, 12, 10),
            "Partial repay",
            "",
        )
        .unwrap();

        let dec = db.month_end_review(2026, 12).unwrap();
        assert_eq!(dec.opening_cents, 0);
        assert_eq!(dec.cash_received_cents, 2_500_000); // Borrowed & repayment are NOT income
        assert_eq!(dec.expenses_cents, 500_000); // Lent is NOT expense
        assert_eq!(dec.total_inflows_cents, 3_000_000);
        assert_eq!(dec.total_outflows_cents, 800_000);
        assert_eq!(dec.net_cash_flow_cents, 2_200_000);
        assert_eq!(dec.closing_cents, 2_200_000);
        assert_eq!(dec.receivables_cents, 200_000); // 3,000 - 1,000 repaid
        assert_eq!(dec.liabilities_cents, 400_000); // Kabir untouched
        assert_eq!(dec.outstanding_debtor_count, 2);

        // 2. Carry forward Dec 2026 -> Jan 2027 (Created)
        let cf1 = db.carry_forward_balance(2026, 12).unwrap();
        assert_eq!(
            cf1,
            CarryForwardOutcome::Created {
                source_period: "2026-12".into(),
                target_period: "2027-01".into(),
                amount_cents: 2_200_000,
            }
        );

        // 3. Repeated carry-forward is strictly idempotent (no duplicate transaction or opening row)
        let cf2 = db.carry_forward_balance(2026, 12).unwrap();
        assert_eq!(
            cf2,
            CarryForwardOutcome::AlreadyCurrent {
                source_period: "2026-12".into(),
                target_period: "2027-01".into(),
                amount_cents: 2_200_000,
            }
        );

        // 4. Jan 2027 starts with opening = 22,000.00; NOT counted as Jan income!
        // Add Jan income +5,000.00 and expense -3,000.00 -> Jan closing = 24,000.00
        db.add_transaction(&tx(
            TransactionKind::CashReceived,
            500_000,
            ymd(2027, 1, 5),
            "Jan Income",
            None,
        ))
        .unwrap();
        db.add_transaction(&tx(
            TransactionKind::CashGiven,
            300_000,
            ymd(2027, 1, 6),
            "Jan Expense",
            None,
        ))
        .unwrap();
        let jan = db.month_end_review(2027, 1).unwrap();
        assert_eq!(jan.opening_cents, 2_200_000);
        assert_eq!(jan.cash_received_cents, 500_000); // NOT 27,000.00!
        assert_eq!(jan.expenses_cents, 300_000);
        assert_eq!(jan.net_cash_flow_cents, 200_000);
        assert_eq!(jan.closing_cents, 2_400_000);
        // Outstanding receivables & liabilities preserved across month-end!
        assert_eq!(jan.receivables_cents, 200_000);
        assert_eq!(jan.liabilities_cents, 400_000);

        // 5. Source period legitimately changes -> carry-forward updates Jan 2027 opening cleanly
        db.add_transaction(&tx(
            TransactionKind::CashReceived,
            100_000,
            ymd(2026, 12, 28),
            "Late Dec bonus",
            None,
        ))
        .unwrap();
        let cf3 = db.carry_forward_balance(2026, 12).unwrap();
        assert_eq!(
            cf3,
            CarryForwardOutcome::Updated {
                source_period: "2026-12".into(),
                target_period: "2027-01".into(),
                previous_cents: 2_200_000,
                new_cents: 2_300_000,
            }
        );
        assert_eq!(
            db.month_end_review(2027, 1).unwrap().closing_cents,
            2_500_000
        );

        // 6. Multi-month chain + negative closing balance + zero closing balance
        db.carry_forward_balance(2027, 1).unwrap(); // Feb 2027 opening = 2,500,000
        db.add_transaction(&tx(
            TransactionKind::CashGiven,
            2_500_000,
            ymd(2027, 2, 10),
            "Big purchase -> zero",
            None,
        ))
        .unwrap();
        assert_eq!(db.month_end_review(2027, 2).unwrap().closing_cents, 0);
        db.carry_forward_balance(2027, 2).unwrap(); // Mar 2027 opening = 0
        db.add_transaction(&tx(
            TransactionKind::CashGiven,
            75_000,
            ymd(2027, 3, 2),
            "Overdraft expense",
            None,
        ))
        .unwrap();
        // Negative balance preserved (never clamped to zero!)
        assert_eq!(db.month_end_review(2027, 3).unwrap().closing_cents, -75_000);
        db.carry_forward_balance(2027, 3).unwrap();
        assert_eq!(db.period_balance(2027, 4).unwrap().opening_cents, -75_000);

        // 7. Manual Opening Balance requires reason & records audit log without rewriting transactions
        assert!(
            db.set_opening_balance(2027, 5, 100_000, ymd(2027, 5, 1), "   ")
                .is_err()
        );
        db.set_opening_balance(2027, 5, 100_000, ymd(2027, 5, 1), "Initial cash float")
            .unwrap();
        assert_eq!(db.period_balance(2027, 5).unwrap().opening_cents, 100_000);

        // 8. Balance Reconciliation: matched & discrepancy (never creates hidden adjustment tx)
        let tx_count_before = db
            .list_transactions(Some("2027-01"), None, true)
            .unwrap()
            .len()
            + db.list_transactions(Some("2027-01"), None, false)
                .unwrap()
                .len();
        let rec_match = db
            .record_reconciliation(2027, 1, 2_500_000, "Bank statement matched")
            .unwrap();
        assert_eq!(rec_match.status, "matched");
        assert_eq!(rec_match.difference_cents, 0);

        let rec_diff = db
            .record_reconciliation(2027, 1, 2_450_000, "Missing $500 cash receipt")
            .unwrap();
        assert_eq!(rec_diff.status, "discrepancy");
        assert_eq!(rec_diff.difference_cents, -50_000);
        let tx_count_after = db
            .list_transactions(Some("2027-01"), None, true)
            .unwrap()
            .len()
            + db.list_transactions(Some("2027-01"), None, false)
                .unwrap()
                .len();
        assert_eq!(tx_count_before, tx_count_after);

        // 9. Period lock prevents edits & carry-forward into locked period
        assert!(db.toggle_period_lock(2027, 1, "Month closed").unwrap());
        assert!(
            db.add_transaction(&tx(
                TransactionKind::CashReceived,
                1_000,
                ymd(2027, 1, 15),
                "Blocked",
                None
            ))
            .is_err()
        );
        assert!(db.carry_forward_balance(2026, 12).is_err());
        assert!(!db.toggle_period_lock(2027, 1, "Reopen").unwrap());

        // 10. Database restart & full persistence of period balances, reconciliations, audit log
        drop(db);
        let reopened = Database::open(&db_path).unwrap();
        assert_eq!(
            reopened.period_balance(2027, 4).unwrap().opening_cents,
            -75_000
        );
        assert_eq!(
            reopened.period_balance(2027, 5).unwrap().opening_cents,
            100_000
        );
        assert_eq!(
            reopened
                .list_reconciliations(Some("2027-01"))
                .unwrap()
                .len(),
            2
        );
        assert!(reopened.list_audit_log(20).unwrap().len() >= 6);
        reopened.integrity_check().unwrap();
    }

    #[test]
    fn security_hardening_paths_validation_sql_injection_csv_and_rollback() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("secure.sqlite3");

        // 1. Unsafe path traversal & NUL/control bytes rejected
        assert!(Database::open(dir.path().join("..").join("escape.sqlite3")).is_err());
        assert!(Database::open("").is_err());

        let mut db = Database::open(&db_path).unwrap();
        assert!(
            db.backup_to(dir.path().join("..").join("bad.sqlite3"))
                .is_err()
        );
        assert!(
            db.export_transactions_csv(dir.path().join("..").join("bad.csv"))
                .is_err()
        );
        assert!(db.restore_from(dir.path()).is_err()); // directory is not a regular file

        // 2. SQL injection payload is safely parameterized and stored verbatim
        let today = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        let sqli = "'; DROP TABLE transactions; --";
        db.add_transaction(&NewTransaction {
            kind: TransactionKind::CashReceived,
            amount: Money(25_000),
            date: today,
            description: sqli.into(),
            category: "=SUM(A1:A5)".into(),
            person: None,
            notes: "café ₹ 日本語".into(),
            loan_id: None,
            due_date: None,
        })
        .unwrap();
        let rows = db.list_transactions(Some("2026-12"), None, true).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].description, sqli);
        assert_eq!(rows[0].category, "=SUM(A1:A5)");

        // 3. CSV formula injection neutralization & overwrite protection
        let csv_path = dir.path().join("export.csv");
        assert_eq!(db.export_transactions_csv(&csv_path).unwrap(), 1);
        let csv_body = fs::read_to_string(&csv_path).unwrap();
        assert!(
            csv_body.contains("'=SUM(A1:A5)"),
            "Formula payload must be neutralized with leading quote: {csv_body}"
        );
        assert!(
            db.export_transactions_csv(&csv_path).is_err(),
            "CSV export must refuse to overwrite existing files"
        );

        // 4. Control character (ANSI escape / NUL / bidi override) & excessive length rejection
        assert!(
            db.add_transaction(&NewTransaction {
                kind: TransactionKind::CashReceived,
                amount: Money(1_000),
                date: today,
                description: "\x1b[31mFAKE\x1b[0m".into(),
                category: String::new(),
                person: None,
                notes: String::new(),
                loan_id: None,
                due_date: None,
            })
            .is_err()
        );
        assert!(
            db.add_transaction(&NewTransaction {
                kind: TransactionKind::CashReceived,
                amount: Money(1_000),
                date: today,
                description: "ok\u{202E}spoof".into(),
                category: String::new(),
                person: None,
                notes: String::new(),
                loan_id: None,
                due_date: None,
            })
            .is_err()
        );
        assert!(
            db.add_transaction(&NewTransaction {
                kind: TransactionKind::CashReceived,
                amount: Money(1_000),
                date: today,
                description: "a".repeat(201),
                category: String::new(),
                person: None,
                notes: String::new(),
                loan_id: None,
                due_date: None,
            })
            .is_err()
        );

        // 5. Financial overflow protection
        assert!(Money::parse("9999999999999.99").is_err());
        assert!(
            db.add_transaction(&NewTransaction {
                kind: TransactionKind::CashReceived,
                amount: Money(MAX_AMOUNT_CENTS + 1),
                date: today,
                description: "Overflow".into(),
                category: String::new(),
                person: None,
                notes: String::new(),
                loan_id: None,
                due_date: None,
            })
            .is_err()
        );

        // 6. Malformed & schema-incomplete backup restoration rejected safely
        let garbage = dir.path().join("garbage.sqlite3");
        fs::write(&garbage, b"not a sqlite file").unwrap();
        assert!(db.restore_from(&garbage).is_err());

        let empty_sqlite = dir.path().join("empty_schema.sqlite3");
        {
            let conn = Connection::open(&empty_sqlite).unwrap();
            conn.pragma_update(None, "user_version", 1).unwrap();
        }
        assert!(db.restore_from(&empty_sqlite).is_err());

        // 7. Backup overwrite protection & atomic settings batch rollback
        let bkp = dir.path().join("safe-backup.sqlite3");
        db.backup_to(&bkp).unwrap();
        assert!(db.backup_to(&bkp).is_err());

        db.set_setting("currency", "USD").unwrap();
        let bad_batch = db.set_settings_batch(&[("currency", "EUR"), ("bad\x00key", "x")]);
        assert!(bad_batch.is_err());
        assert_eq!(db.setting("currency").unwrap(), "USD");
        db.integrity_check().unwrap();
    }
}
