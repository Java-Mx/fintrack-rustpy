use chrono::NaiveDate;

/// Safe maximum single-entry magnitude in minor units (~1 trillion in cents),
/// leaving >100,000x headroom below `i64::MAX` to prevent summation overflows.
pub const MAX_AMOUNT_CENTS: i64 = 99_999_999_999_999;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money(pub i64);

impl Money {
    pub fn parse(input: &str) -> Result<Self, String> {
        let input = input.trim();
        if input.is_empty() || input.starts_with('-') {
            return Err("Enter a positive amount.".into());
        }
        let mut parts = input.split('.');
        let whole = parts.next().unwrap_or_default();
        let fraction = parts.next().unwrap_or("0");
        if parts.next().is_some()
            || whole.is_empty()
            || !whole.chars().all(|c| c.is_ascii_digit())
            || fraction.len() > 2
            || !fraction.chars().all(|c| c.is_ascii_digit())
        {
            return Err("Use a non-negative amount with at most two decimal places.".into());
        }
        let whole: i64 = whole
            .parse()
            .map_err(|_| "Amount is outside the supported range.".to_string())?;
        let cents: i64 = format!("{fraction:0<2}")
            .parse()
            .map_err(|_| "Invalid amount.".to_string())?;
        let cents = whole
            .checked_mul(100)
            .and_then(|value| value.checked_add(cents))
            .ok_or_else(|| "Amount is outside the supported range.".to_string())?;
        if cents == 0 {
            return Err("Amount must be greater than zero.".into());
        }
        if cents > MAX_AMOUNT_CENTS {
            return Err("Amount exceeds the maximum supported value.".into());
        }
        Ok(Self(cents))
    }

    #[allow(dead_code)]
    pub fn display(self, currency: &str) -> String {
        format!("{currency} {}.{:02}", self.0 / 100, self.0.abs() % 100)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionKind {
    CashReceived,
    CashGiven,
    MoneyLent,
    MoneyBorrowed,
    RepaymentReceived,
    RepaymentMade,
}

impl TransactionKind {
    pub const ALL: [Self; 6] = [
        Self::CashReceived,
        Self::CashGiven,
        Self::MoneyLent,
        Self::MoneyBorrowed,
        Self::RepaymentReceived,
        Self::RepaymentMade,
    ];

    pub fn as_db(self) -> &'static str {
        match self {
            Self::CashReceived => "cash_received",
            Self::CashGiven => "cash_given",
            Self::MoneyLent => "money_lent",
            Self::MoneyBorrowed => "money_borrowed",
            Self::RepaymentReceived => "repayment_received",
            Self::RepaymentMade => "repayment_made",
        }
    }

    pub fn cash_effect(self) -> i8 {
        match self {
            Self::CashReceived | Self::MoneyBorrowed | Self::RepaymentReceived => 1,
            Self::CashGiven | Self::MoneyLent | Self::RepaymentMade => -1,
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_db() == value)
    }
}

#[derive(Debug, Clone)]
pub struct NewTransaction {
    pub kind: TransactionKind,
    pub amount: Money,
    pub date: NaiveDate,
    pub description: String,
    pub category: String,
    pub person: Option<String>,
    pub notes: String,
    pub loan_id: Option<i64>,
    pub due_date: Option<NaiveDate>,
}

#[derive(Debug, Clone)]
pub struct TransactionRecord {
    pub id: i64,
    pub kind: TransactionKind,
    pub amount: Money,
    pub date: NaiveDate,
    pub description: String,
    pub category: String,
    pub person: String,
}

#[derive(Debug, Clone, Default)]
pub struct DashboardSummary {
    pub incoming_cents: i64,
    pub outgoing_cents: i64,
    pub net_cents: i64,
    pub transaction_count: i64,
    pub outstanding_receivables: i64,
    pub discrepancies: i64,
    pub incoming: Vec<TransactionRecord>,
    pub outgoing: Vec<TransactionRecord>,
}

#[derive(Debug, Clone, Default)]
pub struct MonthlyReport {
    pub transaction_count: i64,
    pub opening_balance: i64,
    pub closing_balance: i64,
    pub cash_received: i64,
    pub expenses: i64,
    pub money_lent: i64,
    pub money_borrowed: i64,
    pub repayments_received: i64,
    pub repayments_made: i64,
    pub contributions: i64,
    pub net_cash_flow: i64,
    pub receivables: i64,
    pub liabilities: i64,
}

#[derive(Debug, Clone, Default)]
pub struct PeriodBalanceRecord {
    pub period: String,
    pub opening_cents: i64,
    pub source: String,
    #[allow(dead_code)]
    pub source_period: Option<String>,
    pub effective_date: String,
    pub reason: String,
    pub locked: bool,
    pub is_explicit: bool,
}

#[derive(Debug, Clone, Default)]
pub struct MonthEndReview {
    pub period_key: String,
    pub previous_period_key: String,
    pub previous_month_closing_cents: i64,
    pub opening_cents: i64,
    pub opening_source: String,
    pub locked: bool,
    pub cash_received_cents: i64,
    pub expenses_cents: i64,
    pub total_inflows_cents: i64,
    pub total_outflows_cents: i64,
    pub net_cash_flow_cents: i64,
    pub closing_cents: i64,
    pub receivables_cents: i64,
    pub liabilities_cents: i64,
    pub outstanding_debtor_count: i64,
    pub contributions_cents: i64,
    pub discrepancies: i64,
    pub target_period_key: String,
    pub target_existing_opening_cents: Option<i64>,
    pub target_locked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CarryForwardOutcome {
    Created {
        source_period: String,
        target_period: String,
        amount_cents: i64,
    },
    Updated {
        source_period: String,
        target_period: String,
        previous_cents: i64,
        new_cents: i64,
    },
    AlreadyCurrent {
        source_period: String,
        target_period: String,
        amount_cents: i64,
    },
}

#[derive(Debug, Clone)]
pub struct ReconciliationRecord {
    #[allow(dead_code)]
    pub id: i64,
    pub period: String,
    pub expected_cents: i64,
    pub calculated_cents: i64,
    pub difference_cents: i64,
    pub status: String,
    pub notes: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct AuditLogEntry {
    #[allow(dead_code)]
    pub id: i64,
    pub period: String,
    pub action: String,
    pub previous_cents: Option<i64>,
    pub new_cents: Option<i64>,
    pub reason: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContributionNature {
    Personal,
    FromOther,
    Distributed,
    HeldByOther,
    OwedBack,
}

impl ContributionNature {
    pub const ALL: [Self; 5] = [
        Self::Personal,
        Self::FromOther,
        Self::Distributed,
        Self::HeldByOther,
        Self::OwedBack,
    ];

    pub fn as_db(self) -> &'static str {
        match self {
            Self::Personal => "personal",
            Self::FromOther => "from_other",
            Self::Distributed => "distributed",
            Self::HeldByOther => "held_by_other",
            Self::OwedBack => "owed_back",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Personal => "Personal contribution",
            Self::FromOther => "Contribution from another person",
            Self::Distributed => "Distributed to someone",
            Self::HeldByOther => "Temporarily held by someone",
            Self::OwedBack => "Owed back to me",
        }
    }
}

#[derive(Debug, Clone)]
pub struct NewContribution {
    pub nature: ContributionNature,
    pub amount: Money,
    pub date: NaiveDate,
    pub contributor: Option<String>,
    pub recipient: Option<String>,
    pub description: String,
    pub notes: String,
}

#[derive(Debug, Clone)]
pub struct ContributionRecord {
    pub id: i64,
    pub nature: ContributionNature,
    pub amount: Money,
    pub outstanding: Money,
    pub date: NaiveDate,
    pub contributor: String,
    pub recipient: String,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct ContributionShare {
    pub person: String,
    pub amount_cents: i64,
    pub basis_points: i64,
}

#[derive(Debug, Clone)]
pub struct LoanRecord {
    pub id: i64,
    pub direction: String,
    pub person: String,
    pub principal: Money,
    pub repaid: Money,
    pub outstanding: Money,
    pub lent_on: NaiveDate,
    pub due_on: Option<NaiveDate>,
    pub description: String,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct RepaymentRecord {
    pub loan_id: i64,
    pub direction: String,
    pub person: String,
    pub amount: Money,
    pub date: NaiveDate,
    pub description: String,
}
