use std::collections::HashMap;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    app::{Screen, UiAction},
    db::{Database, DbError},
    models::TransactionKind,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BindableAction {
    OpenDashboard,
    OpenTransactions,
    OpenContributions,
    OpenDebtors,
    OpenReports,
    OpenTools,
    OpenSettings,
    OpenHome,
    AddTransaction,
    PrevMonth,
    NextMonth,
    PrevYear,
    NextYear,
    SearchTransactions,
    ToggleSort,
    ToggleHistory,
    EditSelected,
    DeleteSelected,
    AddContribution,
    SettleContribution,
    AddDebtor,
    RecordBorrowing,
    RecordRepayment,
    Quit,
}

impl BindableAction {
    pub const ALL: [Self; 24] = [
        Self::OpenDashboard,
        Self::OpenTransactions,
        Self::OpenContributions,
        Self::OpenDebtors,
        Self::OpenReports,
        Self::OpenTools,
        Self::OpenSettings,
        Self::OpenHome,
        Self::AddTransaction,
        Self::PrevMonth,
        Self::NextMonth,
        Self::PrevYear,
        Self::NextYear,
        Self::SearchTransactions,
        Self::ToggleSort,
        Self::ToggleHistory,
        Self::EditSelected,
        Self::DeleteSelected,
        Self::AddContribution,
        Self::SettleContribution,
        Self::AddDebtor,
        Self::RecordBorrowing,
        Self::RecordRepayment,
        Self::Quit,
    ];

    pub fn db_key(self) -> &'static str {
        match self {
            Self::OpenDashboard => "keybind.open_dashboard",
            Self::OpenTransactions => "keybind.open_transactions",
            Self::OpenContributions => "keybind.open_contributions",
            Self::OpenDebtors => "keybind.open_debtors",
            Self::OpenReports => "keybind.open_reports",
            Self::OpenTools => "keybind.open_tools",
            Self::OpenSettings => "keybind.open_settings",
            Self::OpenHome => "keybind.open_home",
            Self::AddTransaction => "keybind.add_transaction",
            Self::PrevMonth => "keybind.prev_month",
            Self::NextMonth => "keybind.next_month",
            Self::PrevYear => "keybind.prev_year",
            Self::NextYear => "keybind.next_year",
            Self::SearchTransactions => "keybind.search_transactions",
            Self::ToggleSort => "keybind.toggle_sort",
            Self::ToggleHistory => "keybind.toggle_history",
            Self::EditSelected => "keybind.edit_selected",
            Self::DeleteSelected => "keybind.delete_selected",
            Self::AddContribution => "keybind.add_contribution",
            Self::SettleContribution => "keybind.settle_contribution",
            Self::AddDebtor => "keybind.add_debtor",
            Self::RecordBorrowing => "keybind.record_borrowing",
            Self::RecordRepayment => "keybind.record_repayment",
            Self::Quit => "keybind.quit",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OpenDashboard => "Open Dashboard",
            Self::OpenTransactions => "Open Transactions",
            Self::OpenContributions => "Open Contributions",
            Self::OpenDebtors => "Open Debtors",
            Self::OpenReports => "Open Reports",
            Self::OpenTools => "Open Tools",
            Self::OpenSettings => "Open Settings",
            Self::OpenHome => "Open Homepage",
            Self::AddTransaction => "Add Entry",
            Self::PrevMonth => "Previous Month",
            Self::NextMonth => "Next Month",
            Self::PrevYear => "Previous Year",
            Self::NextYear => "Next Year",
            Self::SearchTransactions => "Search Transactions",
            Self::ToggleSort => "Toggle Date Sort",
            Self::ToggleHistory => "Toggle All History",
            Self::EditSelected => "Edit Transaction",
            Self::DeleteSelected => "Delete Transaction",
            Self::AddContribution => "Add Contribution",
            Self::SettleContribution => "Settle Contribution",
            Self::AddDebtor => "Add Debtor (Lent)",
            Self::RecordBorrowing => "Record Borrowing",
            Self::RecordRepayment => "Record Repayment",
            Self::Quit => "Quit Application",
        }
    }

    pub fn default_binding(self) -> KeyBinding {
        let ch = |c: char| KeyBinding::new(KeyCode::Char(c), KeyModifiers::NONE);
        match self {
            Self::OpenDashboard => ch('d'),
            Self::OpenTransactions => ch('t'),
            Self::OpenContributions => ch('c'),
            Self::OpenDebtors => ch('b'),
            Self::OpenReports => ch('r'),
            Self::OpenTools => ch('m'),
            Self::OpenSettings => ch('s'),
            Self::OpenHome => ch('h'),
            Self::AddTransaction => ch('a'),
            Self::PrevMonth => ch('['),
            Self::NextMonth => ch(']'),
            Self::PrevYear => ch('{'),
            Self::NextYear => ch('}'),
            Self::SearchTransactions => ch('/'),
            Self::ToggleSort => ch('o'),
            Self::ToggleHistory => ch('y'),
            Self::EditSelected => ch('e'),
            Self::DeleteSelected => ch('x'),
            Self::AddContribution => ch('n'),
            Self::SettleContribution => ch('u'),
            Self::AddDebtor => ch('l'),
            Self::RecordBorrowing => ch('w'),
            Self::RecordRepayment => ch('p'),
            Self::Quit => ch('q'),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyBinding {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl KeyBinding {
    pub fn new(code: KeyCode, modifiers: KeyModifiers) -> Self {
        let (norm_code, norm_mods) = normalize_key(code, modifiers);
        Self {
            code: norm_code,
            modifiers: norm_mods,
        }
    }

    pub fn from_event(event: KeyEvent) -> Option<Self> {
        let valid = matches!(
            event.code,
            KeyCode::Char(_) | KeyCode::F(_) | KeyCode::Backspace | KeyCode::Delete
        );
        if !valid {
            return None;
        }
        Some(Self::new(event.code, event.modifiers))
    }

    pub fn display(self) -> String {
        let mut parts = Vec::new();
        if self.modifiers.contains(KeyModifiers::CONTROL) {
            parts.push("Ctrl".to_string());
        }
        if self.modifiers.contains(KeyModifiers::ALT) {
            parts.push("Alt".to_string());
        }
        if self.modifiers.contains(KeyModifiers::SHIFT) {
            parts.push("Shift".to_string());
        }
        let key_str = match self.code {
            KeyCode::Char(' ') => "Space".to_string(),
            KeyCode::Char(c) if c.is_ascii_lowercase() => c.to_ascii_uppercase().to_string(),
            KeyCode::Char(c) => c.to_string(),
            KeyCode::F(n) => format!("F{n}"),
            KeyCode::Backspace => "Bksp".to_string(),
            KeyCode::Delete => "Del".to_string(),
            _ => "?".to_string(),
        };
        parts.push(key_str);
        parts.join("+")
    }

    pub fn serialize(self) -> String {
        let mut prefix = String::new();
        if self.modifiers.contains(KeyModifiers::CONTROL) {
            prefix.push_str("C-");
        }
        if self.modifiers.contains(KeyModifiers::ALT) {
            prefix.push_str("A-");
        }
        if self.modifiers.contains(KeyModifiers::SHIFT) {
            prefix.push_str("S-");
        }
        match self.code {
            KeyCode::Char(c) => format!("{prefix}char:{c}"),
            KeyCode::F(n) => format!("{prefix}f:{n}"),
            KeyCode::Backspace => format!("{prefix}bksp"),
            KeyCode::Delete => format!("{prefix}del"),
            _ => String::new(),
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let mut rest = raw.trim();
        let mut mods = KeyModifiers::NONE;
        loop {
            if let Some(after) = rest.strip_prefix("C-") {
                mods |= KeyModifiers::CONTROL;
                rest = after;
            } else if let Some(after) = rest.strip_prefix("A-") {
                mods |= KeyModifiers::ALT;
                rest = after;
            } else if let Some(after) = rest.strip_prefix("S-") {
                mods |= KeyModifiers::SHIFT;
                rest = after;
            } else {
                break;
            }
        }
        let code = if let Some(c) = rest.strip_prefix("char:") {
            KeyCode::Char(c.chars().next()?)
        } else if let Some(f) = rest.strip_prefix("f:") {
            KeyCode::F(f.parse().ok()?)
        } else if rest == "bksp" {
            KeyCode::Backspace
        } else if rest == "del" {
            KeyCode::Delete
        } else {
            return None;
        };
        Some(Self::new(code, mods))
    }

    pub fn matches(self, event: KeyEvent) -> bool {
        let (code, mods) = normalize_key(event.code, event.modifiers);
        self.code == code && self.modifiers == mods
    }
}

fn normalize_key(code: KeyCode, modifiers: KeyModifiers) -> (KeyCode, KeyModifiers) {
    let mut mods = modifiers & (KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT);
    match code {
        KeyCode::Char(c) if c.is_ascii_alphabetic() => {
            if !mods.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) {
                mods.remove(KeyModifiers::SHIFT);
            }
            (KeyCode::Char(c.to_ascii_lowercase()), mods)
        }
        KeyCode::Char(c) => {
            if !mods.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) {
                mods.remove(KeyModifiers::SHIFT);
            }
            (KeyCode::Char(c), mods)
        }
        other => (other, mods),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyBindings {
    bindings: HashMap<BindableAction, KeyBinding>,
}

impl Default for KeyBindings {
    fn default() -> Self {
        let mut bindings = HashMap::new();
        for action in BindableAction::ALL {
            bindings.insert(action, action.default_binding());
        }
        Self { bindings }
    }
}

impl KeyBindings {
    /// Loads persisted shortcuts cleanly in two phases so swapped or chained rebindings
    /// (e.g. swapping D <-> T) never conflict with stale defaults during load.
    pub fn load(database: &Database) -> Self {
        let mut loaded = HashMap::new();
        for action in BindableAction::ALL {
            let parsed = database
                .setting(action.db_key())
                .ok()
                .and_then(|raw| KeyBinding::parse(&raw));
            loaded.insert(action, parsed.unwrap_or_else(|| action.default_binding()));
        }

        // Verify uniqueness across the complete loaded table; only fall back if corrupted storage
        // contains genuine duplicate bindings.
        let candidate = Self { bindings: loaded };
        if candidate.validate_all().is_ok() {
            return candidate;
        }

        let mut safe = Self::default();
        let mut seen = std::collections::HashSet::new();
        for action in BindableAction::ALL {
            let binding = candidate.get(action);
            if seen.insert(binding) {
                safe.bindings.insert(action, binding);
            }
        }
        safe
    }

    pub fn validate_all(&self) -> Result<(), String> {
        let mut seen: HashMap<KeyBinding, BindableAction> = HashMap::new();
        for action in BindableAction::ALL {
            let binding = self.get(action);
            if let Some(other) = seen.insert(binding, action) {
                return Err(format!(
                    "Duplicate shortcut {}: bound to both '{}' and '{}'",
                    binding.display(),
                    other.label(),
                    action.label()
                ));
            }
        }
        Ok(())
    }

    pub fn get(&self, action: BindableAction) -> KeyBinding {
        self.bindings
            .get(&action)
            .copied()
            .unwrap_or_else(|| action.default_binding())
    }

    pub fn display(&self, action: BindableAction) -> String {
        self.get(action).display()
    }

    pub fn find_conflict(
        &self,
        target: BindableAction,
        candidate: KeyBinding,
    ) -> Option<BindableAction> {
        BindableAction::ALL
            .into_iter()
            .find(|&action| action != target && self.get(action) == candidate)
    }

    /// Stages a shortcut change in memory without writing to SQLite until Save.
    pub fn stage_set(&mut self, action: BindableAction, binding: KeyBinding) -> Result<(), String> {
        if let Some(conflict) = self.find_conflict(action, binding) {
            return Err(format!(
                "SHORTCUT ALREADY IN USE: '{}' is bound to '{}'",
                binding.display(),
                conflict.label()
            ));
        }
        self.bindings.insert(action, binding);
        Ok(())
    }

    pub fn stage_reset_one(&mut self, action: BindableAction) -> Result<(), String> {
        let default = action.default_binding();
        self.stage_set(action, default)
    }

    pub fn stage_reset_all(&mut self) {
        for action in BindableAction::ALL {
            self.bindings.insert(action, action.default_binding());
        }
    }

    pub fn save_all(&self, database: &mut Database) -> Result<(), DbError> {
        let pairs: Vec<(&'static str, String)> = BindableAction::ALL
            .into_iter()
            .map(|action| (action.db_key(), self.get(action).serialize()))
            .collect();
        let refs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (*k, v.as_str())).collect();
        database.set_settings_batch(&refs)
    }

    #[cfg(test)]
    pub fn set(
        &mut self,
        action: BindableAction,
        binding: KeyBinding,
        database: &mut Database,
    ) -> Result<(), String> {
        self.stage_set(action, binding)?;
        database
            .set_setting(action.db_key(), &binding.serialize())
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Resolves a key event to a `BindableAction` if it matches any configured binding.
    pub fn resolve(&self, event: KeyEvent) -> Option<BindableAction> {
        BindableAction::ALL
            .into_iter()
            .find(|&action| self.get(action).matches(event))
    }

    /// Returns the configured shortcut string for a given `UiAction` so buttons can
    /// automatically display live shortcut hints on hover without hardcoding.
    pub fn shortcut_for_ui_action(&self, action: &UiAction) -> Option<String> {
        let mapped = match action {
            UiAction::Navigate(Screen::Dashboard) | UiAction::HomeSelect(0) => {
                Some(BindableAction::OpenDashboard)
            }
            UiAction::Navigate(Screen::Transactions) => Some(BindableAction::OpenTransactions),
            UiAction::Navigate(Screen::Contributions) => Some(BindableAction::OpenContributions),
            UiAction::Navigate(Screen::Debtors) => Some(BindableAction::OpenDebtors),
            UiAction::Navigate(Screen::Reports) => Some(BindableAction::OpenReports),
            UiAction::OpenToolsModal => Some(BindableAction::OpenTools),
            UiAction::Navigate(Screen::Settings)
            | UiAction::OpenSettingsModal
            | UiAction::HomeSelect(1) => Some(BindableAction::OpenSettings),
            UiAction::Navigate(Screen::Home) => Some(BindableAction::OpenHome),
            UiAction::Quit | UiAction::HomeSelect(2) => Some(BindableAction::Quit),
            UiAction::AddTransaction(TransactionKind::CashReceived) => {
                Some(BindableAction::AddTransaction)
            }
            UiAction::AddTransaction(TransactionKind::MoneyLent) => Some(BindableAction::AddDebtor),
            UiAction::AddTransaction(TransactionKind::MoneyBorrowed) => {
                Some(BindableAction::RecordBorrowing)
            }
            UiAction::ChangeMonth(-1) => Some(BindableAction::PrevMonth),
            UiAction::ChangeMonth(1) => Some(BindableAction::NextMonth),
            UiAction::ChangeYear(-1) => Some(BindableAction::PrevYear),
            UiAction::ChangeYear(1) => Some(BindableAction::NextYear),
            UiAction::Search => Some(BindableAction::SearchTransactions),
            UiAction::ToggleSortOrder => Some(BindableAction::ToggleSort),
            UiAction::ToggleTransactionHistory => Some(BindableAction::ToggleHistory),
            UiAction::EditSelected => Some(BindableAction::EditSelected),
            UiAction::DeleteSelected => Some(BindableAction::DeleteSelected),
            UiAction::AddContribution => Some(BindableAction::AddContribution),
            UiAction::SettleContribution => Some(BindableAction::SettleContribution),
            UiAction::RepaySelected => Some(BindableAction::RecordRepayment),
            UiAction::SaveForm | UiAction::SaveSettings => return Some("Ctrl+Enter".into()),
            UiAction::CancelForm
            | UiAction::CancelSettings
            | UiAction::CancelPopup
            | UiAction::CancelDelete
            | UiAction::NavigateBack => {
                return Some("Esc".into());
            }
            _ => None,
        };
        mapped.map(|a| self.display(a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_have_no_conflicts_and_persist_rebindings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("finance.sqlite3");
        let mut db = Database::open(&path).unwrap();
        let mut kb = KeyBindings::load(&db);

        // Verify all defaults are conflict-free
        for action in BindableAction::ALL {
            assert!(kb.find_conflict(action, kb.get(action)).is_none());
        }

        // Conflict rejection
        let err = kb.set(
            BindableAction::AddTransaction,
            kb.get(BindableAction::OpenDashboard),
            &mut db,
        );
        assert!(err.is_err());

        // Valid rebinding persists across reloads
        let custom = KeyBinding::new(KeyCode::Char('g'), KeyModifiers::NONE);
        kb.set(BindableAction::AddTransaction, custom, &mut db)
            .unwrap();
        assert_eq!(kb.display(BindableAction::AddTransaction), "G");

        let reloaded = KeyBindings::load(&db);
        assert_eq!(reloaded.display(BindableAction::AddTransaction), "G");
        assert_eq!(
            reloaded
                .shortcut_for_ui_action(&UiAction::AddTransaction(TransactionKind::CashReceived)),
            Some("G".into())
        );

        // Reset restores default
        let mut kb2 = reloaded;
        kb2.stage_reset_one(BindableAction::AddTransaction).unwrap();
        kb2.save_all(&mut db).unwrap();
        assert_eq!(kb2.display(BindableAction::AddTransaction), "A");

        // Swapped / chained rebindings must survive save_all + load across restarts
        let mut kb3 = KeyBindings::load(&db);
        kb3.stage_set(
            BindableAction::OpenDashboard,
            KeyBinding::new(KeyCode::Char('z'), KeyModifiers::NONE),
        )
        .unwrap();
        kb3.stage_set(
            BindableAction::OpenTransactions,
            KeyBinding::new(KeyCode::Char('d'), KeyModifiers::NONE),
        )
        .unwrap();
        kb3.stage_set(
            BindableAction::OpenDashboard,
            KeyBinding::new(KeyCode::Char('t'), KeyModifiers::NONE),
        )
        .unwrap();
        assert!(kb3.validate_all().is_ok());
        kb3.save_all(&mut db).unwrap();

        let after_restart = KeyBindings::load(&db);
        assert_eq!(after_restart.display(BindableAction::OpenDashboard), "T");
        assert_eq!(after_restart.display(BindableAction::OpenTransactions), "D");
    }
}
