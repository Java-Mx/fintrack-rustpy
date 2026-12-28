use std::sync::mpsc::Receiver;

use chrono::{Datelike, Local, NaiveDate};
use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;

use crate::{
    db::{Database, DbError},
    finance::{
        MoneyColumnSpec, format_money, format_money_aligned, kind_from_index, money_column_spec,
        month_start, parse_date, parse_signed_cents,
    },
    keybindings::{BindableAction, KeyBinding, KeyBindings},
    models::{
        AuditLogEntry, CarryForwardOutcome, ContributionNature, ContributionRecord,
        ContributionShare, DashboardSummary, LoanRecord, Money, MonthEndReview, MonthlyReport,
        NewContribution, NewTransaction, PeriodBalanceRecord, ReconciliationRecord,
        RepaymentRecord, TransactionKind, TransactionRecord,
    },
    ui::theme::{Theme, ThemeColorSlot, ThemePreset},
    updater::{
        self, UpdateCheckOutcome, UpdateError, UpdateErrorKind, UpdateEvent, UpdatePhase,
        UpdaterState,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    Dashboard,
    Transactions,
    Contributions,
    Debtors,
    Reports,
    Settings,
}

pub const CURRENCIES: [(&str, &str); 8] = [
    ("INR", "Indian Rupee"),
    ("USD", "US Dollar"),
    ("EUR", "Euro"),
    ("GBP", "British Pound"),
    ("JPY", "Japanese Yen"),
    ("CAD", "Canadian Dollar"),
    ("AUD", "Australian Dollar"),
    ("AED", "UAE Dirham"),
];

pub const DATE_FORMATS: [(&str, &str); 3] = [
    ("%Y-%m-%d", "YYYY-MM-DD (ISO)"),
    ("%d/%m/%Y", "DD/MM/YYYY"),
    ("%m/%d/%Y", "MM/DD/YYYY"),
];

impl Screen {
    #[cfg(test)]
    pub const ALL: [Self; 7] = [
        Self::Dashboard,
        Self::Transactions,
        Self::Contributions,
        Self::Debtors,
        Self::Reports,
        Self::Settings,
        Self::Home,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    GeneralPreferences,
    Currency,
    DateTime,
    Appearance,
    KeyboardShortcuts,
    MouseSettings,
    NavigationPreferences,
    Categories,
    TransactionPreferences,
    ReminderSettings,
    DatabaseInfo,
    Backup,
    Restore,
    Export,
    Updates,
    About,
}

impl SettingsSection {
    pub const ALL: [Self; 16] = [
        Self::GeneralPreferences,
        Self::Currency,
        Self::DateTime,
        Self::Appearance,
        Self::KeyboardShortcuts,
        Self::MouseSettings,
        Self::NavigationPreferences,
        Self::Categories,
        Self::TransactionPreferences,
        Self::ReminderSettings,
        Self::DatabaseInfo,
        Self::Backup,
        Self::Restore,
        Self::Export,
        Self::Updates,
        Self::About,
    ];

    pub fn group(self) -> &'static str {
        match self {
            Self::GeneralPreferences | Self::Currency | Self::DateTime | Self::Appearance => {
                "GENERAL"
            }
            Self::KeyboardShortcuts | Self::MouseSettings | Self::NavigationPreferences => {
                "INTERFACE"
            }
            Self::Categories | Self::TransactionPreferences | Self::ReminderSettings => "FINANCIAL",
            Self::DatabaseInfo | Self::Backup | Self::Restore | Self::Export => "DATA",
            Self::Updates | Self::About => "APPLICATION",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::GeneralPreferences => "General",
            Self::Currency => "Currency",
            Self::DateTime => "Date & Time",
            Self::Appearance => "Appearance",
            Self::KeyboardShortcuts => "Keyboard Shortcuts",
            Self::MouseSettings => "Mouse Settings",
            Self::NavigationPreferences => "Navigation",
            Self::Categories => "Categories",
            Self::TransactionPreferences => "Transactions",
            Self::ReminderSettings => "Reminders",
            Self::DatabaseInfo => "Database Info",
            Self::Backup => "Backup",
            Self::Restore => "Restore",
            Self::Export => "Export",
            Self::Updates => "Updates",
            Self::About => "About & Version",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&s| s == self).unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DashboardPane {
    Incoming,
    Outgoing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormMode {
    Transaction,
    Contribution,
    ContributionSettlement,
    Category,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarTarget {
    TransactionDate,
    DueDate,
    Period,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Popup {
    TransactionType,
    Category,
    ContributionNature,
    TransactionFilter,
    Calendar(CalendarTarget),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionFilter {
    ThisMonth,
    AllHistory,
    Incoming,
    Outgoing,
    Lent,
    Borrowed,
    Repayments,
}

impl TransactionFilter {
    pub const ALL: [Self; 7] = [
        Self::ThisMonth,
        Self::AllHistory,
        Self::Incoming,
        Self::Outgoing,
        Self::Lent,
        Self::Borrowed,
        Self::Repayments,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ThisMonth => "This Month",
            Self::AllHistory => "All History",
            Self::Incoming => "Received",
            Self::Outgoing => "Paid",
            Self::Lent => "Lent",
            Self::Borrowed => "Borrowed",
            Self::Repayments => "Repayments",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContributionFilter {
    ThisPeriod,
    History,
    Personal,
    FromOthers,
    Distributed,
    HeldOrOwed,
    Summary,
}

impl ContributionFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::ThisPeriod => "This Period",
            Self::History => "History",
            Self::Personal => "Personal",
            Self::FromOthers => "Received",
            Self::Distributed => "Distributed",
            Self::HeldOrOwed => "Held / Owed",
            Self::Summary => "Summary",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebtFilter {
    All,
    Outstanding,
    Repaid,
    Overdue,
    Repayments,
}

impl DebtFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "History",
            Self::Outstanding => "Outstanding",
            Self::Repaid => "Repaid",
            Self::Overdue => "Overdue",
            Self::Repayments => "Repayments",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportView {
    Monthly,
    Annual,
    CashFlow,
    Contributions,
    Debt,
    Statistics,
}

impl ReportView {
    pub const ALL: [Self; 6] = [
        Self::Monthly,
        Self::Annual,
        Self::CashFlow,
        Self::Contributions,
        Self::Debt,
        Self::Statistics,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Monthly => "Monthly",
            Self::Annual => "Annual",
            Self::CashFlow => "Cash Flow",
            Self::Contributions => "Contributions",
            Self::Debt => "Debt",
            Self::Statistics => "Statistics",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolView {
    Menu,
    MonthEndReview,
    CarryForwardConfirm,
    OpeningBalances,
    SetOpeningBalance,
    BalanceReconciliation,
    FinancialSummary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutCapture {
    pub action: BindableAction,
    pub candidate: Option<KeyBinding>,
    pub conflict: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    Navigate(Screen),
    NavigateBack,
    Quit,
    HomeSelect(usize),
    AddTransaction(TransactionKind),
    AddContribution,
    AddCategory,
    DeleteCategory(String),
    SelectTransactionKind(usize),
    OpenTypePicker,
    OpenCategoryPicker,
    OpenNaturePicker,
    OpenFilterPicker,
    OpenCalendar(CalendarTarget),
    SelectCategory(Option<String>),
    SelectContributionNature(usize),
    ShiftCalendarMonth(i32),
    CalendarToday,
    SelectCalendarDate(NaiveDate),
    ConfirmCalendar,
    CancelPopup,
    FocusField(usize),
    SaveForm,
    CancelForm,
    ChangeMonth(i32),
    ChangeYear(i32),
    TransactionFilter(TransactionFilter),
    ToggleTransactionHistory,
    ToggleSortOrder,
    ContributionFilter(ContributionFilter),
    DebtFilter(DebtFilter),
    ReportView(ReportView),
    Search,
    EditSelected,
    DeleteSelected,
    ConfirmDelete,
    CancelDelete,
    SelectDashboardRow(DashboardPane, usize),
    SelectTransaction(usize),
    SelectLoan(usize),
    SelectContribution(usize),
    RepaySelected,
    SettleContribution,
    // Settings actions
    OpenSettingsModal,
    SelectSettingsSection(SettingsSection),
    CheckForUpdates,
    RequestInstallUpdate,
    ConfirmInstallUpdate,
    CancelInstallUpdate,
    SaveSettings,
    SaveAndCloseSettings,
    CancelSettings,
    ResetSettingsSection,
    ConfirmDiscardSettings,
    KeepEditingSettings,
    SelectThemePreset(ThemePreset),
    CycleThemeColor(ThemeColorSlot),
    SelectCurrency(String),
    ToggleCurrencySymbol,
    SetDateFormat(String),
    ToggleClock24h,
    ToggleDensity,
    ToggleHoverHints,
    CycleScrollStep,
    ToggleReminders,
    SelectShortcutRow(usize),
    StartRebind,
    ResetSelectedShortcut,
    ResetAllShortcuts,
    Backup,
    Restore,
    IntegrityCheck,
    ExportCsv,
    // Tools menu & accounting utilities
    OpenToolsModal,
    CloseToolsModal,
    SelectTool(ToolView),
    ExecuteCarryForward,
    TogglePeriodLock,
    SubmitOpeningBalance,
    SubmitReconciliation,
    ToolFocusField(usize),
}

#[derive(Debug, Clone)]
pub struct HitBox {
    pub area: Rect,
    pub action: UiAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsSnapshot {
    pub currency: String,
    pub currency_use_symbol: bool,
    pub date_format: String,
    pub clock_24h: bool,
    pub compact_density: bool,
    pub show_hover_hints: bool,
    pub scroll_step: usize,
    pub reminders_enabled: bool,
    pub sort_descending: bool,
    pub theme: Theme,
    pub keybindings: KeyBindings,
}

pub struct App {
    pub screen: Screen,
    pub nav_stack: Vec<Screen>,
    pub theme: Theme,
    pub now: chrono::DateTime<Local>,
    pub period: NaiveDate,
    pub dashboard: DashboardSummary,
    pub report: MonthlyReport,
    pub annual_report: MonthlyReport,
    pub month_end_review: MonthEndReview,
    pub period_balances: Vec<PeriodBalanceRecord>,
    pub reconciliations: Vec<ReconciliationRecord>,
    pub audit_log: Vec<AuditLogEntry>,
    pub transactions: Vec<TransactionRecord>,
    pub loans: Vec<LoanRecord>,
    pub repayments: Vec<RepaymentRecord>,
    pub contributions: Vec<ContributionRecord>,
    pub contribution_shares: Vec<ContributionShare>,
    pub categories: Vec<String>,
    pub currency: String,
    pub currency_use_symbol: bool,
    pub date_format: String,
    pub clock_24h: bool,
    pub compact_density: bool,
    pub show_hover_hints: bool,
    pub scroll_step: usize,
    pub reminders_enabled: bool,
    pub keybindings: KeyBindings,
    pub settings_section: SettingsSection,
    pub settings_modal: bool,
    pub settings_focus_content: bool,
    pub settings_dirty: bool,
    pub settings_discard_confirm: bool,
    pub discard_confirm_selection: usize,
    pub settings_snapshot: SettingsSnapshot,
    pub settings_status: String,
    pub shortcut_selection: usize,
    pub shortcut_capture: Option<ShortcutCapture>,
    pub tools_view: Option<ToolView>,
    pub tools_selection: usize,
    pub tool_fields: Vec<String>,
    pub tool_focus: usize,
    pub tool_cursor: usize,
    pub tool_footer_selection: usize,
    pub tool_status: String,
    pub hovered_tooltip: Option<(Rect, String)>,
    pub latest_backup_path: Option<String>,
    pub db_path: String,
    pub status: String,
    pub selection: usize,
    pub dashboard_pane: DashboardPane,
    pub incoming_selection: usize,
    pub outgoing_selection: usize,
    pub incoming_area: Rect,
    pub outgoing_area: Rect,
    pub settings_menu_area: Rect,
    pub transaction_filter: TransactionFilter,
    pub sort_descending: bool,
    pub contribution_filter: ContributionFilter,
    pub debt_filter: DebtFilter,
    pub report_view: ReportView,
    pub search: String,
    pub search_cursor: usize,
    pub form_mode: Option<FormMode>,
    pub form_fields: Vec<String>,
    pub form_field: usize,
    pub form_cursor: usize,
    pub form_kind: usize,
    pub contribution_nature: usize,
    pub confirmation_id: Option<i64>,
    pub reminder: Option<String>,
    pub hitboxes: Vec<HitBox>,
    pub keyboard_focus: Option<usize>,
    pub mouse_position: Option<(u16, u16)>,
    pub hovered_hitbox: Option<usize>,
    pub pressed_hitbox: Option<usize>,
    pub popup: Option<Popup>,
    pub popup_selection: usize,
    pub popup_area: Rect,
    pub dropdown_anchor: Option<Rect>,
    pub calendar_date: NaiveDate,
    pub form_focus: usize,
    searching: bool,
    editing_transaction_id: Option<i64>,
    editing_person: Option<String>,
    settlement_id: Option<i64>,
    description_untouched: bool,
    pub updater: UpdaterState,
    updater_rx: Option<Receiver<UpdateEvent>>,
    pub should_quit_for_update: bool,
}

impl App {
    pub fn new(database: &Database) -> Result<Self, DbError> {
        let now = Local::now();
        let period = month_start(now.date_naive());
        let currency = database
            .setting("currency")
            .ok()
            .filter(|code| CURRENCIES.iter().any(|(c, _)| *c == code))
            .unwrap_or_else(|| "USD".into());
        let date_format = database
            .setting("date_format")
            .ok()
            .filter(|fmt| DATE_FORMATS.iter().any(|(f, _)| *f == fmt))
            .unwrap_or_else(|| "%Y-%m-%d".into());
        let reminders_enabled = database
            .setting("reminders_enabled")
            .map(|v| v != "false")
            .unwrap_or(true);
        let currency_use_symbol = database
            .setting("currency_use_symbol")
            .map(|v| v == "true")
            .unwrap_or(false);
        let clock_24h = database
            .setting("clock_24h")
            .map(|v| v != "false")
            .unwrap_or(true);
        let compact_density = database
            .setting("compact_density")
            .map(|v| v == "true")
            .unwrap_or(false);
        let show_hover_hints = database
            .setting("show_hover_hints")
            .map(|v| v != "false")
            .unwrap_or(true);
        let scroll_step = database
            .setting("scroll_step")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .map(|v| v.clamp(1, 5))
            .unwrap_or(2);
        let sort_descending = database
            .setting("default_sort")
            .map(|v| v != "asc")
            .unwrap_or(true);
        let keybindings = KeyBindings::load(database);
        let theme = Theme::load(database);
        let latest_backup_path = database
            .latest_backup()
            .ok()
            .flatten()
            .map(|p| p.display().to_string());

        let settings_snapshot = SettingsSnapshot {
            currency: currency.clone(),
            currency_use_symbol,
            date_format: date_format.clone(),
            clock_24h,
            compact_density,
            show_hover_hints,
            scroll_step,
            reminders_enabled,
            sort_descending,
            theme: theme.clone(),
            keybindings: keybindings.clone(),
        };

        let mut app = Self {
            screen: Screen::Home,
            nav_stack: Vec::new(),
            theme,
            now,
            period,
            dashboard: DashboardSummary::default(),
            report: MonthlyReport::default(),
            annual_report: MonthlyReport::default(),
            month_end_review: MonthEndReview::default(),
            period_balances: Vec::new(),
            reconciliations: Vec::new(),
            audit_log: Vec::new(),
            transactions: Vec::new(),
            loans: Vec::new(),
            repayments: Vec::new(),
            contributions: Vec::new(),
            contribution_shares: Vec::new(),
            categories: Vec::new(),
            currency,
            currency_use_symbol,
            date_format,
            clock_24h,
            compact_density,
            show_hover_hints,
            scroll_step,
            reminders_enabled,
            keybindings,
            settings_section: SettingsSection::GeneralPreferences,
            settings_modal: false,
            settings_focus_content: false,
            settings_dirty: false,
            settings_discard_confirm: false,
            discard_confirm_selection: 0,
            settings_snapshot,
            settings_status: String::new(),
            shortcut_selection: 0,
            shortcut_capture: None,
            tools_view: None,
            tools_selection: 0,
            tool_fields: Vec::new(),
            tool_focus: 0,
            tool_cursor: 0,
            tool_footer_selection: 0,
            tool_status: String::new(),
            hovered_tooltip: None,
            latest_backup_path,
            db_path: database.path().display().to_string(),
            status: String::new(),
            selection: 0,
            dashboard_pane: DashboardPane::Incoming,
            incoming_selection: 0,
            outgoing_selection: 0,
            incoming_area: Rect::default(),
            outgoing_area: Rect::default(),
            settings_menu_area: Rect::default(),
            transaction_filter: TransactionFilter::ThisMonth,
            sort_descending,
            contribution_filter: ContributionFilter::ThisPeriod,
            debt_filter: DebtFilter::Outstanding,
            report_view: ReportView::Monthly,
            search: String::new(),
            search_cursor: 0,
            form_mode: None,
            form_fields: Vec::new(),
            form_field: 0,
            form_cursor: 0,
            form_kind: 0,
            contribution_nature: 0,
            confirmation_id: None,
            reminder: None,
            hitboxes: Vec::new(),
            keyboard_focus: None,
            mouse_position: None,
            hovered_hitbox: None,
            pressed_hitbox: None,
            popup: None,
            popup_selection: 0,
            popup_area: Rect::default(),
            dropdown_anchor: None,
            calendar_date: now.date_naive(),
            form_focus: 0,
            searching: false,
            editing_transaction_id: None,
            editing_person: None,
            settlement_id: None,
            description_untouched: false,
            updater: UpdaterState::default(),
            updater_rx: None,
            should_quit_for_update: false,
        };
        app.refresh(database)?;
        Ok(app)
    }

    pub fn format_amount(&self, cents: i64) -> String {
        format_money(cents, &self.currency, self.currency_use_symbol)
    }

    pub fn amount_spec(&self, values: &[i64], min_num_width: usize) -> MoneyColumnSpec {
        money_column_spec(
            values,
            &self.currency,
            self.currency_use_symbol,
            min_num_width,
        )
    }

    pub fn format_amount_aligned(&self, cents: i64, number_width: usize) -> String {
        format_money_aligned(
            cents,
            &self.currency,
            self.currency_use_symbol,
            number_width,
        )
    }

    /// Quietly starts a one-shot background check against GitHub Releases.
    /// Never shows popups or interrupts financial workflows; only lights up the subtle
    /// indicator next to Settings -> Updates if a newer stable release exists.
    pub fn start_background_update_check(&mut self) {
        if self.updater.is_busy() {
            return;
        }
        self.updater.phase = UpdatePhase::Checking;
        self.updater_rx = Some(updater::spawn_update_check());
    }

    pub fn poll_updater(&mut self) -> bool {
        let mut events = Vec::new();
        let mut disconnected = false;
        if let Some(rx) = &self.updater_rx {
            loop {
                match rx.try_recv() {
                    Ok(ev) => events.push(ev),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        if disconnected {
            self.updater_rx = None;
        }
        let changed = !events.is_empty();
        for ev in events {
            self.apply_update_event(ev);
        }
        changed
    }

    pub(crate) fn apply_update_event(&mut self, event: UpdateEvent) {
        match event {
            UpdateEvent::CheckCompleted(Ok(UpdateCheckOutcome::UpdateAvailable { release })) => {
                self.updater.latest_release = Some(*release);
                self.updater.phase = UpdatePhase::Available;
                // Subtle indicator only — never show popups, toasts, or forced dialogs.
                if !(self.is_in_settings() && self.settings_section == SettingsSection::Updates) {
                    self.updater.indicator_unread = true;
                }
            }
            UpdateEvent::CheckCompleted(Ok(UpdateCheckOutcome::UpToDate { latest })) => {
                self.updater.latest_release = Some(*latest);
                self.updater.phase = UpdatePhase::UpToDate;
                self.updater.indicator_unread = false;
            }
            UpdateEvent::CheckCompleted(Ok(UpdateCheckOutcome::NoStableRelease)) => {
                self.updater.latest_release = None;
                self.updater.phase = UpdatePhase::NoStableRelease;
                self.updater.indicator_unread = false;
            }
            UpdateEvent::CheckCompleted(Err(err)) => {
                self.updater.phase = UpdatePhase::Error(err);
            }
            UpdateEvent::DownloadProgress {
                downloaded,
                total,
                phase,
            } => {
                self.updater.phase = UpdatePhase::Downloading {
                    downloaded,
                    total,
                    phase,
                };
            }
            UpdateEvent::InstallCompleted {
                message,
                should_exit,
            } => {
                self.updater.indicator_unread = false;
                self.updater.phase = UpdatePhase::Installed { message };
                if should_exit {
                    self.should_quit_for_update = true;
                }
            }
            UpdateEvent::InstallFailed(err) => {
                self.updater.phase = UpdatePhase::Error(err);
            }
        }
    }

    fn set_settings_section(&mut self, section: SettingsSection) {
        self.settings_section = section;
        if section == SettingsSection::Updates {
            self.updater.indicator_unread = false;
        }
    }

    pub fn format_date(&self, date: NaiveDate) -> String {
        date.format(&self.date_format).to_string()
    }

    pub fn format_time(&self) -> String {
        if self.clock_24h {
            self.now.format("%H:%M").to_string()
        } else {
            self.now.format("%I:%M %p").to_string()
        }
    }

    pub fn refresh_clock(&mut self) {
        self.now = Local::now();
    }

    pub fn refresh(&mut self, database: &Database) -> Result<(), DbError> {
        self.dashboard = database.dashboard(self.period)?;
        self.report = database.monthly_report(self.period.year(), self.period.month())?;
        self.month_end_review =
            database.month_end_review(self.period.year(), self.period.month())?;
        self.period_balances = database.list_period_balances()?;
        let period_key = self.period.format("%Y-%m").to_string();
        self.reconciliations = database.list_reconciliations(Some(&period_key))?;
        self.audit_log = database.list_audit_log(20)?;
        if self.screen == Screen::Reports && self.report_view == ReportView::Annual {
            let mut annual = MonthlyReport::default();
            for month in 1..=12 {
                let report = database.monthly_report(self.period.year(), month)?;
                add_report_totals(&mut annual, &report)?;
            }
            let year_end = database.monthly_report(self.period.year(), 12)?;
            annual.receivables = year_end.receivables;
            annual.liabilities = year_end.liabilities;
            self.annual_report = annual;
        }
        let month = if self.transaction_filter == TransactionFilter::AllHistory {
            None
        } else {
            Some(self.period.format("%Y-%m").to_string())
        };
        self.transactions =
            database.list_transactions(month.as_deref(), Some(&self.search), true)?;
        let mut outgoing =
            database.list_transactions(month.as_deref(), Some(&self.search), false)?;
        self.transactions.append(&mut outgoing);
        self.sort_transactions();
        self.loans = database.list_loans()?;
        self.repayments = database.list_repayments(None)?;
        let contribution_period = if self.contribution_filter != ContributionFilter::ThisPeriod
            || (self.screen == Screen::Reports && self.report_view == ReportView::Contributions)
        {
            None
        } else {
            Some(self.period.format("%Y-%m").to_string())
        };
        self.contributions = database.list_contributions(contribution_period.as_deref())?;
        self.contribution_shares = database.contribution_shares(contribution_period.as_deref())?;
        self.categories = database.list_categories()?;
        self.latest_backup_path = database
            .latest_backup()
            .ok()
            .flatten()
            .map(|p| p.display().to_string());
        self.clamp_selections();
        let today = self.now.date_naive();
        self.reminder = if self.reminders_enabled {
            self.loans
                .iter()
                .filter(|loan| loan.direction == "lent" && loan.outstanding.0 > 0)
                .find(|loan| {
                    loan.due_on
                        .is_some_and(|due| due < today || (due - today).num_days() <= 7)
                })
                .map(|loan| {
                    let timing = if loan.status == "Overdue" {
                        "Overdue"
                    } else {
                        "Due soon"
                    };
                    format!(
                        "{timing}: {} owes {}",
                        loan.person,
                        self.format_amount(loan.outstanding.0)
                    )
                })
        } else {
            None
        };
        Ok(())
    }

    pub fn sort_transactions(&mut self) {
        if self.sort_descending {
            self.transactions
                .sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
        } else {
            self.transactions
                .sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.id.cmp(&b.id)));
        }
    }

    pub fn clamp_selections(&mut self) {
        self.incoming_selection = self
            .incoming_selection
            .min(self.dashboard.incoming.len().saturating_sub(1));
        self.outgoing_selection = self
            .outgoing_selection
            .min(self.dashboard.outgoing.len().saturating_sub(1));
        self.shortcut_selection = self
            .shortcut_selection
            .min(BindableAction::ALL.len().saturating_sub(1));
        let max_index = match self.screen {
            Screen::Home => 2, // ONLY 3 items: Dashboard, Settings, Quit
            Screen::Dashboard => 0,
            Screen::Transactions => self.visible_transactions().len().saturating_sub(1),
            Screen::Contributions => {
                if self.contribution_filter == ContributionFilter::Summary {
                    self.contribution_shares.len().saturating_sub(1)
                } else {
                    self.visible_contributions().len().saturating_sub(1)
                }
            }
            Screen::Debtors => {
                if self.debt_filter == DebtFilter::Repayments {
                    self.repayments.len().saturating_sub(1)
                } else {
                    self.visible_loans().len().saturating_sub(1)
                }
            }
            Screen::Reports => 32,
            Screen::Settings => SettingsSection::ALL.len().saturating_sub(1),
        };
        self.selection = self.selection.min(max_index);
    }

    pub fn is_editing_transaction(&self) -> bool {
        self.editing_transaction_id.is_some()
    }

    pub fn is_in_settings(&self) -> bool {
        self.settings_modal || self.screen == Screen::Settings
    }

    fn current_snapshot(&self) -> SettingsSnapshot {
        SettingsSnapshot {
            currency: self.currency.clone(),
            currency_use_symbol: self.currency_use_symbol,
            date_format: self.date_format.clone(),
            clock_24h: self.clock_24h,
            compact_density: self.compact_density,
            show_hover_hints: self.show_hover_hints,
            scroll_step: self.scroll_step,
            reminders_enabled: self.reminders_enabled,
            sort_descending: self.sort_descending,
            theme: self.theme.clone(),
            keybindings: self.keybindings.clone(),
        }
    }

    fn mark_settings_dirty(&mut self) {
        self.settings_dirty = self.current_snapshot() != self.settings_snapshot;
        if self.settings_dirty {
            self.settings_status = "Warning: UNSAVED CHANGES".into();
        } else {
            self.settings_status.clear();
        }
    }

    fn restore_settings_snapshot(&mut self) {
        let s = self.settings_snapshot.clone();
        self.currency = s.currency;
        self.currency_use_symbol = s.currency_use_symbol;
        self.date_format = s.date_format;
        self.clock_24h = s.clock_24h;
        self.compact_density = s.compact_density;
        self.show_hover_hints = s.show_hover_hints;
        self.scroll_step = s.scroll_step;
        self.reminders_enabled = s.reminders_enabled;
        self.sort_descending = s.sort_descending;
        self.theme = s.theme;
        self.keybindings = s.keybindings;
        self.shortcut_capture = None;
        self.settings_dirty = false;
        self.settings_discard_confirm = false;
    }

    fn commit_shortcut_capture(&mut self) {
        let Some(capture) = self.shortcut_capture.clone() else {
            return;
        };
        let Some(binding) = capture.candidate else {
            return;
        };
        match self.keybindings.stage_set(capture.action, binding) {
            Ok(()) => {
                self.shortcut_capture = None;
                self.mark_settings_dirty();
                self.status = format!(
                    "Success: '{}' staged as {} (press Save to persist).",
                    capture.action.label(),
                    binding.display()
                );
            }
            Err(conflict) => {
                if let Some(c) = self.shortcut_capture.as_mut() {
                    c.conflict = Some(conflict.clone());
                }
                self.settings_status = format!("Warning: {conflict}");
            }
        }
    }

    /// Entry point for full key events (Press, Release, Repeat) from the terminal backend.
    pub fn handle_key_event(
        &mut self,
        key: KeyEvent,
        database: &mut Database,
    ) -> Result<bool, DbError> {
        if self.shortcut_capture.is_some() {
            return self.handle_shortcut_capture_event(key, database);
        }
        match key.kind {
            KeyEventKind::Press => self.handle_key(key, database),
            KeyEventKind::Release => Ok(false),
            KeyEventKind::Repeat => {
                // Allow key repeat ONLY for safe directional navigation & text editing keys
                // (never repeat Enter, Esc, or single-shot global shortcuts like Quit/Delete/Save).
                let editing_text = self.form_mode.is_some()
                    || self.searching
                    || matches!(
                        self.tools_view,
                        Some(ToolView::SetOpeningBalance | ToolView::BalanceReconciliation)
                    );
                let repeatable = matches!(
                    key.code,
                    KeyCode::Up
                        | KeyCode::Down
                        | KeyCode::Left
                        | KeyCode::Right
                        | KeyCode::PageUp
                        | KeyCode::PageDown
                        | KeyCode::Backspace
                        | KeyCode::Delete
                ) || (editing_text && matches!(key.code, KeyCode::Char(_)));
                if repeatable {
                    self.handle_key(key, database)
                } else {
                    Ok(false)
                }
            }
        }
    }

    fn handle_shortcut_capture_event(
        &mut self,
        key: KeyEvent,
        database: &mut Database,
    ) -> Result<bool, DbError> {
        if key.kind == KeyEventKind::Repeat {
            return Ok(false);
        }
        if key.kind == KeyEventKind::Release {
            let ready = self
                .shortcut_capture
                .as_ref()
                .is_some_and(|c| c.candidate.is_some() && c.conflict.is_none());
            if ready {
                self.commit_shortcut_capture();
            }
            return Ok(false);
        }
        // KeyEventKind::Press
        if key.code == KeyCode::Esc {
            self.shortcut_capture = None;
            self.status = "Shortcut recording cancelled.".into();
            return Ok(false);
        }
        if matches!(key.code, KeyCode::Modifier(_)) {
            return Ok(false);
        }
        if key.code == KeyCode::Enter {
            let ready = self
                .shortcut_capture
                .as_ref()
                .is_some_and(|c| c.candidate.is_some() && c.conflict.is_none());
            if ready {
                self.commit_shortcut_capture();
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    return self.handle_action(UiAction::SaveSettings, database);
                }
            }
            return Ok(false);
        }
        let Some(action) = self.shortcut_capture.as_ref().map(|c| c.action) else {
            return Ok(false);
        };
        if let Some(binding) = KeyBinding::from_event(key) {
            let conflict = self
                .keybindings
                .find_conflict(action, binding)
                .map(|other| {
                    format!(
                        "SHORTCUT ALREADY IN USE: {} is bound to {}",
                        binding.display(),
                        other.label()
                    )
                });
            if let Some(c) = self.shortcut_capture.as_mut() {
                c.candidate = Some(binding);
                c.conflict = conflict.clone();
                c.error = None;
            }
            if let Some(msg) = conflict {
                self.settings_status = format!("Warning: {msg}");
            }
        } else if let Some(c) = self.shortcut_capture.as_mut() {
            c.candidate = None;
            c.conflict = None;
            c.error = Some("Unsupported key — use a letter, number, symbol, or F-key.".into());
        }
        Ok(false)
    }

    fn sync_tool_cursor_to_end(&mut self) {
        self.tool_cursor = self
            .tool_fields
            .get(self.tool_focus)
            .map(|s| s.chars().count())
            .unwrap_or(0);
    }

    fn sync_form_cursor_to_end(&mut self) {
        self.form_cursor = self
            .form_field_index_for_focus(self.form_focus)
            .and_then(|idx| self.form_fields.get(idx))
            .map(|s| s.chars().count())
            .unwrap_or(0);
    }

    /// Moves horizontally across interactive controls inside the right Settings panel.
    /// Returns `true` if the movement was consumed inside the right panel, or `false` if
    /// pressing Left should return focus to the left Categories sidebar.
    fn step_settings_content_horizontal(
        &mut self,
        delta: isize,
        database: &mut Database,
    ) -> Result<bool, DbError> {
        match self.settings_section {
            SettingsSection::Appearance => {
                let presets = ThemePreset::ALL;
                let cur = presets
                    .iter()
                    .position(|p| *p == self.theme.preset)
                    .unwrap_or(0);
                if delta < 0 && cur == 0 {
                    return Ok(false);
                }
                let next = if delta > 0 {
                    (cur + 1).min(presets.len() - 1)
                } else {
                    cur.saturating_sub(1)
                };
                if next != cur {
                    self.handle_action(UiAction::SelectThemePreset(presets[next]), database)?;
                }
                Ok(true)
            }
            SettingsSection::Currency => {
                let cur = CURRENCIES
                    .iter()
                    .position(|(c, _)| *c == self.currency)
                    .unwrap_or(0);
                if delta < 0 && cur == 0 {
                    return Ok(false);
                }
                let next = if delta > 0 {
                    (cur + 1).min(CURRENCIES.len() - 1)
                } else {
                    cur.saturating_sub(1)
                };
                if next != cur {
                    self.handle_action(
                        UiAction::SelectCurrency(CURRENCIES[next].0.into()),
                        database,
                    )?;
                }
                Ok(true)
            }
            SettingsSection::DateTime => {
                let cur = DATE_FORMATS
                    .iter()
                    .position(|(f, _)| *f == self.date_format)
                    .unwrap_or(0);
                if delta < 0 && cur == 0 {
                    return Ok(false);
                }
                let next = if delta > 0 {
                    (cur + 1).min(DATE_FORMATS.len() - 1)
                } else {
                    cur.saturating_sub(1)
                };
                if next != cur {
                    self.handle_action(
                        UiAction::SetDateFormat(DATE_FORMATS[next].0.into()),
                        database,
                    )?;
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn step_settings_content_vertical(
        &mut self,
        delta: isize,
        database: &mut Database,
    ) -> Result<(), DbError> {
        match self.settings_section {
            SettingsSection::KeyboardShortcuts => {
                if delta < 0 {
                    self.shortcut_selection = self.shortcut_selection.saturating_sub(1);
                } else {
                    self.shortcut_selection = (self.shortcut_selection + 1)
                        .min(BindableAction::ALL.len().saturating_sub(1));
                }
            }
            SettingsSection::Appearance => {
                let _ = self.step_settings_content_horizontal(delta, database)?;
            }
            SettingsSection::Currency => {
                let cur = CURRENCIES
                    .iter()
                    .position(|(c, _)| *c == self.currency)
                    .unwrap_or(0);
                let next = if delta < 0 {
                    cur.saturating_sub(4)
                } else {
                    (cur + 4).min(CURRENCIES.len() - 1)
                };
                if next != cur {
                    self.handle_action(
                        UiAction::SelectCurrency(CURRENCIES[next].0.into()),
                        database,
                    )?;
                }
            }
            SettingsSection::DateTime => {
                let _ = self.step_settings_content_horizontal(delta, database)?;
            }
            _ => {
                let idx = if delta < 0 {
                    self.settings_section.index().saturating_sub(1)
                } else {
                    (self.settings_section.index() + 1).min(SettingsSection::ALL.len() - 1)
                };
                self.set_settings_section(SettingsSection::ALL[idx]);
            }
        }
        self.clamp_selections();
        Ok(())
    }

    fn handle_tools_key(
        &mut self,
        key: KeyEvent,
        database: &mut Database,
    ) -> Result<bool, DbError> {
        let Some(view) = self.tools_view else {
            return Ok(false);
        };
        match view {
            ToolView::SetOpeningBalance | ToolView::BalanceReconciliation => {
                let field_count = self.tool_fields.len();
                let is_amount_field = self.tool_focus == 0;
                match key.code {
                    KeyCode::Esc => {
                        let parent = if view == ToolView::SetOpeningBalance {
                            ToolView::OpeningBalances
                        } else {
                            ToolView::Menu
                        };
                        return self.handle_action(UiAction::SelectTool(parent), database);
                    }
                    KeyCode::Tab | KeyCode::Down => {
                        if field_count > 0 {
                            self.tool_focus = (self.tool_focus + 1) % field_count;
                            self.sync_tool_cursor_to_end();
                        }
                    }
                    KeyCode::BackTab | KeyCode::Up => {
                        if field_count > 0 {
                            self.tool_focus =
                                self.tool_focus.checked_sub(1).unwrap_or(field_count - 1);
                            self.sync_tool_cursor_to_end();
                        }
                    }
                    KeyCode::Left => {
                        self.tool_cursor = self.tool_cursor.saturating_sub(1);
                    }
                    KeyCode::Right => {
                        let max = self
                            .tool_fields
                            .get(self.tool_focus)
                            .map(|s| s.chars().count())
                            .unwrap_or(0);
                        self.tool_cursor = (self.tool_cursor + 1).min(max);
                    }
                    KeyCode::Home => {
                        self.tool_cursor = 0;
                    }
                    KeyCode::End => {
                        self.sync_tool_cursor_to_end();
                    }
                    KeyCode::Enter if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        let action = if view == ToolView::SetOpeningBalance {
                            UiAction::SubmitOpeningBalance
                        } else {
                            UiAction::SubmitReconciliation
                        };
                        return self.handle_action(action, database);
                    }
                    KeyCode::Enter => {
                        if self.tool_focus + 1 < field_count {
                            self.tool_focus += 1;
                            self.sync_tool_cursor_to_end();
                        } else {
                            let action = if view == ToolView::SetOpeningBalance {
                                UiAction::SubmitOpeningBalance
                            } else {
                                UiAction::SubmitReconciliation
                            };
                            return self.handle_action(action, database);
                        }
                    }
                    KeyCode::Backspace => {
                        if let Some(buf) = self.tool_fields.get_mut(self.tool_focus) {
                            backspace_at(buf, &mut self.tool_cursor);
                        }
                    }
                    KeyCode::Delete => {
                        if let Some(buf) = self.tool_fields.get_mut(self.tool_focus) {
                            delete_at(buf, &mut self.tool_cursor);
                        }
                    }
                    KeyCode::Char(ch)
                        if !key
                            .modifiers
                            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                            && !ch.is_control() =>
                    {
                        if let Some(buf) = self.tool_fields.get_mut(self.tool_focus) {
                            if is_amount_field {
                                if ch.is_ascii_digit()
                                    || (ch == '.' && !buf.contains('.'))
                                    || (ch == '-' && self.tool_cursor == 0 && !buf.starts_with('-'))
                                {
                                    insert_char_at(buf, &mut self.tool_cursor, ch, 16);
                                }
                            } else {
                                insert_char_at(buf, &mut self.tool_cursor, ch, 120);
                            }
                        }
                    }
                    _ => {}
                }
                Ok(false)
            }
            ToolView::Menu => {
                const TOOL_ITEMS: usize = 9;
                match key.code {
                    KeyCode::Esc => self.handle_action(UiAction::CloseToolsModal, database),
                    KeyCode::Up => {
                        self.tools_selection = self
                            .tools_selection
                            .checked_sub(1)
                            .unwrap_or(TOOL_ITEMS - 1);
                        Ok(false)
                    }
                    KeyCode::Down => {
                        self.tools_selection = (self.tools_selection + 1) % TOOL_ITEMS;
                        Ok(false)
                    }
                    KeyCode::Enter => {
                        let action = match self.tools_selection {
                            0 => UiAction::SelectTool(ToolView::MonthEndReview),
                            1 => UiAction::SelectTool(ToolView::CarryForwardConfirm),
                            2 => UiAction::SelectTool(ToolView::OpeningBalances),
                            3 => UiAction::SelectTool(ToolView::BalanceReconciliation),
                            4 => UiAction::SelectTool(ToolView::FinancialSummary),
                            5 => UiAction::IntegrityCheck,
                            6 => UiAction::Backup,
                            7 => UiAction::Restore,
                            _ => UiAction::ExportCsv,
                        };
                        self.handle_action(action, database)
                    }
                    _ => Ok(false),
                }
            }
            ToolView::MonthEndReview => {
                const COUNT: usize = 3;
                match key.code {
                    KeyCode::Esc => {
                        self.handle_action(UiAction::SelectTool(ToolView::Menu), database)
                    }
                    KeyCode::Left | KeyCode::Up | KeyCode::BackTab => {
                        self.tool_footer_selection = self
                            .tool_footer_selection
                            .checked_sub(1)
                            .unwrap_or(COUNT - 1);
                        Ok(false)
                    }
                    KeyCode::Right | KeyCode::Down | KeyCode::Tab => {
                        self.tool_footer_selection = (self.tool_footer_selection + 1) % COUNT;
                        Ok(false)
                    }
                    KeyCode::Enter => {
                        let action = match self.tool_footer_selection % COUNT {
                            0 => UiAction::SelectTool(ToolView::CarryForwardConfirm),
                            1 => UiAction::TogglePeriodLock,
                            _ => UiAction::SelectTool(ToolView::Menu),
                        };
                        self.handle_action(action, database)
                    }
                    _ => Ok(false),
                }
            }
            ToolView::CarryForwardConfirm => {
                const COUNT: usize = 2;
                match key.code {
                    KeyCode::Esc => {
                        self.handle_action(UiAction::SelectTool(ToolView::Menu), database)
                    }
                    KeyCode::Left | KeyCode::Right | KeyCode::Tab | KeyCode::BackTab => {
                        self.tool_footer_selection = (self.tool_footer_selection + 1) % COUNT;
                        Ok(false)
                    }
                    KeyCode::Enter => {
                        if self.tool_footer_selection.is_multiple_of(COUNT) {
                            self.handle_action(UiAction::ExecuteCarryForward, database)
                        } else {
                            self.handle_action(UiAction::SelectTool(ToolView::Menu), database)
                        }
                    }
                    _ => Ok(false),
                }
            }
            ToolView::OpeningBalances => {
                const COUNT: usize = 2;
                match key.code {
                    KeyCode::Esc => {
                        self.handle_action(UiAction::SelectTool(ToolView::Menu), database)
                    }
                    KeyCode::Left | KeyCode::Right | KeyCode::Tab | KeyCode::BackTab => {
                        self.tool_footer_selection = (self.tool_footer_selection + 1) % COUNT;
                        Ok(false)
                    }
                    KeyCode::Enter => {
                        if self.tool_footer_selection.is_multiple_of(COUNT)
                            && !self.month_end_review.locked
                        {
                            self.handle_action(
                                UiAction::SelectTool(ToolView::SetOpeningBalance),
                                database,
                            )
                        } else {
                            self.handle_action(UiAction::SelectTool(ToolView::Menu), database)
                        }
                    }
                    _ => Ok(false),
                }
            }
            ToolView::FinancialSummary => match key.code {
                KeyCode::Esc | KeyCode::Enter => {
                    self.handle_action(UiAction::SelectTool(ToolView::Menu), database)
                }
                _ => Ok(false),
            },
        }
    }

    fn advance_form_focus(&mut self) {
        let next = (self.form_focus + 1).min(self.form_save_focus());
        self.form_focus = next;
        if let Some(index) = self.form_field_index_for_focus(self.form_focus) {
            self.form_field = index;
        }
        self.sync_form_cursor_to_end();
    }

    fn focus_form_label(&mut self, target_label: &str) {
        if let Some(idx) = self
            .form_field_labels()
            .iter()
            .position(|l| *l == target_label)
        {
            self.form_field = idx;
            self.form_focus = self.form_field_focus(idx);
        } else {
            self.form_focus = self.form_save_focus();
        }
        self.sync_form_cursor_to_end();
    }

    pub fn handle_key(&mut self, key: KeyEvent, database: &mut Database) -> Result<bool, DbError> {
        self.pressed_hitbox = None;

        // Interactive shortcut capture mode in Settings > Keyboard Shortcuts
        if self.shortcut_capture.is_some() {
            return self.handle_shortcut_capture_event(key, database);
        }

        // Strict modal & overlay priority stack — background screens NEVER receive keys while a modal is active.
        if self.settings_discard_confirm {
            match key.code {
                KeyCode::Left | KeyCode::Up | KeyCode::BackTab => {
                    self.discard_confirm_selection = (self.discard_confirm_selection + 2) % 3;
                }
                KeyCode::Right | KeyCode::Down | KeyCode::Tab => {
                    self.discard_confirm_selection = (self.discard_confirm_selection + 1) % 3;
                }
                KeyCode::Enter => {
                    let action = match self.discard_confirm_selection % 3 {
                        0 => UiAction::SaveAndCloseSettings,
                        1 => UiAction::ConfirmDiscardSettings,
                        _ => UiAction::KeepEditingSettings,
                    };
                    return self.handle_action(action, database);
                }
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    return self.handle_action(UiAction::SaveAndCloseSettings, database);
                }
                KeyCode::Char('d')
                | KeyCode::Char('D')
                | KeyCode::Char('y')
                | KeyCode::Char('Y') => {
                    return self.handle_action(UiAction::ConfirmDiscardSettings, database);
                }
                KeyCode::Char('n') | KeyCode::Char('c') | KeyCode::Char('C') | KeyCode::Esc => {
                    return self.handle_action(UiAction::KeepEditingSettings, database);
                }
                _ => {}
            }
            return Ok(false);
        }

        if self.confirmation_id.is_some() {
            match key.code {
                KeyCode::Left
                | KeyCode::Right
                | KeyCode::Up
                | KeyCode::Down
                | KeyCode::Tab
                | KeyCode::BackTab => {
                    self.selection = usize::from(self.selection.is_multiple_of(2));
                }
                KeyCode::Enter => {
                    if self.selection.is_multiple_of(2) {
                        return self.handle_action(UiAction::ConfirmDelete, database);
                    }
                    self.handle_action(UiAction::CancelDelete, database)?;
                }
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    return self.handle_action(UiAction::ConfirmDelete, database);
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.handle_action(UiAction::CancelDelete, database)?;
                }
                _ => {}
            }
            return Ok(false);
        }

        if self.popup.is_some() {
            return self.handle_popup_key(key, database);
        }

        // Tools modal & accounting sub-dialogs
        if self.tools_view.is_some() {
            return self.handle_tools_key(key, database);
        }

        if self.form_mode.is_some() {
            self.handle_form_key(key, database)?;
            return Ok(false);
        }

        if self.searching {
            match key.code {
                KeyCode::Enter => {
                    self.searching = false;
                    self.refresh(database)?;
                }
                KeyCode::Esc => {
                    self.searching = false;
                    self.search.clear();
                    self.search_cursor = 0;
                    self.refresh(database)?;
                }
                KeyCode::Left => {
                    self.search_cursor = self.search_cursor.saturating_sub(1);
                }
                KeyCode::Right => {
                    self.search_cursor = (self.search_cursor + 1).min(self.search.chars().count());
                }
                KeyCode::Home => self.search_cursor = 0,
                KeyCode::End => self.search_cursor = self.search.chars().count(),
                KeyCode::Backspace => backspace_at(&mut self.search, &mut self.search_cursor),
                KeyCode::Delete => delete_at(&mut self.search, &mut self.search_cursor),
                KeyCode::Char(value)
                    if !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                        && !value.is_control() =>
                {
                    insert_char_at(&mut self.search, &mut self.search_cursor, value, 120);
                }
                _ => {}
            }
            return Ok(false);
        }

        // Tab / Shift-Tab focus traversal
        if matches!(key.code, KeyCode::Tab | KeyCode::BackTab) {
            if !self.hitboxes.is_empty() {
                self.keyboard_focus = Some(match (self.keyboard_focus, key.code) {
                    (Some(index), KeyCode::Tab) => (index + 1) % self.hitboxes.len(),
                    (Some(index), KeyCode::BackTab) => {
                        index.checked_sub(1).unwrap_or(self.hitboxes.len() - 1)
                    }
                    (None, KeyCode::Tab) => 0,
                    (None, KeyCode::BackTab) => self.hitboxes.len() - 1,
                    _ => unreachable!(),
                });
            }
            return Ok(false);
        }
        if key.code == KeyCode::Enter
            && !key.modifiers.contains(KeyModifiers::CONTROL)
            && let Some(index) = self.keyboard_focus
            && let Some(hitbox) = self.hitboxes.get(index)
        {
            return self.handle_action(hitbox.action.clone(), database);
        }

        // Escape: appropriate back navigation (with unsaved-change guard for Settings)
        if key.code == KeyCode::Esc {
            self.keyboard_focus = None;
            if self.is_in_settings() {
                if self.settings_dirty {
                    self.settings_discard_confirm = true;
                    self.discard_confirm_selection = 0;
                    return Ok(false);
                }
                if self.settings_modal {
                    self.settings_modal = false;
                    self.settings_focus_content = false;
                    self.settings_status.clear();
                    return Ok(false);
                }
                return self.handle_action(UiAction::NavigateBack, database);
            }
            return match self.screen {
                Screen::Home => Ok(false),
                Screen::Dashboard => self.handle_action(UiAction::Navigate(Screen::Home), database),
                _ => self.handle_action(UiAction::NavigateBack, database),
            };
        }

        // Isolated Settings modal keyboard routing — NEVER falls through to background screens or global shortcuts!
        if self.is_in_settings() {
            match key.code {
                KeyCode::Enter if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    return self.handle_action(UiAction::SaveSettings, database);
                }
                KeyCode::Right => {
                    self.keyboard_focus = None;
                    if !self.settings_focus_content {
                        self.settings_focus_content = true;
                    } else {
                        self.step_settings_content_horizontal(1, database)?;
                    }
                }
                KeyCode::Left => {
                    self.keyboard_focus = None;
                    if self.settings_focus_content
                        && !self.step_settings_content_horizontal(-1, database)?
                    {
                        self.settings_focus_content = false;
                    }
                }
                KeyCode::Up => {
                    self.keyboard_focus = None;
                    if self.settings_focus_content {
                        self.step_settings_content_vertical(-1, database)?;
                    } else {
                        let idx = self.settings_section.index().saturating_sub(1);
                        self.set_settings_section(SettingsSection::ALL[idx]);
                        self.clamp_selections();
                    }
                }
                KeyCode::Down => {
                    self.keyboard_focus = None;
                    if self.settings_focus_content {
                        self.step_settings_content_vertical(1, database)?;
                    } else {
                        let idx =
                            (self.settings_section.index() + 1).min(SettingsSection::ALL.len() - 1);
                        self.set_settings_section(SettingsSection::ALL[idx]);
                        self.clamp_selections();
                    }
                }
                KeyCode::Enter if self.settings_section == SettingsSection::KeyboardShortcuts => {
                    return self.handle_action(UiAction::StartRebind, database);
                }
                KeyCode::Enter => {
                    self.settings_focus_content = true;
                }
                _ => {}
            }
            return Ok(false);
        }

        // Contextual arrow-key & Enter navigation on main workspace screens (clears stale mouse focus)
        match key.code {
            KeyCode::Left => {
                self.keyboard_focus = None;
                if key.modifiers.contains(KeyModifiers::SHIFT) && self.screen != Screen::Home {
                    return self.handle_action(UiAction::ChangeMonth(-1), database);
                }
                match self.screen {
                    Screen::Dashboard => self.dashboard_pane = DashboardPane::Incoming,
                    Screen::Transactions => {
                        let cur = TransactionFilter::ALL
                            .iter()
                            .position(|&f| f == self.transaction_filter)
                            .unwrap_or(0);
                        let prev = cur
                            .checked_sub(1)
                            .unwrap_or(TransactionFilter::ALL.len() - 1);
                        return self.handle_action(
                            UiAction::TransactionFilter(TransactionFilter::ALL[prev]),
                            database,
                        );
                    }
                    Screen::Contributions => {
                        const TABS: [ContributionFilter; 6] = [
                            ContributionFilter::ThisPeriod,
                            ContributionFilter::Personal,
                            ContributionFilter::FromOthers,
                            ContributionFilter::Distributed,
                            ContributionFilter::HeldOrOwed,
                            ContributionFilter::Summary,
                        ];
                        let cur = TABS
                            .iter()
                            .position(|&f| f == self.contribution_filter)
                            .unwrap_or(0);
                        let prev = cur.checked_sub(1).unwrap_or(TABS.len() - 1);
                        return self
                            .handle_action(UiAction::ContributionFilter(TABS[prev]), database);
                    }
                    Screen::Debtors => {
                        const TABS: [DebtFilter; 4] = [
                            DebtFilter::Outstanding,
                            DebtFilter::Overdue,
                            DebtFilter::Repaid,
                            DebtFilter::Repayments,
                        ];
                        let cur = TABS
                            .iter()
                            .position(|&f| f == self.debt_filter)
                            .unwrap_or(0);
                        let prev = cur.checked_sub(1).unwrap_or(TABS.len() - 1);
                        return self.handle_action(UiAction::DebtFilter(TABS[prev]), database);
                    }
                    Screen::Reports => {
                        let cur = ReportView::ALL
                            .iter()
                            .position(|&v| v == self.report_view)
                            .unwrap_or(0);
                        let prev = cur.checked_sub(1).unwrap_or(ReportView::ALL.len() - 1);
                        return self
                            .handle_action(UiAction::ReportView(ReportView::ALL[prev]), database);
                    }
                    Screen::Home | Screen::Settings => {}
                }
                return Ok(false);
            }
            KeyCode::Right => {
                self.keyboard_focus = None;
                if key.modifiers.contains(KeyModifiers::SHIFT) && self.screen != Screen::Home {
                    return self.handle_action(UiAction::ChangeMonth(1), database);
                }
                match self.screen {
                    Screen::Dashboard => self.dashboard_pane = DashboardPane::Outgoing,
                    Screen::Transactions => {
                        let cur = TransactionFilter::ALL
                            .iter()
                            .position(|&f| f == self.transaction_filter)
                            .unwrap_or(0);
                        let next = (cur + 1) % TransactionFilter::ALL.len();
                        return self.handle_action(
                            UiAction::TransactionFilter(TransactionFilter::ALL[next]),
                            database,
                        );
                    }
                    Screen::Contributions => {
                        const TABS: [ContributionFilter; 6] = [
                            ContributionFilter::ThisPeriod,
                            ContributionFilter::Personal,
                            ContributionFilter::FromOthers,
                            ContributionFilter::Distributed,
                            ContributionFilter::HeldOrOwed,
                            ContributionFilter::Summary,
                        ];
                        let cur = TABS
                            .iter()
                            .position(|&f| f == self.contribution_filter)
                            .unwrap_or(0);
                        let next = (cur + 1) % TABS.len();
                        return self
                            .handle_action(UiAction::ContributionFilter(TABS[next]), database);
                    }
                    Screen::Debtors => {
                        const TABS: [DebtFilter; 4] = [
                            DebtFilter::Outstanding,
                            DebtFilter::Overdue,
                            DebtFilter::Repaid,
                            DebtFilter::Repayments,
                        ];
                        let cur = TABS
                            .iter()
                            .position(|&f| f == self.debt_filter)
                            .unwrap_or(0);
                        let next = (cur + 1) % TABS.len();
                        return self.handle_action(UiAction::DebtFilter(TABS[next]), database);
                    }
                    Screen::Reports => {
                        let cur = ReportView::ALL
                            .iter()
                            .position(|&v| v == self.report_view)
                            .unwrap_or(0);
                        let next = (cur + 1) % ReportView::ALL.len();
                        return self
                            .handle_action(UiAction::ReportView(ReportView::ALL[next]), database);
                    }
                    Screen::Home | Screen::Settings => {}
                }
                return Ok(false);
            }
            KeyCode::Up => {
                self.keyboard_focus = None;
                match self.screen {
                    Screen::Home => {
                        self.selection = self.selection.checked_sub(1).unwrap_or(2);
                    }
                    Screen::Dashboard => match self.dashboard_pane {
                        DashboardPane::Incoming => {
                            self.incoming_selection = self.incoming_selection.saturating_sub(1);
                        }
                        DashboardPane::Outgoing => {
                            self.outgoing_selection = self.outgoing_selection.saturating_sub(1);
                        }
                    },
                    _ => {
                        self.selection = self.selection.saturating_sub(1);
                    }
                }
                self.clamp_selections();
                return Ok(false);
            }
            KeyCode::Down => {
                self.keyboard_focus = None;
                match self.screen {
                    Screen::Home => {
                        self.selection = (self.selection + 1) % 3;
                    }
                    Screen::Dashboard => match self.dashboard_pane {
                        DashboardPane::Incoming => {
                            self.incoming_selection = self.incoming_selection.saturating_add(1);
                        }
                        DashboardPane::Outgoing => {
                            self.outgoing_selection = self.outgoing_selection.saturating_add(1);
                        }
                    },
                    _ => {
                        self.selection = self.selection.saturating_add(1);
                    }
                }
                self.clamp_selections();
                return Ok(false);
            }
            KeyCode::Enter if self.screen == Screen::Home => {
                return self.handle_action(UiAction::HomeSelect(self.selection.min(2)), database);
            }
            // Numeric quick-jump keys on Home (1-3) and inside app (1-7)
            KeyCode::Char('1') if self.screen == Screen::Home => {
                return self.handle_action(UiAction::HomeSelect(0), database);
            }
            KeyCode::Char('2') if self.screen == Screen::Home => {
                return self.handle_action(UiAction::HomeSelect(1), database);
            }
            KeyCode::Char('3') if self.screen == Screen::Home => {
                return self.handle_action(UiAction::HomeSelect(2), database);
            }
            KeyCode::Char('1') => {
                return self.handle_action(UiAction::Navigate(Screen::Dashboard), database);
            }
            KeyCode::Char('2') => {
                return self.handle_action(UiAction::Navigate(Screen::Transactions), database);
            }
            KeyCode::Char('3') => {
                return self.handle_action(UiAction::Navigate(Screen::Contributions), database);
            }
            KeyCode::Char('4') => {
                return self.handle_action(UiAction::Navigate(Screen::Debtors), database);
            }
            KeyCode::Char('5') => {
                return self.handle_action(UiAction::Navigate(Screen::Reports), database);
            }
            KeyCode::Char('6') => {
                return self.handle_action(UiAction::Navigate(Screen::Settings), database);
            }
            KeyCode::Char('7') => {
                return self.handle_action(UiAction::Navigate(Screen::Home), database);
            }
            _ => {}
        }

        // Centralized configurable keybinding resolution
        if let Some(bound) = self.keybindings.resolve(key) {
            let ui_action = match bound {
                BindableAction::OpenDashboard => Some(UiAction::Navigate(Screen::Dashboard)),
                BindableAction::OpenTransactions if self.screen != Screen::Home => {
                    Some(UiAction::Navigate(Screen::Transactions))
                }
                BindableAction::OpenContributions if self.screen != Screen::Home => {
                    Some(UiAction::Navigate(Screen::Contributions))
                }
                BindableAction::OpenDebtors if self.screen != Screen::Home => {
                    Some(UiAction::Navigate(Screen::Debtors))
                }
                BindableAction::OpenReports if self.screen != Screen::Home => {
                    Some(UiAction::Navigate(Screen::Reports))
                }
                BindableAction::OpenTools if self.screen != Screen::Home => {
                    Some(UiAction::OpenToolsModal)
                }
                BindableAction::OpenSettings => Some(UiAction::Navigate(Screen::Settings)),
                BindableAction::OpenHome => Some(UiAction::Navigate(Screen::Home)),
                BindableAction::AddTransaction
                    if matches!(
                        self.screen,
                        Screen::Dashboard | Screen::Transactions | Screen::Debtors
                    ) =>
                {
                    Some(UiAction::AddTransaction(TransactionKind::CashReceived))
                }
                BindableAction::PrevMonth if self.screen != Screen::Home => {
                    Some(UiAction::ChangeMonth(-1))
                }
                BindableAction::NextMonth if self.screen != Screen::Home => {
                    Some(UiAction::ChangeMonth(1))
                }
                BindableAction::PrevYear if self.screen != Screen::Home => {
                    Some(UiAction::ChangeYear(-1))
                }
                BindableAction::NextYear if self.screen != Screen::Home => {
                    Some(UiAction::ChangeYear(1))
                }
                BindableAction::SearchTransactions if self.screen == Screen::Transactions => {
                    Some(UiAction::Search)
                }
                BindableAction::ToggleSort if self.screen == Screen::Transactions => {
                    Some(UiAction::ToggleSortOrder)
                }
                BindableAction::ToggleHistory if self.screen == Screen::Transactions => {
                    Some(UiAction::ToggleTransactionHistory)
                }
                BindableAction::EditSelected if self.screen == Screen::Transactions => {
                    Some(UiAction::EditSelected)
                }
                BindableAction::DeleteSelected if self.screen == Screen::Transactions => {
                    Some(UiAction::DeleteSelected)
                }
                BindableAction::AddContribution if self.screen == Screen::Contributions => {
                    Some(UiAction::AddContribution)
                }
                BindableAction::SettleContribution if self.screen == Screen::Contributions => {
                    Some(UiAction::SettleContribution)
                }
                BindableAction::AddDebtor if self.screen == Screen::Debtors => {
                    Some(UiAction::AddTransaction(TransactionKind::MoneyLent))
                }
                BindableAction::RecordBorrowing if self.screen == Screen::Debtors => {
                    Some(UiAction::AddTransaction(TransactionKind::MoneyBorrowed))
                }
                BindableAction::RecordRepayment if self.screen == Screen::Debtors => {
                    Some(UiAction::RepaySelected)
                }
                BindableAction::Quit => Some(UiAction::Quit),
                _ => None,
            };
            if let Some(action) = ui_action {
                return self.handle_action(action, database);
            }
        }

        Ok(false)
    }

    pub fn hitbox_at(&self, column: u16, row: u16) -> Option<usize> {
        self.hitboxes.iter().rposition(|hitbox| {
            column >= hitbox.area.x
                && column < hitbox.area.x.saturating_add(hitbox.area.width)
                && row >= hitbox.area.y
                && row < hitbox.area.y.saturating_add(hitbox.area.height)
        })
    }

    pub fn handle_mouse(
        &mut self,
        event: MouseEvent,
        database: &mut Database,
    ) -> Result<bool, DbError> {
        let step = self.scroll_step.max(1);
        match event.kind {
            MouseEventKind::Moved => {
                self.mouse_position = Some((event.column, event.row));
                self.hovered_hitbox = self.hitbox_at(event.column, event.row);
                Ok(false)
            }
            MouseEventKind::Up(MouseButton::Left) => {
                self.pressed_hitbox = None;
                Ok(false)
            }
            MouseEventKind::ScrollUp => {
                if self.popup.is_some() {
                    self.popup_selection = self.popup_selection.saturating_sub(1);
                } else if self.is_in_settings() {
                    if rect_contains(self.settings_menu_area, event.column, event.row) {
                        let idx = self.settings_section.index().saturating_sub(1);
                        self.set_settings_section(SettingsSection::ALL[idx]);
                    } else if self.settings_section == SettingsSection::KeyboardShortcuts {
                        self.shortcut_selection = self.shortcut_selection.saturating_sub(step);
                    }
                } else if self.screen == Screen::Dashboard {
                    if rect_contains(self.outgoing_area, event.column, event.row) {
                        self.dashboard_pane = DashboardPane::Outgoing;
                        self.outgoing_selection = self.outgoing_selection.saturating_sub(step);
                    } else {
                        self.dashboard_pane = DashboardPane::Incoming;
                        self.incoming_selection = self.incoming_selection.saturating_sub(step);
                    }
                    self.clamp_selections();
                } else {
                    self.selection = self.selection.saturating_sub(step);
                    self.clamp_selections();
                }
                Ok(false)
            }
            MouseEventKind::ScrollDown => {
                if self.popup.is_some() {
                    let max = match self.popup {
                        Some(Popup::TransactionType) => {
                            if self.is_editing_transaction() {
                                1
                            } else {
                                2
                            }
                        }
                        Some(Popup::Category) => self.categories.len(),
                        Some(Popup::ContributionNature) => ContributionNature::ALL.len() - 1,
                        Some(Popup::TransactionFilter) => TransactionFilter::ALL.len() - 1,
                        Some(Popup::Calendar(_)) | None => 0,
                    };
                    self.popup_selection = self.popup_selection.saturating_add(1).min(max);
                } else if self.is_in_settings() {
                    if rect_contains(self.settings_menu_area, event.column, event.row) {
                        let idx =
                            (self.settings_section.index() + 1).min(SettingsSection::ALL.len() - 1);
                        self.set_settings_section(SettingsSection::ALL[idx]);
                    } else if self.settings_section == SettingsSection::KeyboardShortcuts {
                        self.shortcut_selection = (self.shortcut_selection + step)
                            .min(BindableAction::ALL.len().saturating_sub(1));
                    }
                } else if self.screen == Screen::Dashboard {
                    if rect_contains(self.outgoing_area, event.column, event.row) {
                        self.dashboard_pane = DashboardPane::Outgoing;
                        self.outgoing_selection = self.outgoing_selection.saturating_add(step);
                    } else {
                        self.dashboard_pane = DashboardPane::Incoming;
                        self.incoming_selection = self.incoming_selection.saturating_add(step);
                    }
                    self.clamp_selections();
                } else {
                    self.selection = self.selection.saturating_add(step);
                    self.clamp_selections();
                }
                Ok(false)
            }
            MouseEventKind::Down(MouseButton::Left) => {
                self.mouse_position = Some((event.column, event.row));
                let hit_index = self.hitbox_at(event.column, event.row);
                self.hovered_hitbox = hit_index;
                self.pressed_hitbox = hit_index;
                if let Some(index) = hit_index {
                    let action = self.hitboxes[index].action.clone();
                    if self.popup.is_some()
                        && !rect_contains(self.popup_area, event.column, event.row)
                    {
                        self.popup = None;
                        self.pressed_hitbox = None;
                        return Ok(false);
                    }
                    self.keyboard_focus = Some(index);
                    self.handle_action(action, database)
                } else {
                    if self.popup.is_some()
                        && !rect_contains(self.popup_area, event.column, event.row)
                    {
                        self.popup = None;
                    }
                    Ok(false)
                }
            }
            _ => Ok(false),
        }
    }

    fn handle_popup_key(
        &mut self,
        key: KeyEvent,
        database: &mut Database,
    ) -> Result<bool, DbError> {
        let Some(popup) = self.popup else {
            return Ok(false);
        };
        match popup {
            Popup::TransactionType
            | Popup::Category
            | Popup::ContributionNature
            | Popup::TransactionFilter => {
                let count = match popup {
                    Popup::TransactionType => {
                        if self.is_editing_transaction() {
                            2
                        } else {
                            3
                        }
                    }
                    Popup::Category => self.categories.len() + 1,
                    Popup::ContributionNature => ContributionNature::ALL.len(),
                    Popup::TransactionFilter => TransactionFilter::ALL.len(),
                    Popup::Calendar(_) => unreachable!(),
                };
                match key.code {
                    KeyCode::Esc => self.popup = None,
                    KeyCode::Up => {
                        self.popup_selection =
                            self.popup_selection.checked_sub(1).unwrap_or(count - 1);
                    }
                    KeyCode::Down => self.popup_selection = (self.popup_selection + 1) % count,
                    KeyCode::Enter => {
                        let action = match popup {
                            Popup::TransactionType => {
                                UiAction::SelectTransactionKind(self.popup_selection)
                            }
                            Popup::Category => {
                                let category = self
                                    .popup_selection
                                    .checked_sub(1)
                                    .and_then(|index| self.categories.get(index).cloned());
                                UiAction::SelectCategory(category)
                            }
                            Popup::ContributionNature => {
                                UiAction::SelectContributionNature(self.popup_selection)
                            }
                            Popup::TransactionFilter => UiAction::TransactionFilter(
                                TransactionFilter::ALL
                                    [self.popup_selection % TransactionFilter::ALL.len()],
                            ),
                            Popup::Calendar(_) => unreachable!(),
                        };
                        self.handle_action(action, database)?;
                    }
                    _ => {}
                }
            }
            Popup::Calendar(_) => match key.code {
                KeyCode::Esc => self.popup = None,
                KeyCode::Left => self.shift_calendar_days(-1),
                KeyCode::Right => self.shift_calendar_days(1),
                KeyCode::Up => self.shift_calendar_days(-7),
                KeyCode::Down => self.shift_calendar_days(7),
                KeyCode::PageUp => {
                    self.handle_action(UiAction::ShiftCalendarMonth(-1), database)?;
                }
                KeyCode::PageDown => {
                    self.handle_action(UiAction::ShiftCalendarMonth(1), database)?;
                }
                KeyCode::Char('[') => {
                    self.handle_action(UiAction::ShiftCalendarMonth(-12), database)?;
                }
                KeyCode::Char(']') => {
                    self.handle_action(UiAction::ShiftCalendarMonth(12), database)?;
                }
                KeyCode::Home => {
                    self.handle_action(UiAction::CalendarToday, database)?;
                }
                KeyCode::Enter => {
                    self.handle_action(UiAction::ConfirmCalendar, database)?;
                }
                _ => {}
            },
        }
        Ok(false)
    }

    pub fn handle_action(
        &mut self,
        action: UiAction,
        database: &mut Database,
    ) -> Result<bool, DbError> {
        match action {
            UiAction::Navigate(Screen::Settings) => {
                return self.handle_action(UiAction::OpenSettingsModal, database);
            }
            UiAction::Navigate(screen) => {
                if self.is_in_settings() && self.settings_dirty {
                    self.settings_discard_confirm = true;
                    return Ok(false);
                }
                self.settings_modal = false;
                self.settings_discard_confirm = false;
                if screen == Screen::Home || screen == Screen::Dashboard {
                    self.nav_stack.clear();
                } else if self.screen != screen
                    && self.screen != Screen::Settings
                    && self.nav_stack.last() != Some(&self.screen)
                {
                    self.nav_stack.push(self.screen);
                }
                self.screen = screen;
                if screen != Screen::Dashboard {
                    self.selection = 0;
                }
                self.keyboard_focus = None;
                self.popup = None;
                self.shortcut_capture = None;
                self.tools_view = None;
                self.status.clear();
                self.refresh(database)?;
            }
            UiAction::NavigateBack => {
                if self.is_in_settings() {
                    if self.settings_dirty {
                        self.settings_discard_confirm = true;
                        return Ok(false);
                    }
                    self.settings_modal = false;
                    self.settings_status.clear();
                    if self.screen == Screen::Settings {
                        self.screen = self.nav_stack.pop().unwrap_or(Screen::Dashboard);
                        self.refresh(database)?;
                    }
                    return Ok(false);
                }
                if self.screen == Screen::Home {
                    return Ok(false);
                }
                let previous = self.nav_stack.pop().unwrap_or(Screen::Dashboard);
                self.screen = previous;
                self.keyboard_focus = None;
                self.popup = None;
                self.status.clear();
                self.refresh(database)?;
            }
            UiAction::Quit => return Ok(true),
            // Homepage has ONLY 3 destinations: 0 = Dashboard, 1 = Settings (modal), 2 = Quit
            UiAction::HomeSelect(index) => match index {
                0 => {
                    self.handle_action(UiAction::Navigate(Screen::Dashboard), database)?;
                }
                1 => {
                    self.handle_action(UiAction::OpenSettingsModal, database)?;
                }
                _ => return Ok(true),
            },
            UiAction::AddTransaction(kind) => {
                self.keyboard_focus = None;
                self.popup = None;
                self.open_transaction_form(kind);
            }
            UiAction::AddContribution => {
                self.keyboard_focus = None;
                self.popup = None;
                self.open_contribution_form();
            }
            UiAction::AddCategory => {
                self.keyboard_focus = None;
                self.popup = None;
                self.open_category_form();
            }
            UiAction::DeleteCategory(name) => match database.delete_category(&name) {
                Ok(()) => {
                    self.status = format!("Success: category '{name}' removed.");
                    self.refresh(database)?;
                }
                Err(error) => self.status = format!("Warning: {error}"),
            },
            UiAction::OpenTypePicker => {
                if self.form_mode == Some(FormMode::Transaction)
                    && self.transaction_type_selectable()
                {
                    self.keyboard_focus = None;
                    self.form_focus = 1;
                    self.popup = Some(Popup::TransactionType);
                    self.popup_selection = self.form_kind;
                }
            }
            UiAction::OpenCategoryPicker => {
                if self.form_mode == Some(FormMode::Transaction)
                    && let Some(cat_idx) = self
                        .form_field_labels()
                        .iter()
                        .position(|l| *l == "Category")
                {
                    let current = self.form_value("Category").unwrap_or("");
                    self.popup_selection = self
                        .categories
                        .iter()
                        .position(|category| category == current)
                        .map_or(0, |index| index + 1);
                    self.form_field = cat_idx;
                    self.form_focus = self.form_field_focus(cat_idx);
                    self.keyboard_focus = None;
                    self.popup = Some(Popup::Category);
                }
            }
            UiAction::OpenNaturePicker => {
                if self.form_mode == Some(FormMode::Contribution) {
                    self.keyboard_focus = None;
                    self.form_focus = 1;
                    self.popup = Some(Popup::ContributionNature);
                    self.popup_selection = self.contribution_nature;
                }
            }
            UiAction::OpenFilterPicker => {
                if self.screen == Screen::Transactions {
                    self.keyboard_focus = None;
                    self.popup_selection = TransactionFilter::ALL
                        .iter()
                        .position(|f| *f == self.transaction_filter)
                        .unwrap_or(0);
                    self.popup = Some(Popup::TransactionFilter);
                }
            }
            UiAction::OpenCalendar(target) => {
                let value = match target {
                    CalendarTarget::TransactionDate => self.form_value("Date"),
                    CalendarTarget::DueDate => self.form_value("Due Date"),
                    CalendarTarget::Period => None,
                };
                self.calendar_date = value
                    .and_then(|value| parse_date(value).ok())
                    .unwrap_or_else(|| {
                        if target == CalendarTarget::Period {
                            self.period
                        } else {
                            self.now.date_naive()
                        }
                    });
                self.keyboard_focus = None;
                self.popup = Some(Popup::Calendar(target));
            }
            UiAction::SelectCategory(category) => {
                self.set_form_value("Category", category.as_deref().unwrap_or(""));
                self.popup = None;
                // Intelligent auto-tab: Category -> Description
                self.focus_form_label("Description");
            }
            UiAction::SelectTransactionKind(index) => {
                self.popup = None;
                if let Some(editing_id) = self.editing_transaction_id {
                    // When editing an existing cash entry, allow switching only Received <-> Paid
                    // while preserving transaction identity and all entered fields.
                    let clamped = index.min(1);
                    let was_untouched = self.description_untouched;
                    let saved_person = self.editing_person.clone();
                    let previous = self
                        .form_field_labels()
                        .into_iter()
                        .zip(self.form_fields.iter().cloned())
                        .collect::<Vec<_>>();
                    self.open_transaction_form(TransactionKind::ALL[clamped]);
                    self.editing_transaction_id = Some(editing_id);
                    self.editing_person = saved_person;
                    for (field_index, label) in self.form_field_labels().into_iter().enumerate() {
                        if let Some((_, value)) =
                            previous.iter().find(|(old_label, _)| *old_label == label)
                        {
                            self.form_fields[field_index] = value.clone();
                        }
                    }
                    self.description_untouched = was_untouched;
                    self.focus_form_label("Category");
                } else if index == TransactionKind::ALL.len() {
                    self.form_kind = index;
                    self.open_contribution_form();
                } else {
                    let was_untouched = self.description_untouched;
                    let previous = if self.form_mode == Some(FormMode::Transaction) {
                        self.form_field_labels()
                            .into_iter()
                            .zip(self.form_fields.iter().cloned())
                            .collect::<Vec<_>>()
                    } else {
                        Vec::new()
                    };
                    self.open_transaction_form(TransactionKind::ALL[index]);
                    for (field_index, label) in self.form_field_labels().into_iter().enumerate() {
                        if let Some((_, value)) =
                            previous.iter().find(|(old_label, _)| *old_label == label)
                        {
                            self.form_fields[field_index] = value.clone();
                        }
                    }
                    self.description_untouched = was_untouched;
                    // Intelligent auto-tab: Type -> Category
                    self.focus_form_label("Category");
                }
            }
            UiAction::SelectContributionNature(index) => {
                self.contribution_nature = index % ContributionNature::ALL.len();
                self.popup = None;
            }
            UiAction::ShiftCalendarMonth(amount) => self.shift_calendar_month(amount),
            UiAction::CalendarToday => self.calendar_date = self.now.date_naive(),
            UiAction::SelectCalendarDate(date) => self.calendar_date = date,
            UiAction::ConfirmCalendar => self.confirm_calendar(database)?,
            UiAction::CancelPopup => self.popup = None,
            UiAction::FocusField(index) => {
                self.form_field = index;
                self.form_focus = self.form_field_focus(index);
                self.sync_form_cursor_to_end();
            }
            UiAction::SaveForm => self.save_form(database)?,
            UiAction::CancelForm => {
                self.form_mode = None;
                self.editing_transaction_id = None;
                self.editing_person = None;
                self.settlement_id = None;
                self.popup = None;
                self.keyboard_focus = None;
                self.status.clear();
            }
            UiAction::ChangeMonth(amount) => self.change_month(amount, database)?,
            UiAction::ChangeYear(amount) => self.change_year(amount, database)?,
            UiAction::TransactionFilter(filter) => {
                self.popup = None;
                self.transaction_filter = filter;
                self.selection = 0;
                self.refresh(database)?;
            }
            UiAction::ToggleTransactionHistory => {
                self.transaction_filter =
                    if self.transaction_filter == TransactionFilter::AllHistory {
                        TransactionFilter::ThisMonth
                    } else {
                        TransactionFilter::AllHistory
                    };
                self.selection = 0;
                self.refresh(database)?;
            }
            UiAction::ToggleSortOrder => {
                self.sort_descending = !self.sort_descending;
                database.set_setting(
                    "default_sort",
                    if self.sort_descending { "desc" } else { "asc" },
                )?;
                self.sort_transactions();
                self.selection = 0;
                self.status = if self.sort_descending {
                    "Sorted by transaction date: newest first.".into()
                } else {
                    "Sorted by transaction date: oldest first.".into()
                };
            }
            UiAction::ContributionFilter(filter) => {
                self.contribution_filter = filter;
                self.selection = 0;
                self.refresh(database)?;
            }
            UiAction::DebtFilter(filter) => {
                self.debt_filter = filter;
                self.selection = 0;
                self.clamp_selections();
            }
            UiAction::ReportView(view) => {
                self.report_view = view;
                self.selection = 0;
                self.refresh(database)?;
            }
            UiAction::Search => {
                self.search.clear();
                self.search_cursor = 0;
                self.searching = true;
                self.status =
                    "Search transactions (description, category, person). Enter applies; Esc clears."
                        .into();
            }
            UiAction::EditSelected => {
                if let Some(record) = self
                    .visible_transactions()
                    .get(self.selection)
                    .map(|record| (*record).clone())
                {
                    self.keyboard_focus = None;
                    self.open_edit_form(&record);
                }
            }
            UiAction::DeleteSelected => {
                if let Some(id) = self
                    .visible_transactions()
                    .get(self.selection)
                    .map(|record| record.id)
                {
                    self.confirmation_id = Some(id);
                    self.selection = 0;
                    self.status = format!("Delete transaction #{id}? Confirm or cancel.");
                }
            }
            UiAction::ConfirmDelete => {
                if let Some(id) = self.confirmation_id.take() {
                    match database.delete_transaction(id) {
                        Ok(()) => self.status = format!("Success: transaction #{id} deleted."),
                        Err(error) => self.status = format!("Error: {error}"),
                    }
                    self.refresh(database)?;
                }
            }
            UiAction::CancelDelete => {
                self.confirmation_id = None;
                self.status = "Deletion cancelled.".into();
            }
            UiAction::SelectDashboardRow(pane, index) => {
                self.dashboard_pane = pane;
                match pane {
                    DashboardPane::Incoming => self.incoming_selection = index,
                    DashboardPane::Outgoing => self.outgoing_selection = index,
                }
                self.clamp_selections();
            }
            UiAction::SelectTransaction(index)
            | UiAction::SelectLoan(index)
            | UiAction::SelectContribution(index) => {
                self.selection = index;
                self.clamp_selections();
            }
            UiAction::RepaySelected => {
                if self.debt_filter == DebtFilter::Repayments {
                    self.status =
                        "Switch to Outstanding or History to select a loan to repay.".into();
                    return Ok(false);
                }
                if let Some(loan) = self
                    .visible_loans()
                    .get(self.selection)
                    .map(|loan| (*loan).clone())
                {
                    if loan.outstanding.0 > 0 {
                        self.keyboard_focus = None;
                        self.open_repayment_form(&loan);
                    } else {
                        self.status = "Selected loan is already fully repaid.".into();
                    }
                }
            }
            UiAction::SettleContribution => {
                if let Some(record) = self
                    .visible_contributions()
                    .get(self.selection)
                    .map(|record| (*record).clone())
                {
                    if record.outstanding.0 > 0 {
                        self.keyboard_focus = None;
                        self.open_settlement_form(&record);
                    } else {
                        self.status = "Selected contribution has no outstanding balance.".into();
                    }
                }
            }
            // Settings actions (shared by both full-screen Settings and Settings Modal Overlay)
            UiAction::OpenSettingsModal => {
                self.settings_modal = true;
                self.settings_focus_content = false;
                self.settings_snapshot = self.current_snapshot();
                self.settings_dirty = false;
                self.settings_discard_confirm = false;
                self.discard_confirm_selection = 0;
                self.settings_status.clear();
                self.keyboard_focus = None;
                self.popup = None;
            }
            UiAction::SelectSettingsSection(section) => {
                self.set_settings_section(section);
                self.shortcut_capture = None;
            }
            UiAction::CheckForUpdates => {
                if !self.updater.is_busy() {
                    self.updater.indicator_unread = false;
                    self.updater.phase = UpdatePhase::Checking;
                    self.updater_rx = Some(updater::spawn_update_check());
                }
            }
            UiAction::RequestInstallUpdate => {
                if self.updater.has_available_update()
                    && self
                        .updater
                        .latest_release
                        .as_ref()
                        .is_some_and(|r| r.asset.is_some())
                {
                    self.updater.phase = UpdatePhase::ConfirmingInstall;
                }
            }
            UiAction::CancelInstallUpdate => {
                if matches!(self.updater.phase, UpdatePhase::ConfirmingInstall) {
                    self.updater.phase = UpdatePhase::Available;
                }
            }
            UiAction::ConfirmInstallUpdate => {
                if let Some(release) = self.updater.latest_release.clone() {
                    // Always back up the user's financial database BEFORE starting any update!
                    let backup_path = database.path().with_file_name(format!(
                        "finance-backup-pre-update-{}.sqlite3",
                        self.now.format("%Y%m%d-%H%M%S")
                    ));
                    match database.backup_to(&backup_path) {
                        Ok(()) => {
                            let backup_name = backup_path
                                .file_name()
                                .and_then(|s| s.to_str())
                                .unwrap_or("backup")
                                .to_string();
                            self.latest_backup_path = Some(backup_path.display().to_string());
                            self.updater.last_backup_path = Some(backup_path.display().to_string());
                            let data_dir = database
                                .path()
                                .parent()
                                .map(std::path::Path::to_path_buf)
                                .unwrap_or_else(std::env::temp_dir);
                            self.updater.phase = UpdatePhase::Downloading {
                                downloaded: 0,
                                total: release.asset.as_ref().map(|a| a.size),
                                phase: "Preparing verified download...".into(),
                            };
                            self.updater_rx = Some(updater::spawn_download_and_install(
                                release,
                                data_dir,
                                backup_name,
                            ));
                        }
                        Err(err) => {
                            self.updater.phase = UpdatePhase::Error(UpdateError::new(
                                UpdateErrorKind::InstallError,
                                "Pre-update database backup failed; update aborted to protect your records",
                                Some(err.to_string()),
                            ));
                        }
                    }
                }
            }
            UiAction::SaveSettings | UiAction::SaveAndCloseSettings => {
                let close_after = matches!(action, UiAction::SaveAndCloseSettings);
                // If user clicked Save directly while a captured shortcut is still held/staged
                // (e.g., on terminals that do not emit KeyEventKind::Release), finalize or reject it first.
                if let Some(capture) = self.shortcut_capture.clone() {
                    if let Some(conflict) = capture.conflict {
                        let msg = format!("Error: FAILED TO SAVE SHORTCUTS ({conflict})");
                        self.settings_status = msg.clone();
                        self.status = msg;
                        return Ok(false);
                    }
                    if let Some(err) = capture.error {
                        let msg = format!("Error: FAILED TO SAVE SHORTCUTS ({err})");
                        self.settings_status = msg.clone();
                        self.status = msg;
                        return Ok(false);
                    }
                    if let Some(binding) = capture.candidate {
                        if let Err(conflict) = self.keybindings.stage_set(capture.action, binding) {
                            let msg = format!("Error: FAILED TO SAVE SHORTCUTS ({conflict})");
                            self.settings_status = msg.clone();
                            self.status = msg;
                            return Ok(false);
                        }
                        self.shortcut_capture = None;
                    } else {
                        // Listening started with no key pressed yet; cancel recording cleanly before saving.
                        self.shortcut_capture = None;
                    }
                }
                if let Err(validation_err) = self.keybindings.validate_all() {
                    let msg = format!("Error: FAILED TO SAVE SHORTCUTS ({validation_err})");
                    self.settings_status = msg.clone();
                    self.status = msg;
                    return Ok(false);
                }
                let save_res = (|| -> Result<(), DbError> {
                    let scroll_str = self.scroll_step.to_string();
                    let pref_pairs: [(&str, &str); 9] = [
                        ("currency", self.currency.as_str()),
                        (
                            "currency_use_symbol",
                            if self.currency_use_symbol {
                                "true"
                            } else {
                                "false"
                            },
                        ),
                        ("date_format", self.date_format.as_str()),
                        ("clock_24h", if self.clock_24h { "true" } else { "false" }),
                        (
                            "compact_density",
                            if self.compact_density {
                                "true"
                            } else {
                                "false"
                            },
                        ),
                        (
                            "show_hover_hints",
                            if self.show_hover_hints {
                                "true"
                            } else {
                                "false"
                            },
                        ),
                        ("scroll_step", scroll_str.as_str()),
                        (
                            "reminders_enabled",
                            if self.reminders_enabled {
                                "true"
                            } else {
                                "false"
                            },
                        ),
                        (
                            "default_sort",
                            if self.sort_descending { "desc" } else { "asc" },
                        ),
                    ];
                    database.set_settings_batch(&pref_pairs)?;
                    self.theme.save(database)?;
                    self.keybindings.save_all(database)?;
                    Ok(())
                })();
                match save_res {
                    Ok(()) => {
                        // Verify runtime shortcut manager matches persisted database state
                        self.keybindings = KeyBindings::load(database);
                        self.settings_snapshot = self.current_snapshot();
                        self.settings_dirty = false;
                        self.settings_discard_confirm = false;
                        self.settings_status = "Success: ALL CHANGES SAVED".into();
                        self.status = "Success: ALL CHANGES SAVED".into();
                        if close_after {
                            self.settings_modal = false;
                        }
                        self.refresh(database)?;
                    }
                    Err(err) => {
                        let msg = if self.settings_section == SettingsSection::KeyboardShortcuts {
                            format!("Error: FAILED TO SAVE SHORTCUTS ({err})")
                        } else {
                            format!("Error: SAVE FAILED ({err})")
                        };
                        self.settings_status = msg.clone();
                        self.status = msg;
                    }
                }
            }
            UiAction::CancelSettings => {
                self.shortcut_capture = None;
                if self.settings_dirty {
                    self.restore_settings_snapshot();
                    self.settings_status = "Warning: CHANGES DISCARDED".into();
                    self.status = "Warning: CHANGES DISCARDED".into();
                    self.refresh(database)?;
                }
                if self.settings_modal {
                    self.settings_modal = false;
                }
            }
            UiAction::ConfirmDiscardSettings => {
                self.shortcut_capture = None;
                self.restore_settings_snapshot();
                self.settings_status = "Warning: CHANGES DISCARDED".into();
                self.status = "Warning: CHANGES DISCARDED".into();
                if self.settings_modal {
                    self.settings_modal = false;
                } else if self.screen == Screen::Settings {
                    self.screen = Screen::Dashboard;
                }
                self.refresh(database)?;
            }
            UiAction::KeepEditingSettings => {
                self.settings_discard_confirm = false;
            }
            UiAction::ResetSettingsSection => {
                match self.settings_section {
                    SettingsSection::GeneralPreferences => {
                        self.reminders_enabled = true;
                        self.show_hover_hints = true;
                        self.compact_density = false;
                    }
                    SettingsSection::Currency => {
                        self.currency = "USD".into();
                        self.currency_use_symbol = false;
                    }
                    SettingsSection::DateTime => {
                        self.date_format = "%Y-%m-%d".into();
                        self.clock_24h = true;
                    }
                    SettingsSection::Appearance => {
                        self.compact_density = false;
                        self.theme = Theme::default();
                    }
                    SettingsSection::MouseSettings => {
                        self.show_hover_hints = true;
                        self.scroll_step = 2;
                    }
                    SettingsSection::NavigationPreferences
                    | SettingsSection::TransactionPreferences => {
                        self.sort_descending = true;
                        self.transaction_filter = TransactionFilter::ThisMonth;
                        self.debt_filter = DebtFilter::Outstanding;
                    }
                    SettingsSection::ReminderSettings => {
                        self.reminders_enabled = true;
                    }
                    SettingsSection::KeyboardShortcuts => {
                        self.shortcut_capture = None;
                        self.keybindings.stage_reset_all();
                    }
                    _ => return Ok(false),
                }
                self.mark_settings_dirty();
            }
            UiAction::SelectThemePreset(preset) => {
                self.theme = Theme::from_preset(preset);
                self.mark_settings_dirty();
            }
            UiAction::CycleThemeColor(slot) => {
                self.theme.cycle_slot(slot);
                self.mark_settings_dirty();
            }
            UiAction::SelectCurrency(currency) => {
                if CURRENCIES.iter().any(|(code, _)| *code == currency) {
                    self.currency = currency;
                    self.mark_settings_dirty();
                    self.status = format!(
                        "Warning: display currency staged as {} (not exchange-rate converted). Press Save to persist.",
                        self.currency
                    );
                }
            }
            UiAction::ToggleCurrencySymbol => {
                self.currency_use_symbol = !self.currency_use_symbol;
                self.mark_settings_dirty();
            }
            UiAction::SetDateFormat(fmt) => {
                if DATE_FORMATS.iter().any(|(code, _)| *code == fmt) {
                    self.date_format = fmt;
                    self.mark_settings_dirty();
                }
            }
            UiAction::ToggleClock24h => {
                self.clock_24h = !self.clock_24h;
                self.mark_settings_dirty();
            }
            UiAction::ToggleDensity => {
                self.compact_density = !self.compact_density;
                self.mark_settings_dirty();
            }
            UiAction::ToggleHoverHints => {
                self.show_hover_hints = !self.show_hover_hints;
                self.mark_settings_dirty();
            }
            UiAction::CycleScrollStep => {
                self.scroll_step = match self.scroll_step {
                    1 => 2,
                    2 => 3,
                    _ => 1,
                };
                self.mark_settings_dirty();
            }
            UiAction::ToggleReminders => {
                self.reminders_enabled = !self.reminders_enabled;
                self.mark_settings_dirty();
            }
            UiAction::SelectShortcutRow(idx) => {
                self.shortcut_selection = idx.min(BindableAction::ALL.len().saturating_sub(1));
                self.shortcut_capture = None;
            }
            UiAction::StartRebind => {
                let target = BindableAction::ALL[self.shortcut_selection];
                self.shortcut_capture = Some(ShortcutCapture {
                    action: target,
                    candidate: None,
                    conflict: None,
                    error: None,
                });
                self.settings_status.clear();
            }
            UiAction::ResetSelectedShortcut => {
                let target = BindableAction::ALL[self.shortcut_selection];
                self.shortcut_capture = None;
                match self.keybindings.stage_reset_one(target) {
                    Ok(()) => {
                        self.mark_settings_dirty();
                        self.status = format!(
                            "Success: '{}' reset to {} (press Save to persist).",
                            target.label(),
                            self.keybindings.display(target)
                        );
                    }
                    Err(err) => {
                        self.settings_status = format!("Warning: {err}");
                        self.status = format!("Warning: {err}");
                    }
                }
            }
            UiAction::ResetAllShortcuts => {
                self.shortcut_capture = None;
                self.keybindings.stage_reset_all();
                self.mark_settings_dirty();
                self.status =
                    "Success: all shortcuts staged to defaults (press Save to persist).".into();
            }
            UiAction::Backup => {
                let path = database.path().with_file_name(format!(
                    "finance-backup-{}.sqlite3",
                    self.now.format("%Y%m%d-%H%M%S")
                ));
                match database.backup_to(&path) {
                    Ok(()) => {
                        self.latest_backup_path = Some(path.display().to_string());
                        self.status = format!("Success: backup saved to {}.", path.display());
                    }
                    Err(error) => self.status = format!("Error: {error}"),
                }
            }
            UiAction::Restore => match database.latest_backup()? {
                Some(path) => match database.restore_from(&path) {
                    Ok(()) => {
                        self.status = format!("Success: restored from {}.", path.display());
                        self.refresh(database)?;
                    }
                    Err(error) => self.status = format!("Error: {error}"),
                },
                None => self.status = "Warning: no timestamped backup was found.".into(),
            },
            UiAction::IntegrityCheck => match database.integrity_check() {
                Ok(()) => {
                    let msg = "Success: DATABASE INTEGRITY CHECK PASSED".to_string();
                    self.status = msg.clone();
                    self.tool_status = msg;
                }
                Err(error) => {
                    let msg = format!("Error: {error}");
                    self.status = msg.clone();
                    self.tool_status = msg;
                }
            },
            UiAction::ExportCsv => {
                let path = database.path().with_file_name(format!(
                    "fintrack-export-{}.csv",
                    self.now.format("%Y%m%d-%H%M%S")
                ));
                match database.export_transactions_csv(&path) {
                    Ok(count) => {
                        let msg = format!("Success: exported {count} rows to {}.", path.display());
                        self.status = msg.clone();
                        self.tool_status = msg;
                    }
                    Err(error) => {
                        let msg = format!("Error: {error}");
                        self.status = msg.clone();
                        self.tool_status = msg;
                    }
                }
            }
            UiAction::OpenToolsModal => {
                self.settings_modal = false;
                self.tools_view = Some(ToolView::Menu);
                self.tools_selection = 0;
                self.tool_status.clear();
                self.keyboard_focus = None;
                self.popup = None;
                self.refresh(database)?;
            }
            UiAction::CloseToolsModal => {
                self.tools_view = None;
                self.tool_fields.clear();
                self.tool_focus = 0;
                self.tool_status.clear();
                self.keyboard_focus = None;
            }
            UiAction::SelectTool(view) => {
                self.tool_status.clear();
                self.keyboard_focus = None;
                self.tool_footer_selection = 0;
                self.tools_view = Some(view);
                self.refresh(database)?;
                match view {
                    ToolView::SetOpeningBalance => {
                        let current = self.month_end_review.opening_cents;
                        let init_amt = format!(
                            "{}{}.{:02}",
                            if current < 0 { "-" } else { "" },
                            current.unsigned_abs() / 100,
                            current.unsigned_abs() % 100
                        );
                        let eff = self.period.format("%Y-%m-%d").to_string();
                        self.tool_fields = vec![init_amt, eff, String::new()];
                        self.tool_focus = 0;
                        self.sync_tool_cursor_to_end();
                    }
                    ToolView::BalanceReconciliation => {
                        let calc = self.month_end_review.closing_cents;
                        let init_amt = format!(
                            "{}{}.{:02}",
                            if calc < 0 { "-" } else { "" },
                            calc.unsigned_abs() / 100,
                            calc.unsigned_abs() % 100
                        );
                        self.tool_fields = vec![init_amt, String::new()];
                        self.tool_focus = 0;
                        self.sync_tool_cursor_to_end();
                    }
                    _ => {
                        self.tool_fields.clear();
                        self.tool_focus = 0;
                        self.tool_cursor = 0;
                    }
                }
            }
            UiAction::ExecuteCarryForward => {
                match database.carry_forward_balance(self.period.year(), self.period.month()) {
                    Ok(CarryForwardOutcome::Created { target_period, .. }) => {
                        let msg =
                            format!("Success: MONTH BALANCE CARRIED FORWARD TO {target_period}");
                        self.status = msg.clone();
                        self.tool_status = msg;
                        self.tools_view = Some(ToolView::MonthEndReview);
                        self.refresh(database)?;
                    }
                    Ok(CarryForwardOutcome::Updated { target_period, .. }) => {
                        let msg = format!("Success: OPENING BALANCE UPDATED FOR {target_period}");
                        self.status = msg.clone();
                        self.tool_status = msg;
                        self.tools_view = Some(ToolView::MonthEndReview);
                        self.refresh(database)?;
                    }
                    Ok(CarryForwardOutcome::AlreadyCurrent { target_period, .. }) => {
                        let msg =
                            format!("Success: {target_period} OPENING BALANCE ALREADY CURRENT");
                        self.status = msg.clone();
                        self.tool_status = msg;
                        self.tools_view = Some(ToolView::MonthEndReview);
                    }
                    Err(err) => {
                        let msg = format!("Warning: {err}");
                        self.status = msg.clone();
                        self.tool_status = msg;
                    }
                }
            }
            UiAction::TogglePeriodLock => {
                match database.toggle_period_lock(self.period.year(), self.period.month(), "") {
                    Ok(locked) => {
                        let msg = if locked {
                            format!("Success: PERIOD {} LOCKED", self.period.format("%Y-%m"))
                        } else {
                            format!("Success: PERIOD {} UNLOCKED", self.period.format("%Y-%m"))
                        };
                        self.status = msg.clone();
                        self.tool_status = msg;
                        self.refresh(database)?;
                    }
                    Err(err) => {
                        let msg = format!("Warning: {err}");
                        self.status = msg.clone();
                        self.tool_status = msg;
                    }
                }
            }
            UiAction::SubmitOpeningBalance => {
                let amt_str = self.tool_fields.first().cloned().unwrap_or_default();
                let date_str = self.tool_fields.get(1).cloned().unwrap_or_default();
                let reason = self.tool_fields.get(2).cloned().unwrap_or_default();
                match (parse_signed_cents(&amt_str), parse_date(&date_str)) {
                    (Ok(cents), Ok(eff_date)) => {
                        match database.set_opening_balance(
                            self.period.year(),
                            self.period.month(),
                            cents,
                            eff_date,
                            &reason,
                        ) {
                            Ok(()) => {
                                let msg = "Success: OPENING BALANCE SAVED".to_string();
                                self.status = msg.clone();
                                self.tool_status = msg;
                                self.tools_view = Some(ToolView::OpeningBalances);
                                self.refresh(database)?;
                            }
                            Err(err) => self.tool_status = format!("Warning: {err}"),
                        }
                    }
                    (Err(err), _) | (_, Err(err)) => {
                        self.tool_status = format!("Warning: {err}");
                    }
                }
            }
            UiAction::SubmitReconciliation => {
                let exp_str = self.tool_fields.first().cloned().unwrap_or_default();
                let notes = self.tool_fields.get(1).cloned().unwrap_or_default();
                match parse_signed_cents(&exp_str) {
                    Ok(expected_cents) => {
                        match database.record_reconciliation(
                            self.period.year(),
                            self.period.month(),
                            expected_cents,
                            &notes,
                        ) {
                            Ok(rec) => {
                                let msg = if rec.status == "matched" {
                                    "Success: BALANCE RECONCILED — MATCHED".to_string()
                                } else {
                                    format!(
                                        "Warning: DISCREPANCY RECORDED ({})",
                                        self.format_amount(rec.difference_cents)
                                    )
                                };
                                self.status = msg.clone();
                                self.tool_status = msg;
                                self.refresh(database)?;
                            }
                            Err(err) => self.tool_status = format!("Warning: {err}"),
                        }
                    }
                    Err(err) => self.tool_status = format!("Warning: {err}"),
                }
            }
            UiAction::ToolFocusField(idx) => {
                self.tool_focus = idx;
                self.sync_tool_cursor_to_end();
            }
        }
        Ok(false)
    }

    pub fn form_value(&self, label: &str) -> Option<&str> {
        self.form_field_labels()
            .iter()
            .position(|field| *field == label)
            .and_then(|index| self.form_fields.get(index))
            .map(String::as_str)
    }

    pub fn set_form_value(&mut self, label: &str, value: &str) {
        if let Some(index) = self
            .form_field_labels()
            .iter()
            .position(|field| *field == label)
        {
            if let Some(field) = self.form_fields.get_mut(index) {
                *field = value.to_string();
            }
            if self.form_field_index_for_focus(self.form_focus) == Some(index) {
                self.form_cursor = value.chars().count();
            }
        }
    }

    pub fn form_selector_count(&self) -> usize {
        match self.form_mode {
            Some(FormMode::Transaction) if self.transaction_type_selectable() => 1,
            Some(FormMode::Contribution) => 1,
            _ => 0,
        }
    }

    pub fn form_field_focus(&self, field_index: usize) -> usize {
        match self.form_mode {
            Some(FormMode::Transaction) if self.transaction_type_selectable() => {
                if field_index == 0 { 0 } else { field_index + 1 }
            }
            Some(FormMode::Contribution) => {
                if field_index == 0 {
                    0
                } else {
                    field_index + 1
                }
            }
            _ => field_index,
        }
    }

    fn form_field_index_for_focus(&self, focus: usize) -> Option<usize> {
        (0..self.form_field_labels().len()).find(|&index| self.form_field_focus(index) == focus)
    }

    pub fn transaction_type_selectable(&self) -> bool {
        self.form_mode == Some(FormMode::Transaction)
            && if self.is_editing_transaction() {
                self.form_kind < 2
            } else {
                self.form_kind < 3
            }
    }

    pub fn form_save_focus(&self) -> usize {
        self.form_selector_count() + self.form_field_labels().len()
    }

    fn form_control_count(&self) -> usize {
        self.form_save_focus() + 2
    }

    fn open_category_form(&mut self) {
        self.popup = None;
        self.form_mode = Some(FormMode::Category);
        self.form_fields = vec![String::new()];
        self.form_field = 0;
        self.form_focus = 0;
        self.form_cursor = 0;
        self.status.clear();
    }

    fn shift_calendar_days(&mut self, days: i64) {
        if let Some(date) = self
            .calendar_date
            .checked_add_signed(chrono::Duration::days(days))
        {
            self.calendar_date = date;
        }
    }

    fn shift_calendar_month(&mut self, amount: i32) {
        let months = chrono::Months::new(amount.unsigned_abs());
        let shifted = if amount < 0 {
            self.calendar_date.checked_sub_months(months)
        } else {
            self.calendar_date.checked_add_months(months)
        };
        if let Some(date) = shifted {
            self.calendar_date = date;
        }
    }

    fn confirm_calendar(&mut self, database: &Database) -> Result<(), DbError> {
        let Some(Popup::Calendar(target)) = self.popup else {
            return Ok(());
        };
        self.popup = None;
        match target {
            CalendarTarget::TransactionDate => {
                self.set_form_value("Date", &self.calendar_date.format("%Y-%m-%d").to_string());
                if self.form_field_labels().contains(&"Person Name") {
                    self.focus_form_label("Person Name");
                } else {
                    self.form_focus = self.form_save_focus();
                }
            }
            CalendarTarget::DueDate => {
                self.set_form_value(
                    "Due Date",
                    &self.calendar_date.format("%Y-%m-%d").to_string(),
                );
                self.form_focus = self.form_save_focus();
            }
            CalendarTarget::Period => {
                self.period = month_start(self.calendar_date);
                self.refresh(database)?;
            }
        }
        Ok(())
    }

    fn handle_form_key(&mut self, key: KeyEvent, database: &mut Database) -> Result<(), DbError> {
        if key.code == KeyCode::Esc {
            self.handle_action(UiAction::CancelForm, database)?;
            return Ok(());
        }
        if key.code == KeyCode::Tab || key.code == KeyCode::BackTab {
            let control_count = self.form_control_count();
            self.form_focus = if key.code == KeyCode::Tab {
                (self.form_focus + 1) % control_count
            } else {
                self.form_focus.checked_sub(1).unwrap_or(control_count - 1)
            };
            if let Some(index) = self.form_field_index_for_focus(self.form_focus) {
                self.form_field = index;
            }
            self.sync_form_cursor_to_end();
            return Ok(());
        }
        if key.code == KeyCode::Enter && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.handle_action(UiAction::SaveForm, database)?;
            return Ok(());
        }
        let save_focus = self.form_save_focus();
        // Horizontal arrow navigation between [ Save ] and [ Cancel ] footer buttons
        if (self.form_focus == save_focus || self.form_focus == save_focus + 1)
            && matches!(key.code, KeyCode::Left | KeyCode::Right)
        {
            self.form_focus = if self.form_focus == save_focus {
                save_focus + 1
            } else {
                save_focus
            };
            return Ok(());
        }
        let selector_focus = match self.form_mode {
            Some(FormMode::Transaction) if self.transaction_type_selectable() => Some(1),
            Some(FormMode::Contribution) => Some(1),
            _ => None,
        };
        if key.code == KeyCode::F(2) && selector_focus.is_some() {
            match self.form_mode {
                Some(FormMode::Transaction) => {
                    let count = if self.is_editing_transaction() { 2 } else { 3 };
                    self.handle_action(
                        UiAction::SelectTransactionKind((self.form_kind + 1) % count),
                        database,
                    )?;
                }
                Some(FormMode::Contribution) => {
                    self.handle_action(
                        UiAction::SelectContributionNature(self.contribution_nature + 1),
                        database,
                    )?;
                }
                _ => {}
            }
            return Ok(());
        }
        if selector_focus == Some(self.form_focus)
            && matches!(key.code, KeyCode::Enter | KeyCode::Char(' '))
        {
            match self.form_mode {
                Some(FormMode::Transaction) => {
                    self.handle_action(UiAction::OpenTypePicker, database)?;
                }
                Some(FormMode::Contribution) => {
                    self.handle_action(UiAction::OpenNaturePicker, database)?;
                }
                _ => {}
            }
            return Ok(());
        }
        if key.code == KeyCode::Up && self.form_focus > 0 {
            self.form_focus -= 1;
            if let Some(index) = self.form_field_index_for_focus(self.form_focus) {
                self.form_field = index;
            }
            self.sync_form_cursor_to_end();
            return Ok(());
        }
        if key.code == KeyCode::Down && self.form_focus + 1 < self.form_control_count() {
            self.form_focus += 1;
            if let Some(index) = self.form_field_index_for_focus(self.form_focus) {
                self.form_field = index;
            }
            self.sync_form_cursor_to_end();
            return Ok(());
        }
        if key.code == KeyCode::Enter {
            if self.form_focus == save_focus {
                self.handle_action(UiAction::SaveForm, database)?;
            } else if self.form_focus == save_focus + 1 {
                self.handle_action(UiAction::CancelForm, database)?;
            } else {
                let field_label = self
                    .form_field_index_for_focus(self.form_focus)
                    .and_then(|index| self.form_field_labels().get(index).copied());
                match field_label {
                    Some("Amount" | "Settlement amount") => {
                        let raw = self
                            .form_value(field_label.unwrap_or("Amount"))
                            .unwrap_or("");
                        match Money::parse(raw) {
                            Ok(_) => {
                                self.status.clear();
                                self.advance_form_focus();
                            }
                            Err(err) => {
                                self.status = format!("Error: {err}");
                            }
                        }
                    }
                    Some("Category") => {
                        self.handle_action(UiAction::OpenCategoryPicker, database)?;
                    }
                    Some("Description") => {
                        self.status.clear();
                        self.advance_form_focus();
                    }
                    Some("Date") => {
                        let raw = self.form_value("Date").unwrap_or("");
                        if parse_date(raw).is_ok() {
                            self.status.clear();
                            if self.form_field_labels().contains(&"Person Name") {
                                self.focus_form_label("Person Name");
                            } else {
                                self.form_focus = self.form_save_focus();
                            }
                        } else {
                            self.handle_action(
                                UiAction::OpenCalendar(CalendarTarget::TransactionDate),
                                database,
                            )?;
                        }
                    }
                    Some("Person Name") => {
                        let raw = self.form_value("Person Name").unwrap_or("").trim();
                        if raw.is_empty() {
                            self.status = "Error: enter a person name.".into();
                        } else {
                            self.status.clear();
                            self.focus_form_label("Due Date");
                        }
                    }
                    Some("Due Date") => {
                        let raw = self.form_value("Due Date").unwrap_or("");
                        if parse_date(raw).is_ok() {
                            self.status.clear();
                            self.form_focus = self.form_save_focus();
                        } else {
                            self.handle_action(
                                UiAction::OpenCalendar(CalendarTarget::DueDate),
                                database,
                            )?;
                        }
                    }
                    _ => {
                        self.advance_form_focus();
                    }
                }
            }
            return Ok(());
        }
        let Some(field_index) = self.form_field_index_for_focus(self.form_focus) else {
            return Ok(());
        };
        let field_label = self.form_field_labels().get(field_index).copied();
        if field_label == Some("Category") {
            if key.code == KeyCode::Char(' ') {
                self.handle_action(UiAction::OpenCategoryPicker, database)?;
            }
            return Ok(());
        }
        if field_index >= self.form_fields.len() {
            return Ok(());
        }
        let len = self.form_fields[field_index].chars().count();
        self.form_cursor = self.form_cursor.min(len);
        match key.code {
            KeyCode::Left => {
                self.form_cursor = self.form_cursor.saturating_sub(1);
            }
            KeyCode::Right => {
                self.form_cursor = (self.form_cursor + 1).min(len);
            }
            KeyCode::Home => {
                self.form_cursor = 0;
            }
            KeyCode::End => {
                self.form_cursor = len;
            }
            KeyCode::Char(value)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                    && !value.is_control() =>
            {
                match field_label {
                    Some("Amount" | "Settlement amount") => {
                        let current = &self.form_fields[field_index];
                        let mut candidate = current.clone();
                        let mut cur_copy = self.form_cursor;
                        insert_char_at(&mut candidate, &mut cur_copy, value, 15);
                        let valid_shape = if let Some((whole, frac)) = candidate.split_once('.') {
                            !whole.is_empty()
                                && whole.len() <= 12
                                && whole.chars().all(|c| c.is_ascii_digit())
                                && frac.len() <= 2
                                && frac.chars().all(|c| c.is_ascii_digit())
                        } else {
                            candidate.len() <= 12 && candidate.chars().all(|c| c.is_ascii_digit())
                        };
                        if valid_shape {
                            self.form_fields[field_index] = candidate;
                            self.form_cursor = cur_copy;
                        }
                    }
                    Some("Date" | "Due Date") => {
                        if value.is_ascii_digit() || value == '-' {
                            insert_char_at(
                                &mut self.form_fields[field_index],
                                &mut self.form_cursor,
                                value,
                                10,
                            );
                        }
                    }
                    Some("Loan ID") => {
                        if value.is_ascii_digit() {
                            insert_char_at(
                                &mut self.form_fields[field_index],
                                &mut self.form_cursor,
                                value,
                                10,
                            );
                        }
                    }
                    Some("Description") => {
                        if self.description_untouched && self.form_fields[field_index] == "N/A" {
                            self.form_fields[field_index].clear();
                            self.form_cursor = 0;
                        }
                        self.description_untouched = false;
                        insert_char_at(
                            &mut self.form_fields[field_index],
                            &mut self.form_cursor,
                            value,
                            200,
                        );
                    }
                    Some("Category name") => {
                        insert_char_at(
                            &mut self.form_fields[field_index],
                            &mut self.form_cursor,
                            value,
                            40,
                        );
                    }
                    Some("Person Name" | "Contributor" | "Recipient / Holder") => {
                        insert_char_at(
                            &mut self.form_fields[field_index],
                            &mut self.form_cursor,
                            value,
                            80,
                        );
                    }
                    _ => {
                        insert_char_at(
                            &mut self.form_fields[field_index],
                            &mut self.form_cursor,
                            value,
                            200,
                        );
                    }
                }
            }
            KeyCode::Backspace => {
                if field_label == Some("Description") {
                    self.description_untouched = false;
                }
                backspace_at(&mut self.form_fields[field_index], &mut self.form_cursor);
            }
            KeyCode::Delete => {
                if field_label == Some("Description") {
                    self.description_untouched = false;
                }
                delete_at(&mut self.form_fields[field_index], &mut self.form_cursor);
            }
            _ => {}
        }
        Ok(())
    }

    fn save_form(&mut self, database: &mut Database) -> Result<(), DbError> {
        if self.form_mode == Some(FormMode::Category) {
            let name = self.form_fields.first().map(String::as_str).unwrap_or("");
            match database.add_category(name) {
                Ok(()) => {
                    self.form_mode = None;
                    self.status = format!("Success: category '{}' added.", name.trim());
                    self.refresh(database)?;
                }
                Err(error) => self.status = format!("Error: {error}"),
            }
            return Ok(());
        }
        let values = self.form_fields.clone();
        let labels = self.form_field_labels();
        let field = |name: &str| {
            labels
                .iter()
                .position(|label| *label == name)
                .and_then(|index| values.get(index))
                .map(String::as_str)
                .unwrap_or("")
        };
        let amount = match Money::parse(field(
            if self.form_mode == Some(FormMode::ContributionSettlement) {
                "Settlement amount"
            } else {
                "Amount"
            },
        )) {
            Ok(value) => value,
            Err(error) => {
                self.status = format!("Error: {error}");
                return Ok(());
            }
        };
        let date = if self.form_mode == Some(FormMode::ContributionSettlement) {
            self.now.date_naive()
        } else {
            match parse_date(field("Date")) {
                Ok(value) => value,
                Err(error) => {
                    self.status = format!("Error: {error}");
                    return Ok(());
                }
            }
        };
        let result = match self.form_mode {
            Some(FormMode::Transaction) => {
                let kind = kind_from_index(self.form_kind);
                let (description, category, person, notes, due_date, loan_id) = match kind {
                    TransactionKind::CashReceived | TransactionKind::CashGiven => {
                        let desc = field("Description").trim();
                        (
                            if desc.is_empty() {
                                "N/A".to_string()
                            } else {
                                desc.to_string()
                            },
                            field("Category").to_string(),
                            self.editing_person.clone(),
                            String::new(),
                            None,
                            None,
                        )
                    }
                    TransactionKind::MoneyLent | TransactionKind::MoneyBorrowed => {
                        let due_date = match optional_date(
                            labels
                                .iter()
                                .position(|label| *label == "Due Date")
                                .and_then(|index| values.get(index)),
                        ) {
                            Ok(date) => date,
                            Err(error) => {
                                self.status = format!("Error: {error}");
                                return Ok(());
                            }
                        };
                        if kind == TransactionKind::MoneyLent && due_date.is_none() {
                            self.status = "Error: select a due date for money lent.".into();
                            return Ok(());
                        }
                        let person = nonempty(
                            labels
                                .iter()
                                .position(|label| *label == "Person Name")
                                .and_then(|index| values.get(index)),
                        );
                        if person.is_none() {
                            self.status = "Error: enter a person name.".into();
                            return Ok(());
                        }
                        let desc = field("Description").trim();
                        (
                            if desc.is_empty() {
                                "N/A".to_string()
                            } else {
                                desc.to_string()
                            },
                            field("Category").to_string(),
                            person,
                            String::new(),
                            due_date,
                            None,
                        )
                    }
                    TransactionKind::RepaymentReceived | TransactionKind::RepaymentMade => {
                        let loan_id = match field("Loan ID").parse::<i64>() {
                            Ok(id) => id,
                            Err(_) => {
                                self.status = "Error: enter a valid loan ID.".into();
                                return Ok(());
                            }
                        };
                        (
                            field("Description").to_string(),
                            String::new(),
                            None,
                            field("Notes").to_string(),
                            None,
                            Some(loan_id),
                        )
                    }
                };
                if let Some(loan_id) = loan_id {
                    database.add_repayment(loan_id, amount.0, date, &description, &notes)
                } else {
                    let input = NewTransaction {
                        kind,
                        amount,
                        date,
                        description,
                        category,
                        person,
                        notes,
                        loan_id: None,
                        due_date,
                    };
                    if let Some(id) = self.editing_transaction_id {
                        database.update_cash_transaction(id, &input).map(|()| id)
                    } else {
                        database.add_transaction(&input)
                    }
                }
            }
            Some(FormMode::Contribution) => database.add_contribution(&NewContribution {
                nature: ContributionNature::ALL[self.contribution_nature],
                amount,
                date,
                description: field("Description").to_string(),
                contributor: nonempty(
                    labels
                        .iter()
                        .position(|label| *label == "Contributor")
                        .and_then(|index| values.get(index)),
                ),
                recipient: nonempty(
                    labels
                        .iter()
                        .position(|label| *label == "Recipient")
                        .and_then(|index| values.get(index)),
                ),
                notes: field("Notes").to_string(),
            }),
            Some(FormMode::ContributionSettlement) => {
                let Some(id) = self.settlement_id else {
                    self.status = "Error: no contribution was selected.".into();
                    return Ok(());
                };
                database.settle_contribution(id, amount.0).map(|()| id)
            }
            Some(FormMode::Category) => return Ok(()),
            None => return Ok(()),
        };
        let was_editing = self.editing_transaction_id.is_some();
        match result {
            Ok(id) => {
                self.form_mode = None;
                self.editing_transaction_id = None;
                self.editing_person = None;
                self.settlement_id = None;
                self.popup = None;
                self.period = month_start(date);
                self.status = if was_editing {
                    format!("Success: TRANSACTION UPDATED (#{id})")
                } else {
                    format!("Success: TRANSACTION SAVED (#{id})")
                };
                self.refresh(database)?;
            }
            Err(error) => self.status = format!("Error: {error}"),
        }
        Ok(())
    }

    fn change_month(&mut self, amount: i32, database: &Database) -> Result<(), DbError> {
        let mut year = self.period.year();
        let mut month = self.period.month() as i32 + amount;
        if month < 1 {
            year -= 1;
            month = 12;
        } else if month > 12 {
            year += 1;
            month = 1;
        }
        self.period = NaiveDate::from_ymd_opt(year, month as u32, 1).unwrap_or(self.period);
        self.refresh(database)
    }

    fn change_year(&mut self, amount: i32, database: &Database) -> Result<(), DbError> {
        let year = self.period.year().saturating_add(amount);
        self.period = NaiveDate::from_ymd_opt(year, self.period.month(), 1).unwrap_or(self.period);
        self.refresh(database)
    }

    pub fn open_transaction_form(&mut self, kind: TransactionKind) {
        self.form_mode = Some(FormMode::Transaction);
        self.form_kind = TransactionKind::ALL
            .iter()
            .position(|item| *item == kind)
            .unwrap_or(0);
        let today = self.now.date_naive().format("%Y-%m-%d").to_string();
        let category = self.categories.first().cloned().unwrap_or_default();
        self.form_fields = self
            .form_field_labels()
            .iter()
            .map(|label| match *label {
                "Date" => today.clone(),
                "Description" => "N/A".into(),
                "Category" => category.clone(),
                _ => String::new(),
            })
            .collect();
        self.form_field = 0;
        self.form_focus = 0;
        self.form_cursor = 0;
        self.editing_transaction_id = None;
        self.editing_person = None;
        self.description_untouched = true;
        self.status.clear();
    }

    fn open_repayment_form(&mut self, loan: &LoanRecord) {
        self.open_transaction_form(if loan.direction == "lent" {
            TransactionKind::RepaymentReceived
        } else {
            TransactionKind::RepaymentMade
        });
        self.set_form_value("Description", &format!("Repayment: {}", loan.description));
        self.set_form_value("Loan ID", &loan.id.to_string());
        self.form_field = 0;
        self.form_focus = 0;
        self.form_cursor = 0;
        self.description_untouched = false;
        self.status = format!(
            "Recording repayment for {} (outstanding {}).",
            loan.person,
            self.format_amount(loan.outstanding.0)
        );
    }

    fn open_edit_form(&mut self, record: &TransactionRecord) {
        if !matches!(
            record.kind,
            TransactionKind::CashReceived | TransactionKind::CashGiven
        ) {
            self.status = "Warning: loan and repayment history cannot be edited here.".into();
            return;
        }
        self.open_transaction_form(record.kind);
        self.editing_transaction_id = Some(record.id);
        self.editing_person = nonempty(Some(&record.person));
        self.set_form_value(
            "Amount",
            &format!("{}.{:02}", record.amount.0 / 100, record.amount.0 % 100),
        );
        self.set_form_value("Date", &record.date.format("%Y-%m-%d").to_string());
        self.set_form_value("Description", &record.description);
        self.set_form_value("Category", &record.category);
        self.description_untouched = false;
        self.form_focus = 0;
        self.sync_form_cursor_to_end();
        self.status = format!("Editing transaction #{}; Ctrl+Enter saves.", record.id);
    }

    fn open_contribution_form(&mut self) {
        self.form_mode = Some(FormMode::Contribution);
        self.form_kind = TransactionKind::ALL.len();
        self.contribution_nature = 0;
        self.form_fields = vec![
            String::new(),
            self.now.date_naive().format("%Y-%m-%d").to_string(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ];
        self.form_field = 0;
        self.form_focus = 0;
        self.form_cursor = 0;
        self.description_untouched = false;
        self.status.clear();
    }

    fn open_settlement_form(&mut self, record: &ContributionRecord) {
        self.form_mode = Some(FormMode::ContributionSettlement);
        self.settlement_id = Some(record.id);
        self.form_fields = vec![String::new()];
        self.form_field = 0;
        self.form_focus = 0;
        self.form_cursor = 0;
        self.status = format!(
            "Settle contribution #{} (outstanding {}).",
            record.id,
            self.format_amount(record.outstanding.0)
        );
    }

    pub fn is_searching(&self) -> bool {
        self.searching
    }

    pub fn visible_transactions(&self) -> Vec<&TransactionRecord> {
        self.transactions
            .iter()
            .filter(|record| match self.transaction_filter {
                TransactionFilter::ThisMonth | TransactionFilter::AllHistory => true,
                TransactionFilter::Incoming => record.kind == TransactionKind::CashReceived,
                TransactionFilter::Outgoing => record.kind == TransactionKind::CashGiven,
                TransactionFilter::Lent => record.kind == TransactionKind::MoneyLent,
                TransactionFilter::Borrowed => record.kind == TransactionKind::MoneyBorrowed,
                TransactionFilter::Repayments => matches!(
                    record.kind,
                    TransactionKind::RepaymentReceived | TransactionKind::RepaymentMade
                ),
            })
            .collect()
    }

    pub fn visible_contributions(&self) -> Vec<&ContributionRecord> {
        self.contributions
            .iter()
            .filter(|record| match self.contribution_filter {
                ContributionFilter::ThisPeriod | ContributionFilter::History => true,
                ContributionFilter::Summary => false,
                ContributionFilter::Personal => record.nature == ContributionNature::Personal,
                ContributionFilter::FromOthers => record.nature == ContributionNature::FromOther,
                ContributionFilter::Distributed => record.nature == ContributionNature::Distributed,
                ContributionFilter::HeldOrOwed => matches!(
                    record.nature,
                    ContributionNature::HeldByOther | ContributionNature::OwedBack
                ),
            })
            .collect()
    }

    pub fn visible_loans(&self) -> Vec<&LoanRecord> {
        self.loans
            .iter()
            .filter(|loan| match self.debt_filter {
                DebtFilter::All => true,
                DebtFilter::Outstanding => loan.outstanding.0 > 0,
                DebtFilter::Repaid => loan.status == "Fully Repaid",
                DebtFilter::Overdue => loan.status == "Overdue",
                DebtFilter::Repayments => false,
            })
            .collect()
    }

    pub fn form_field_labels(&self) -> Vec<&'static str> {
        match self.form_mode {
            Some(FormMode::Transaction) => match kind_from_index(self.form_kind) {
                TransactionKind::CashReceived | TransactionKind::CashGiven => {
                    vec!["Amount", "Category", "Description", "Date"]
                }
                TransactionKind::MoneyLent | TransactionKind::MoneyBorrowed => vec![
                    "Amount",
                    "Category",
                    "Description",
                    "Date",
                    "Person Name",
                    "Due Date",
                ],
                TransactionKind::RepaymentReceived | TransactionKind::RepaymentMade => {
                    vec!["Amount", "Date", "Description", "Loan ID", "Notes"]
                }
            },
            Some(FormMode::Contribution) => {
                vec![
                    "Amount",
                    "Date",
                    "Description",
                    "Contributor",
                    "Recipient",
                    "Notes",
                ]
            }
            Some(FormMode::ContributionSettlement) => vec!["Settlement amount"],
            Some(FormMode::Category) => vec!["Category name"],
            None => Vec::new(),
        }
    }
}

pub fn rect_contains(area: Rect, x: u16, y: u16) -> bool {
    x >= area.x
        && x < area.x.saturating_add(area.width)
        && y >= area.y
        && y < area.y.saturating_add(area.height)
}

fn add_report_totals(target: &mut MonthlyReport, source: &MonthlyReport) -> Result<(), DbError> {
    let add = |value: &mut i64, amount: i64, label: &str| {
        *value = value
            .checked_add(amount)
            .ok_or_else(|| DbError::Invalid(format!("annual {label} overflow")))?;
        Ok::<(), DbError>(())
    };
    add(
        &mut target.transaction_count,
        source.transaction_count,
        "transaction count",
    )?;
    add(
        &mut target.cash_received,
        source.cash_received,
        "cash received",
    )?;
    add(&mut target.expenses, source.expenses, "expenses")?;
    add(&mut target.money_lent, source.money_lent, "money lent")?;
    add(
        &mut target.money_borrowed,
        source.money_borrowed,
        "money borrowed",
    )?;
    add(
        &mut target.repayments_received,
        source.repayments_received,
        "repayments received",
    )?;
    add(
        &mut target.repayments_made,
        source.repayments_made,
        "repayments made",
    )?;
    add(
        &mut target.contributions,
        source.contributions,
        "contributions",
    )?;
    add(&mut target.net_cash_flow, source.net_cash_flow, "cash flow")?;
    Ok(())
}

fn optional_date(value: Option<&String>) -> Result<Option<NaiveDate>, String> {
    value
        .map(String::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(parse_date)
        .transpose()
}

fn nonempty(value: Option<&String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// Inserts a non-control UTF-8 character at the character index `cursor` (safe on multi-byte Unicode).
fn insert_char_at(buf: &mut String, cursor: &mut usize, ch: char, max_chars: usize) {
    if ch.is_control() || buf.chars().count() >= max_chars {
        return;
    }
    let char_count = buf.chars().count();
    let idx = (*cursor).min(char_count);
    let byte_idx = buf
        .char_indices()
        .nth(idx)
        .map(|(b, _)| b)
        .unwrap_or(buf.len());
    buf.insert(byte_idx, ch);
    *cursor = idx + 1;
}

/// Deletes the UTF-8 character immediately before `cursor`.
fn backspace_at(buf: &mut String, cursor: &mut usize) {
    let char_count = buf.chars().count();
    let idx = (*cursor).min(char_count);
    if idx == 0 {
        return;
    }
    let start = buf.char_indices().nth(idx - 1).map(|(b, _)| b).unwrap_or(0);
    let end = buf
        .char_indices()
        .nth(idx)
        .map(|(b, _)| b)
        .unwrap_or(buf.len());
    buf.replace_range(start..end, "");
    *cursor = idx - 1;
}

/// Deletes the UTF-8 character at `cursor`.
fn delete_at(buf: &mut String, cursor: &mut usize) {
    let char_count = buf.chars().count();
    let idx = (*cursor).min(char_count);
    if idx >= char_count {
        return;
    }
    let start = buf
        .char_indices()
        .nth(idx)
        .map(|(b, _)| b)
        .unwrap_or(buf.len());
    let end = buf
        .char_indices()
        .nth(idx + 1)
        .map(|(b, _)| b)
        .unwrap_or(buf.len());
    buf.replace_range(start..end, "");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Money, NewTransaction};
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    #[test]
    fn homepage_has_only_dashboard_settings_and_quit() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();

        assert_eq!(app.screen, Screen::Home);
        app.handle_key(
            KeyEvent::new(KeyCode::Char('2'), KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(app.settings_modal);
        assert_eq!(app.screen, Screen::Home);

        app.handle_key(
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(!app.settings_modal);
        assert_eq!(app.screen, Screen::Home);

        // Option 1 opens Dashboard, Esc returns Home
        app.handle_key(
            KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.screen, Screen::Dashboard);

        app.handle_key(
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.screen, Screen::Home);

        // Selecting 3 quits
        assert!(
            app.handle_key(
                KeyEvent::new(KeyCode::Char('3'), KeyModifiers::NONE),
                &mut database
            )
            .unwrap()
        );
    }

    #[test]
    fn navigation_stack_back_preserves_dashboard_state_and_never_quits() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();

        app.handle_action(UiAction::Navigate(Screen::Dashboard), &mut database)
            .unwrap();
        let chosen_period = NaiveDate::from_ymd_opt(2025, 8, 1).unwrap();
        app.period = chosen_period;
        app.dashboard_pane = DashboardPane::Outgoing;
        app.outgoing_selection = 2;

        // Open Contributions -> Debtors -> Back -> Back returns to Dashboard with state preserved
        app.handle_action(UiAction::Navigate(Screen::Contributions), &mut database)
            .unwrap();
        assert_eq!(app.screen, Screen::Contributions);
        assert_eq!(app.nav_stack, vec![Screen::Dashboard]);

        app.handle_action(UiAction::Navigate(Screen::Debtors), &mut database)
            .unwrap();
        assert_eq!(app.screen, Screen::Debtors);
        assert_eq!(
            app.nav_stack,
            vec![Screen::Dashboard, Screen::Contributions]
        );

        let quit1 = app
            .handle_action(UiAction::NavigateBack, &mut database)
            .unwrap();
        assert!(!quit1);
        assert_eq!(app.screen, Screen::Contributions);

        let quit2 = app
            .handle_action(UiAction::NavigateBack, &mut database)
            .unwrap();
        assert!(!quit2);
        assert_eq!(app.screen, Screen::Dashboard);
        assert_eq!(app.period, chosen_period);
        assert_eq!(app.dashboard_pane, DashboardPane::Outgoing);
    }

    #[test]
    fn theme_preset_and_custom_color_persist_across_restart() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("finance.sqlite3");
        let mut database = Database::open(&path).unwrap();
        let mut app = App::new(&database).unwrap();

        assert_eq!(app.theme.preset, ThemePreset::MidnightBlue);

        app.handle_action(UiAction::OpenSettingsModal, &mut database)
            .unwrap();
        app.handle_action(
            UiAction::SelectThemePreset(ThemePreset::DeepOcean),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.theme.preset, ThemePreset::DeepOcean);
        assert!(app.settings_dirty);

        // Cancel restores previous theme
        app.handle_action(UiAction::CancelSettings, &mut database)
            .unwrap();
        assert_eq!(app.theme.preset, ThemePreset::MidnightBlue);
        assert!(!app.settings_modal);

        // Select DeepOcean + cycle custom border color + Save -> persists across restart
        app.handle_action(UiAction::OpenSettingsModal, &mut database)
            .unwrap();
        app.handle_action(
            UiAction::SelectThemePreset(ThemePreset::DeepOcean),
            &mut database,
        )
        .unwrap();
        app.handle_action(
            UiAction::CycleThemeColor(ThemeColorSlot::AccentPrimary),
            &mut database,
        )
        .unwrap();
        let saved_accent = app.theme.accent_primary;
        app.handle_action(UiAction::SaveSettings, &mut database)
            .unwrap();
        assert!(!app.settings_dirty);

        let reopened = Database::open(&path).unwrap();
        let app2 = App::new(&reopened).unwrap();
        assert_eq!(app2.theme.preset, ThemePreset::DeepOcean);
        assert_eq!(app2.theme.accent_primary, saved_accent);
    }

    #[test]
    fn custom_keybinding_works_for_navigation_and_conflicts_are_blocked() {
        use crossterm::event::ModifierKeyCode;

        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("finance.sqlite3");
        let mut database = Database::open(&path).unwrap();
        let mut app = App::new(&database).unwrap();
        app.handle_action(UiAction::OpenSettingsModal, &mut database)
            .unwrap();
        app.settings_section = SettingsSection::KeyboardShortcuts;
        app.shortcut_selection = BindableAction::ALL
            .iter()
            .position(|&a| a == BindableAction::AddTransaction)
            .unwrap();
        app.handle_action(UiAction::StartRebind, &mut database)
            .unwrap();

        // 1. Modifier-only press must NEVER register as a complete shortcut
        app.handle_key_event(
            KeyEvent::new(
                KeyCode::Modifier(ModifierKeyCode::LeftControl),
                KeyModifiers::CONTROL,
            ),
            &mut database,
        )
        .unwrap();
        assert!(app.shortcut_capture.as_ref().unwrap().candidate.is_none());

        // 2. Conflicting key 'd' (OpenDashboard) is flagged and NOT committed on release
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(
            app.shortcut_capture
                .as_ref()
                .unwrap()
                .conflict
                .as_deref()
                .is_some_and(|c| c.contains("SHORTCUT ALREADY IN USE"))
        );
        app.handle_key_event(
            KeyEvent::new_with_kind(
                KeyCode::Char('d'),
                KeyModifiers::NONE,
                KeyEventKind::Release,
            ),
            &mut database,
        )
        .unwrap();
        assert!(app.shortcut_capture.is_some()); // Still recording because of conflict

        // 3. Capture Ctrl+B: Press -> Repeat (ignored) -> Release (confirms & stages!)
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL),
            &mut database,
        )
        .unwrap();
        assert_eq!(
            app.shortcut_capture
                .as_ref()
                .unwrap()
                .candidate
                .unwrap()
                .display(),
            "Ctrl+B"
        );
        app.handle_key_event(
            KeyEvent::new_with_kind(
                KeyCode::Char('b'),
                KeyModifiers::CONTROL,
                KeyEventKind::Repeat,
            ),
            &mut database,
        )
        .unwrap();
        assert!(app.shortcut_capture.is_some()); // Repeat did NOT prematurely commit
        app.handle_key_event(
            KeyEvent::new_with_kind(
                KeyCode::Char('b'),
                KeyModifiers::CONTROL,
                KeyEventKind::Release,
            ),
            &mut database,
        )
        .unwrap();
        assert!(app.shortcut_capture.is_none());
        assert_eq!(
            app.keybindings.display(BindableAction::AddTransaction),
            "Ctrl+B"
        );
        assert!(app.settings_dirty);

        // 4. Alt+Shift+K and Esc cancel test
        app.handle_action(UiAction::StartRebind, &mut database)
            .unwrap();
        app.handle_key_event(
            KeyEvent::new(KeyCode::Char('k'), KeyModifiers::ALT | KeyModifiers::SHIFT),
            &mut database,
        )
        .unwrap();
        assert_eq!(
            app.shortcut_capture
                .as_ref()
                .unwrap()
                .candidate
                .unwrap()
                .display(),
            "Alt+Shift+K"
        );
        app.handle_key_event(
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(app.shortcut_capture.is_none());
        // Existing staged shortcut Ctrl+B preserved after Esc cancel
        assert_eq!(
            app.keybindings.display(BindableAction::AddTransaction),
            "Ctrl+B"
        );

        // 5. Save persists Ctrl+B across restart, and Ctrl+B opens Add Entry on Dashboard
        app.handle_action(UiAction::SaveAndCloseSettings, &mut database)
            .unwrap();
        let reopened = Database::open(&path).unwrap();
        let mut app2 = App::new(&reopened).unwrap();
        assert_eq!(
            app2.keybindings.display(BindableAction::AddTransaction),
            "Ctrl+B"
        );
        app2.screen = Screen::Dashboard;
        app2.handle_key(
            KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL),
            &mut database,
        )
        .unwrap();
        assert_eq!(app2.form_mode, Some(FormMode::Transaction));
    }

    #[test]
    fn transaction_fields_keep_the_requested_focus_order_and_lent_fields() {
        let directory = tempfile::tempdir().unwrap();
        let database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();

        app.open_transaction_form(TransactionKind::CashReceived);
        assert_eq!(app.form_field_focus(0), 0);
        assert_eq!(app.form_focus, app.form_field_focus(0));
        assert_eq!(app.form_field_focus(1), 2);
        assert_eq!(
            app.form_field_labels(),
            vec!["Amount", "Category", "Description", "Date"]
        );
        assert_eq!(app.form_value("Description"), Some("N/A"));

        app.open_transaction_form(TransactionKind::MoneyLent);
        assert_eq!(
            app.form_field_labels(),
            vec![
                "Amount",
                "Category",
                "Description",
                "Date",
                "Person Name",
                "Due Date"
            ]
        );
    }

    #[test]
    fn switching_transaction_type_dynamically_adds_and_removes_lent_fields() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();

        app.open_transaction_form(TransactionKind::CashReceived);
        app.set_form_value("Amount", "250.00");
        assert_eq!(app.form_field_labels().len(), 4);

        app.handle_action(UiAction::SelectTransactionKind(2), &mut database)
            .unwrap();
        assert_eq!(app.form_field_labels().len(), 6);
        assert_eq!(app.form_value("Amount"), Some("250.00"));
        assert!(app.form_field_labels().contains(&"Person Name"));
        assert!(app.form_field_labels().contains(&"Due Date"));

        app.handle_action(UiAction::SelectTransactionKind(1), &mut database)
            .unwrap();
        assert_eq!(app.form_field_labels().len(), 4);
        assert_eq!(app.form_value("Amount"), Some("250.00"));
        assert!(!app.form_field_labels().contains(&"Person Name"));
    }

    #[test]
    fn calendar_confirmation_sets_the_form_date() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();
        app.open_transaction_form(TransactionKind::CashReceived);
        app.calendar_date = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
        app.popup = Some(Popup::Calendar(CalendarTarget::TransactionDate));

        app.handle_action(UiAction::ConfirmCalendar, &mut database)
            .unwrap();

        assert_eq!(app.form_value("Date"), Some("2024-02-29"));
        assert!(app.popup.is_none());
    }

    #[test]
    fn calendar_keys_change_month_and_year() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();
        app.calendar_date = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        app.popup = Some(Popup::Calendar(CalendarTarget::Period));

        app.handle_key(
            KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(
            app.calendar_date,
            NaiveDate::from_ymd_opt(2024, 2, 29).unwrap()
        );

        app.handle_key(
            KeyEvent::new(KeyCode::Char(']'), KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.calendar_date.year(), 2025);
    }

    #[test]
    fn lending_requires_a_person_and_due_date_before_persistence() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();
        app.open_transaction_form(TransactionKind::MoneyLent);
        app.set_form_value("Amount", "10.00");

        app.handle_action(UiAction::SaveForm, &mut database)
            .unwrap();

        assert!(app.status.contains("due date"));
        assert!(database.list_loans().unwrap().is_empty());

        app.set_form_value("Due Date", "2026-12-31");

        app.handle_action(UiAction::SaveForm, &mut database)
            .unwrap();

        assert!(app.status.contains("person name"));
        assert!(database.list_loans().unwrap().is_empty());
    }

    #[test]
    fn transactions_sort_by_actual_date_and_toggle_order() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        for (day, desc) in [(5, "Early"), (18, "Late"), (12, "Mid")] {
            database
                .add_transaction(&NewTransaction {
                    kind: TransactionKind::CashReceived,
                    amount: Money(1_000),
                    date: NaiveDate::from_ymd_opt(2026, 6, day).unwrap(),
                    description: desc.into(),
                    category: String::new(),
                    person: None,
                    notes: String::new(),
                    loan_id: None,
                    due_date: None,
                })
                .unwrap();
        }
        let mut app = App::new(&database).unwrap();
        app.period = NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
        app.refresh(&database).unwrap();

        let desc_order: Vec<&str> = app
            .visible_transactions()
            .iter()
            .map(|r| r.description.as_str())
            .collect();
        assert_eq!(desc_order, vec!["Late", "Mid", "Early"]);

        app.handle_action(UiAction::ToggleSortOrder, &mut database)
            .unwrap();
        let asc_order: Vec<&str> = app
            .visible_transactions()
            .iter()
            .map(|r| r.description.as_str())
            .collect();
        assert_eq!(asc_order, vec!["Early", "Mid", "Late"]);
    }

    #[test]
    fn currency_change_persists_without_converting_stored_amounts() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("finance.sqlite3");
        let mut database = Database::open(&path).unwrap();
        let today = Local::now().date_naive();
        database
            .add_transaction(&NewTransaction {
                kind: TransactionKind::CashReceived,
                amount: Money(50_000),
                date: today,
                description: "Deposit".into(),
                category: String::new(),
                person: None,
                notes: String::new(),
                loan_id: None,
                due_date: None,
            })
            .unwrap();
        let mut app = App::new(&database).unwrap();
        app.handle_action(UiAction::SelectCurrency("INR".into()), &mut database)
            .unwrap();
        assert_eq!(app.currency, "INR");
        assert!(app.settings_dirty);
        assert!(app.status.contains("not exchange-rate converted"));

        // Cancel discards unsaved currency change
        app.handle_action(UiAction::CancelSettings, &mut database)
            .unwrap();
        assert_eq!(app.currency, "USD");
        assert!(!app.settings_dirty);

        // Select again and Save persists across database restarts
        app.handle_action(UiAction::SelectCurrency("INR".into()), &mut database)
            .unwrap();
        app.handle_action(UiAction::SaveSettings, &mut database)
            .unwrap();
        assert!(!app.settings_dirty);
        assert!(app.settings_status.contains("ALL CHANGES SAVED"));

        let reopened = Database::open(&path).unwrap();
        let app2 = App::new(&reopened).unwrap();
        assert_eq!(app2.currency, "INR");
        assert_eq!(app2.dashboard.incoming_cents, 50_000);
    }

    #[test]
    fn intelligent_auto_tab_advances_through_transaction_and_lent_workflows() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        database.add_category("Salary").unwrap();
        let mut app = App::new(&database).unwrap();

        // Standard workflow: Amount -> Type -> Category -> Description -> Date -> Save
        app.open_transaction_form(TransactionKind::CashReceived);
        assert_eq!(app.form_focus, 0); // Amount

        // Invalid empty amount must NOT advance
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_focus, 0);
        assert!(app.status.starts_with("Error:"));

        // Valid amount + Enter -> Type (focus 1)
        app.set_form_value("Amount", "1250.00");
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_focus, 1);

        // Select Type (Lent) -> auto-advances to Category (focus 2)
        app.handle_action(UiAction::SelectTransactionKind(2), &mut database)
            .unwrap();
        assert_eq!(app.form_focus, app.form_field_focus(1)); // Category

        // Select Category -> auto-advances to Description (focus 3)
        app.handle_action(
            UiAction::SelectCategory(Some("Salary".into())),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_focus, app.form_field_focus(2)); // Description

        // Enter on Description -> Date (focus 4)
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_focus, app.form_field_focus(3)); // Date

        // Enter on valid Date (Lent) -> Person Name (focus 5)
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_focus, app.form_field_focus(4)); // Person Name

        // Empty Person Name must NOT advance
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_focus, app.form_field_focus(4));

        // Filled Person Name + Enter -> Due Date (focus 6)
        app.set_form_value("Person Name", "Dev");
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_focus, app.form_field_focus(5)); // Due Date

        // Confirm Calendar on Due Date -> Save button
        app.popup = Some(Popup::Calendar(CalendarTarget::DueDate));
        app.calendar_date = NaiveDate::from_ymd_opt(2027, 2, 1).unwrap();
        app.handle_action(UiAction::ConfirmCalendar, &mut database)
            .unwrap();
        assert_eq!(app.form_focus, app.form_save_focus());

        // Enter on Save -> persists loan!
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(app.form_mode.is_none());
        assert_eq!(database.list_loans().unwrap().len(), 1);
    }

    #[test]
    fn tab_focus_activates_the_currently_rendered_button() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal
            .draw(|frame| crate::ui::draw(frame, &mut app))
            .unwrap();

        app.handle_key(
            KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();

        assert_eq!(app.screen, Screen::Dashboard);
    }

    #[test]
    fn filtered_transaction_actions_use_the_visible_row() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let today = Local::now().date_naive();
        for (kind, description) in [
            (TransactionKind::CashReceived, "income"),
            (TransactionKind::CashGiven, "expense"),
        ] {
            database
                .add_transaction(&NewTransaction {
                    kind,
                    amount: Money(1_000),
                    date: today,
                    description: description.into(),
                    category: String::new(),
                    person: None,
                    notes: String::new(),
                    loan_id: None,
                    due_date: None,
                })
                .unwrap();
        }
        let mut app = App::new(&database).unwrap();
        app.screen = Screen::Transactions;
        app.handle_action(
            UiAction::TransactionFilter(TransactionFilter::Outgoing),
            &mut database,
        )
        .unwrap();

        let visible = app.visible_transactions();
        assert_eq!(visible.len(), 1);
        assert_eq!(visible[0].kind, TransactionKind::CashGiven);
        let visible_id = visible[0].id;

        app.handle_action(UiAction::DeleteSelected, &mut database)
            .unwrap();
        assert_eq!(app.confirmation_id, Some(visible_id));
    }

    #[test]
    fn shortcut_save_button_persists_across_restarts_handles_swaps_and_cancel_reset() {
        use crossterm::event::{KeyEventKind, MouseButton, MouseEvent, MouseEventKind};

        let directory = tempfile::tempdir().unwrap();
        let db_path = directory.path().join("finance.sqlite3");
        let mut database = Database::open(&db_path).unwrap();
        let mut app = App::new(&database).unwrap();
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();

        // 1. Open Settings -> Keyboard Shortcuts -> select Add Entry -> Change Shortcut
        app.screen = Screen::Dashboard;
        app.handle_action(UiAction::OpenSettingsModal, &mut database)
            .unwrap();
        app.settings_section = SettingsSection::KeyboardShortcuts;
        let add_idx = BindableAction::ALL
            .iter()
            .position(|a| *a == BindableAction::AddTransaction)
            .unwrap();
        app.shortcut_selection = add_idx;
        app.handle_action(UiAction::StartRebind, &mut database)
            .unwrap();

        // 2. Press Ctrl+B WITHOUT a KeyEventKind::Release (simulates Windows PowerShell terminal),
        // then click the rendered [ Save ] button directly with the mouse!
        app.handle_key_event(
            KeyEvent::new_with_kind(
                KeyCode::Char('b'),
                KeyModifiers::CONTROL,
                KeyEventKind::Press,
            ),
            &mut database,
        )
        .unwrap();
        assert!(app.shortcut_capture.is_some());

        terminal
            .draw(|frame| crate::ui::draw(frame, &mut app))
            .unwrap();
        let save_hit = app
            .hitboxes
            .iter()
            .find(|h| h.action == UiAction::SaveSettings)
            .expect("Save button hitbox must exist in Settings > Keyboard Shortcuts")
            .area;
        app.handle_mouse(
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: save_hit.x + 2,
                row: save_hit.y,
                modifiers: KeyModifiers::NONE,
            },
            &mut database,
        )
        .unwrap();
        assert!(app.shortcut_capture.is_none());
        assert!(!app.settings_dirty);
        assert!(app.settings_status.contains("ALL CHANGES SAVED"));
        assert_eq!(
            app.keybindings.display(BindableAction::AddTransaction),
            "Ctrl+B"
        );

        // 3. Recording a conflicting shortcut + clicking Save MUST fail and NOT show ALL CHANGES SAVED
        app.shortcut_selection = add_idx;
        app.handle_action(UiAction::StartRebind, &mut database)
            .unwrap();
        app.handle_key_event(
            KeyEvent::new_with_kind(KeyCode::Char('d'), KeyModifiers::NONE, KeyEventKind::Press),
            &mut database,
        )
        .unwrap();
        app.handle_action(UiAction::SaveSettings, &mut database)
            .unwrap();
        assert!(app.settings_status.contains("FAILED TO SAVE SHORTCUTS"));
        assert!(!app.settings_status.contains("ALL CHANGES SAVED"));
        assert_eq!(
            app.keybindings.display(BindableAction::AddTransaction),
            "Ctrl+B"
        );
        app.shortcut_capture = None;

        // 4. Swap OpenDashboard (D) and OpenTransactions (T), then press Ctrl+Enter inside KeyboardShortcuts
        // Ctrl+Enter MUST save (not start rebinding!)
        app.keybindings
            .stage_set(
                BindableAction::OpenDashboard,
                KeyBinding::new(KeyCode::Char('z'), KeyModifiers::NONE),
            )
            .unwrap();
        app.keybindings
            .stage_set(
                BindableAction::OpenTransactions,
                KeyBinding::new(KeyCode::Char('d'), KeyModifiers::NONE),
            )
            .unwrap();
        app.keybindings
            .stage_set(
                BindableAction::OpenDashboard,
                KeyBinding::new(KeyCode::Char('t'), KeyModifiers::NONE),
            )
            .unwrap();
        app.mark_settings_dirty();
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL),
            &mut database,
        )
        .unwrap();
        assert!(app.shortcut_capture.is_none());
        assert!(!app.settings_dirty);
        assert!(app.settings_status.contains("ALL CHANGES SAVED"));

        // 5. Stage another change then Cancel -> must discard without overwriting persisted DB
        app.keybindings
            .stage_set(
                BindableAction::OpenReports,
                KeyBinding::new(KeyCode::Char('k'), KeyModifiers::NONE),
            )
            .unwrap();
        app.mark_settings_dirty();
        app.handle_action(UiAction::CancelSettings, &mut database)
            .unwrap();
        assert!(!app.settings_modal);
        assert_eq!(app.keybindings.display(BindableAction::OpenReports), "R");

        // 6. Reset restores defaults in UI without overwriting DB until Save is pressed
        app.handle_action(UiAction::OpenSettingsModal, &mut database)
            .unwrap();
        app.settings_section = SettingsSection::KeyboardShortcuts;
        app.handle_action(UiAction::ResetSettingsSection, &mut database)
            .unwrap();
        assert!(app.settings_dirty);
        assert_eq!(app.keybindings.display(BindableAction::AddTransaction), "A");
        // Discard reset -> previous saved bindings still intact
        app.handle_action(UiAction::CancelSettings, &mut database)
            .unwrap();

        // 7. Full application restart (new Database + new App) -> verify Ctrl+B and swapped D/T persist & work!
        drop(app);
        drop(database);
        let mut reopened_db = Database::open(&db_path).unwrap();
        let mut restarted = App::new(&reopened_db).unwrap();
        assert_eq!(
            restarted
                .keybindings
                .display(BindableAction::AddTransaction),
            "Ctrl+B"
        );
        assert_eq!(
            restarted.keybindings.display(BindableAction::OpenDashboard),
            "T"
        );
        assert_eq!(
            restarted
                .keybindings
                .display(BindableAction::OpenTransactions),
            "D"
        );
        // Verify runtime shortcut manager executes the saved Ctrl+B and swapped D bindings!
        restarted.screen = Screen::Dashboard;
        restarted
            .handle_key(
                KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
                &mut reopened_db,
            )
            .unwrap();
        assert_eq!(restarted.screen, Screen::Transactions);
        restarted
            .handle_key(
                KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL),
                &mut reopened_db,
            )
            .unwrap();
        assert_eq!(restarted.form_mode, Some(FormMode::Transaction));
    }

    #[test]
    fn contextual_arrow_navigation_modal_isolation_cursor_and_config_recovery() {
        use crossterm::event::KeyEventKind;

        let directory = tempfile::tempdir().unwrap();
        let db_path = directory.path().join("finance.sqlite3");
        let mut database = Database::open(&db_path).unwrap();

        // Corrupt persisted preferences must safely recover to valid defaults without panicking
        database.set_setting("currency", "INVALID_COIN").unwrap();
        database.set_setting("date_format", "%Q").unwrap();
        database.set_setting("scroll_step", "999").unwrap();
        database.set_setting("theme_preset", "nonexistent").unwrap();

        let mut app = App::new(&database).unwrap();
        assert_eq!(app.currency, "USD");
        assert_eq!(app.date_format, "%Y-%m-%d");
        assert_eq!(app.scroll_step, 5);
        assert_eq!(app.theme.preset, ThemePreset::MidnightBlue);

        // 1. Homepage Up/Down wraps cleanly & clears stale mouse focus
        app.keyboard_focus = Some(2);
        app.handle_key(
            KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.selection, 1);
        assert!(app.keyboard_focus.is_none());
        app.handle_key(
            KeyEvent::new(KeyCode::Up, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.selection, 0);
        app.handle_key(
            KeyEvent::new(KeyCode::Up, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.selection, 2); // wraps to Quit

        // 2. Dashboard Left/Right switches Incoming <-> Outgoing; Shift+Left/Right shifts month
        app.screen = Screen::Dashboard;
        let orig_period = app.period;
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.dashboard_pane, DashboardPane::Outgoing);
        app.handle_key(
            KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.dashboard_pane, DashboardPane::Incoming);
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT),
            &mut database,
        )
        .unwrap();
        assert_ne!(app.period, orig_period);
        app.handle_key(
            KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.period, orig_period);

        // 3. Secondary pages Left/Right cycles contextual horizontal tabs
        app.screen = Screen::Debtors;
        assert_eq!(app.debt_filter, DebtFilter::Outstanding);
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.debt_filter, DebtFilter::Overdue);
        app.handle_key(
            KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.debt_filter, DebtFilter::Outstanding);

        app.screen = Screen::Contributions;
        assert_eq!(app.contribution_filter, ContributionFilter::ThisPeriod);
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.contribution_filter, ContributionFilter::Personal);

        app.screen = Screen::Reports;
        assert_eq!(app.report_view, ReportView::Monthly);
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.report_view, ReportView::Annual);

        // 4. Settings Modal: strict isolation (global 'q', 'a', '1' NEVER leak) + arrow navigation
        app.screen = Screen::Dashboard;
        app.handle_action(UiAction::OpenSettingsModal, &mut database)
            .unwrap();
        // Pressing 'q' while Settings modal is open MUST NOT quit!
        let quit = app
            .handle_key(
                KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
                &mut database,
            )
            .unwrap();
        assert!(!quit);
        assert!(app.settings_modal);
        // Pressing 'a' MUST NOT open Add Entry behind Settings!
        app.handle_key(
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(app.form_mode.is_none());

        // Arrow down to Appearance, Right into content, Right to Midnight Purple!
        app.settings_section = SettingsSection::Appearance;
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(app.settings_focus_content);
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.theme.preset, ThemePreset::MidnightPurple);
        assert!(app.settings_dirty);

        // 5. Unsaved Changes dialog: Right/Left navigates Save -> Discard -> Cancel, Enter activates focused!
        app.handle_key(
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(app.settings_discard_confirm);
        assert_eq!(app.discard_confirm_selection, 0); // Save
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.discard_confirm_selection, 1); // Discard
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.discard_confirm_selection, 2); // Cancel
        // Enter on Cancel returns to Settings without discarding
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(!app.settings_discard_confirm);
        assert!(app.settings_modal);
        assert_eq!(app.theme.preset, ThemePreset::MidnightPurple);

        // Esc again -> Enter on Save (0) saves & closes modal!
        app.handle_key(
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.discard_confirm_selection, 0);
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(!app.settings_modal);
        assert_eq!(database.setting("theme_preset").unwrap(), "midnight_purple");

        // 6. Form text cursor editing (Left/Right/Home/End/Backspace/Delete + multi-byte UTF-8)
        app.open_transaction_form(TransactionKind::CashReceived);
        app.focus_form_label("Description");
        for ch in ['c', 'a', 'f', 'é'] {
            app.handle_key(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut database,
            )
            .unwrap();
        }
        assert_eq!(app.form_value("Description"), Some("café"));
        app.handle_key(
            KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        app.handle_key(
            KeyEvent::new(KeyCode::Char('X'), KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_value("Description"), Some("cafXé"));
        app.handle_key(
            KeyEvent::new(KeyCode::Home, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        app.handle_key(
            KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_value("Description"), Some("afXé"));
        // Control chars rejected safely
        app.handle_key(
            KeyEvent::new(KeyCode::Char('\x1b'), KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_value("Description"), Some("afXé"));
        // Repeat key event allowed for Backspace, blocked for Quit!
        app.handle_key(
            KeyEvent::new(KeyCode::End, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        app.handle_key_event(
            KeyEvent::new_with_kind(KeyCode::Backspace, KeyModifiers::NONE, KeyEventKind::Repeat),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_value("Description"), Some("afX"));
        // Left/Right on Save/Cancel switches cleanly
        app.form_focus = app.form_save_focus();
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_focus, app.form_save_focus() + 1);
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(app.form_mode.is_none());

        // 7. Tools modal arrow navigation (Menu + MonthEndReview footer buttons)
        app.handle_action(UiAction::OpenToolsModal, &mut database)
            .unwrap();
        app.handle_key(
            KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.tools_selection, 1);
        app.handle_key(
            KeyEvent::new(KeyCode::Up, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.tools_selection, 0);
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.tools_view, Some(ToolView::MonthEndReview));
        // Arrow right twice to Back (index 2) and Enter -> returns to Menu
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        app.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.tool_footer_selection, 2);
        app.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert_eq!(app.tools_view, Some(ToolView::Menu));
    }

    #[test]
    fn history_editing_updates_in_place_recalculates_and_respects_locked_periods() {
        let dir = tempfile::tempdir().unwrap();
        let mut database = Database::open(dir.path().join("finance.sqlite3")).unwrap();
        let dec10 = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let dec12 = NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
        let jan05 = NaiveDate::from_ymd_opt(2027, 1, 5).unwrap();

        let rec_id = database
            .add_transaction(&NewTransaction {
                kind: TransactionKind::CashReceived,
                amount: Money(100_000),
                date: dec10,
                description: "Initial Salary".into(),
                category: "Salary".into(),
                person: None,
                notes: String::new(),
                loan_id: None,
                due_date: None,
            })
            .unwrap();
        let paid_id = database
            .add_transaction(&NewTransaction {
                kind: TransactionKind::CashGiven,
                amount: Money(25_000),
                date: dec12,
                description: "Groceries".into(),
                category: "Food".into(),
                person: None,
                notes: String::new(),
                loan_id: None,
                due_date: None,
            })
            .unwrap();

        let mut app = App::new(&database).unwrap();
        app.period = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        app.refresh(&database).unwrap();
        app.handle_action(UiAction::Navigate(Screen::Transactions), &mut database)
            .unwrap();

        // 1. Edit Received transaction (description & amount) -> updates in place, no duplicate
        let visible = app.visible_transactions();
        let rec_row = visible.iter().position(|r| r.id == rec_id).unwrap();
        app.selection = rec_row;
        app.handle_action(UiAction::EditSelected, &mut database)
            .unwrap();
        assert!(app.is_editing_transaction());
        assert!(app.transaction_type_selectable());
        assert_eq!(app.form_value("Amount"), Some("1000.00"));
        assert_eq!(app.form_value("Description"), Some("Initial Salary"));
        app.set_form_value("Amount", "1250.50");
        app.set_form_value("Description", "Updated Salary");
        app.handle_action(UiAction::SaveForm, &mut database)
            .unwrap();

        assert!(app.form_mode.is_none());
        assert_eq!(app.transactions.len(), 2, "must not duplicate transaction");
        assert_eq!(app.dashboard.incoming_cents, 125_050);
        assert_eq!(app.dashboard.outgoing_cents, 25_000);
        assert_eq!(app.dashboard.net_cents, 100_050);
        assert_eq!(app.report.cash_received, 125_050);
        let updated_rec = app.transactions.iter().find(|r| r.id == rec_id).unwrap();
        assert_eq!(updated_rec.description, "Updated Salary");
        assert_eq!(updated_rec.amount.0, 125_050);

        // 2. Edit Paid transaction (amount + switch Paid -> Received) -> totals recalculate
        let paid_row = app
            .visible_transactions()
            .iter()
            .position(|r| r.id == paid_id)
            .unwrap();
        app.selection = paid_row;
        app.handle_action(UiAction::EditSelected, &mut database)
            .unwrap();
        app.set_form_value("Amount", "300.00");
        app.handle_action(UiAction::SelectTransactionKind(0), &mut database)
            .unwrap();
        assert!(
            app.is_editing_transaction(),
            "changing type during edit must preserve editing_transaction_id"
        );
        app.handle_action(UiAction::SaveForm, &mut database)
            .unwrap();
        assert_eq!(app.transactions.len(), 2);
        assert_eq!(app.dashboard.incoming_cents, 155_050);
        assert_eq!(app.dashboard.outgoing_cents, 0);

        // Switch back to Paid and move date to January 2027
        let paid_row = app
            .visible_transactions()
            .iter()
            .position(|r| r.id == paid_id)
            .unwrap();
        app.selection = paid_row;
        app.handle_action(UiAction::EditSelected, &mut database)
            .unwrap();
        app.handle_action(UiAction::SelectTransactionKind(1), &mut database)
            .unwrap();
        app.set_form_value("Date", "2027-01-05");
        app.handle_action(UiAction::SaveForm, &mut database)
            .unwrap();
        // Now app moved to Jan 2027 and shows the moved paid entry
        assert_eq!(app.period, NaiveDate::from_ymd_opt(2027, 1, 1).unwrap());
        assert_eq!(app.dashboard.outgoing_cents, 30_000);
        assert_eq!(app.transactions.len(), 1);
        assert_eq!(app.transactions[0].id, paid_id);
        assert_eq!(app.transactions[0].date, jan05);
        // December 2026 now has only the updated Received entry
        let dec_report = database.monthly_report(2026, 12).unwrap();
        assert_eq!(dec_report.cash_received, 125_050);
        assert_eq!(dec_report.expenses, 0);

        // 3. Cancel an edit -> no data changes
        app.selection = 0;
        app.handle_action(UiAction::EditSelected, &mut database)
            .unwrap();
        app.set_form_value("Amount", "9999.99");
        app.set_form_value("Description", "Should Discard");
        app.handle_action(UiAction::CancelForm, &mut database)
            .unwrap();
        assert!(app.form_mode.is_none());
        assert!(!app.is_editing_transaction());
        assert_eq!(app.dashboard.outgoing_cents, 30_000);
        assert_eq!(app.transactions[0].description, "Groceries");

        // 4. Failed validation keeps dialog open and preserves DB record
        app.handle_action(UiAction::EditSelected, &mut database)
            .unwrap();
        app.set_form_value("Amount", "-50");
        app.handle_action(UiAction::SaveForm, &mut database)
            .unwrap();
        assert_eq!(app.form_mode, Some(FormMode::Transaction));
        assert!(app.status.starts_with("Error:"));
        app.handle_action(UiAction::CancelForm, &mut database)
            .unwrap();
        assert_eq!(app.dashboard.outgoing_cents, 30_000);

        // 5. Finalised/locked accounting period rejects edits transactionally and preserves original record
        database
            .toggle_period_lock(2027, 1, "Month closed")
            .unwrap();
        app.refresh(&database).unwrap();
        app.handle_action(UiAction::EditSelected, &mut database)
            .unwrap();
        app.set_form_value("Amount", "500.00");
        app.handle_action(UiAction::SaveForm, &mut database)
            .unwrap();
        assert_eq!(
            app.form_mode,
            Some(FormMode::Transaction),
            "dialog must stay open on locked period save error"
        );
        assert!(app.status.contains("locked"));
        app.handle_action(UiAction::CancelForm, &mut database)
            .unwrap();
        app.refresh(&database).unwrap();
        assert_eq!(
            app.dashboard.outgoing_cents, 30_000,
            "failed save in locked period must retain original record"
        );
    }

    #[test]
    fn quiet_updater_never_pops_up_and_handles_offline_failures_safely() {
        let dir = tempfile::tempdir().unwrap();
        let mut database = Database::open(dir.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();

        let rel = updater::ReleaseInfo {
            version: "0.3.0".into(),
            tag_name: "v0.3.0".into(),
            title: "FinTrack-Rustpy v0.3.0".into(),
            published_date: Some("2027-01-15".into()),
            notes_summary: "Performance and accounting enhancements".into(),
            html_url: "https://github.com/Java-Mx/fintrack-rustpy/releases/tag/v0.3.0".into(),
            asset: Some(updater::SelectedAsset {
                name: "FinTrack-v0.3.0-Windows-x64-Setup.exe".into(),
                download_url: "https://github.com/Java-Mx/fintrack-rustpy/releases/download/v0.3.0/FinTrack-v0.3.0-Windows-x64-Setup.exe".into(),
                size: 2_500_000,
                kind: updater::AssetInstallKind::WindowsInstallerExe,
            }),
            checksum_asset: None,
            has_signature_asset: false,
        };

        // Quiet background discovery must NOT open any modal/popup or interrupt status bar
        app.apply_update_event(UpdateEvent::CheckCompleted(Ok(
            UpdateCheckOutcome::UpdateAvailable {
                release: Box::new(rel),
            },
        )));
        assert!(app.updater.indicator_unread);
        assert!(app.updater.has_available_update());
        assert!(!app.settings_modal);
        assert!(app.popup.is_none());
        assert!(app.form_mode.is_none());
        assert!(app.status.is_empty());

        // Viewing Settings -> Updates clears the unread indicator
        app.handle_action(UiAction::OpenSettingsModal, &mut database)
            .unwrap();
        app.handle_action(
            UiAction::SelectSettingsSection(SettingsSection::Updates),
            &mut database,
        )
        .unwrap();
        assert!(!app.updater.indicator_unread);

        // Requesting install requires explicit confirmation and can be cancelled
        app.handle_action(UiAction::RequestInstallUpdate, &mut database)
            .unwrap();
        assert!(matches!(app.updater.phase, UpdatePhase::ConfirmingInstall));
        app.handle_action(UiAction::CancelInstallUpdate, &mut database)
            .unwrap();
        assert!(matches!(app.updater.phase, UpdatePhase::Available));

        // Offline / network error must NOT break normal finance operations
        app.apply_update_event(UpdateEvent::CheckCompleted(Err(UpdateError::new(
            UpdateErrorKind::Offline,
            "No internet connection",
            None,
        ))));
        assert!(matches!(app.updater.phase, UpdatePhase::Error(_)));
        app.handle_action(UiAction::CancelSettings, &mut database)
            .unwrap();
        app.handle_action(UiAction::Navigate(Screen::Dashboard), &mut database)
            .unwrap();
        assert_eq!(app.screen, Screen::Dashboard);
    }
}
