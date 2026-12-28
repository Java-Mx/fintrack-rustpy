pub mod calendar;
pub mod components;
pub mod dashboard;
pub mod dialogs;
pub mod home;
pub mod icons;
pub mod logo;
pub mod screens;
pub mod settings;
pub mod theme;
pub mod tools;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    widgets::Block,
};

use crate::app::{App, Popup, Screen};

use self::{
    components::{draw_hover_tooltip, draw_notification_bar, draw_utility_bar},
    theme::{NAV_STRIP_HEIGHT, SPACE_UTILITY_GAP},
};

pub fn draw(frame: &mut Frame<'_>, app: &mut App) {
    app.hitboxes.clear();
    app.dropdown_anchor = None;
    app.popup_area = Rect::default();
    app.hovered_tooltip = None;

    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::default().bg(app.theme.bg_main)),
        area,
    );

    if app.screen == Screen::Home {
        home::draw(frame, app, area);
    } else {
        // Strict clean vertical structure across every workspace screen:
        //   0: Single compact Utility Bar (Home left | Month/Calendar centered | Time right) + hairline
        //   1: Clear vertical spacing separating utility bar from panels
        //   2: Screen content
        //   3: Minimal quiet status line
        let gap = if area.height >= 20 {
            SPACE_UTILITY_GAP
        } else {
            0
        };
        let status_h = if area.height >= 22 { 2 } else { 1 };
        let root = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(NAV_STRIP_HEIGHT),
                Constraint::Length(gap),
                Constraint::Min(6),
                Constraint::Length(status_h),
            ])
            .split(area);

        draw_utility_bar(frame, app, root[0]);

        let content = Rect::new(
            root[2].x.saturating_add(1),
            root[2].y,
            root[2].width.saturating_sub(2),
            root[2].height,
        );

        match app.screen {
            Screen::Home => unreachable!(),
            Screen::Dashboard => dashboard::draw(frame, app, content),
            Screen::Transactions => screens::draw_transactions(frame, app, content),
            Screen::Contributions => screens::draw_contributions(frame, app, content),
            Screen::Debtors => screens::draw_debtors(frame, app, content),
            Screen::Reports => screens::draw_reports(frame, app, content),
            Screen::Settings => settings::draw(frame, app, content),
        }

        if !app.settings_modal
            && app.tools_view.is_none()
            && app.form_mode.is_none()
            && app.confirmation_id.is_none()
            && !app.settings_discard_confirm
            && app.popup.is_none()
        {
            draw_notification_bar(frame, app, root[3]);
        }
    }

    // Overlays rendered in strict z-order (work cleanly over BOTH Homepage and workspace screens!)
    if app.settings_modal {
        settings::draw_modal(frame, app, area);
    }
    if app.tools_view.is_some() {
        tools::draw_modal(frame, app, area);
    }
    if app.form_mode.is_some() {
        dialogs::draw_form(frame, app, area);
    }
    if app.confirmation_id.is_some() {
        dialogs::draw_confirmation(frame, app, area);
    }
    if app.settings_discard_confirm {
        dialogs::draw_discard_settings_confirm(frame, app, area);
    }
    match app.popup {
        Some(Popup::TransactionType) => dialogs::draw_type_picker(frame, app, area),
        Some(Popup::Category) => dialogs::draw_category_picker(frame, app, area),
        Some(Popup::ContributionNature) => dialogs::draw_nature_picker(frame, app, area),
        Some(Popup::TransactionFilter) => dialogs::draw_filter_picker(frame, app, area),
        Some(Popup::Calendar(_)) => calendar::draw(frame, app, area),
        None => {}
    }
    if app.popup.is_none() && app.confirmation_id.is_none() && !app.settings_discard_confirm {
        draw_hover_tooltip(frame, app, area);
    }
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;
    use crate::{
        app::{CalendarTarget, FormMode, SettingsSection, ToolView, UiAction},
        db::Database,
        models::TransactionKind,
        ui::theme::ThemePreset,
    };

    fn buffer_lines(terminal: &Terminal<TestBackend>) -> Vec<String> {
        let buf = terminal.backend().buffer();
        let area = buf.area;
        (0..area.height)
            .map(|y| {
                (0..area.width)
                    .map(|x| buf[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect()
    }

    #[test]
    fn utility_bar_replaces_old_header_and_buttons_have_exact_hover_geometry() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();

        // 1. Minimal Homepage: ONLY Dashboard, Settings, Quit — completely borderless (zero box chars)
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let home_text = buffer_lines(&terminal).join("\n");
        assert!(home_text.contains("Personal Finance Manager"));
        assert!(home_text.contains("Dashboard"));
        assert!(home_text.contains("Settings"));
        assert!(home_text.contains("Quit"));
        assert!(!home_text.contains('╭'));
        assert!(!home_text.contains('╮'));
        assert!(!home_text.contains('╰'));
        assert!(!home_text.contains('╯'));
        assert_eq!(app.hitboxes.len(), 3);

        // Regression: NO homepage menu item (Dashboard, Settings, Quit) may render UNDERLINED
        // or any decorative bottom line in normal, selected, hovered, or keyboard-focused states.
        let home_hitboxes = app.hitboxes.clone();
        for (idx, hb) in home_hitboxes.iter().enumerate().take(3) {
            let item_area = hb.area;
            let states = [
                (idx, None, None, "selected"),
                (0, Some((item_area.x + 2, item_area.y)), None, "hovered"),
                (0, None, Some(idx), "keyboard-focused"),
            ];
            for (sel, mouse, kf, state_name) in states {
                app.selection = sel;
                app.mouse_position = mouse;
                app.keyboard_focus = kf;
                terminal.draw(|frame| draw(frame, &mut app)).unwrap();
                let buf = terminal.backend().buffer();
                for y in 0..buf.area.height {
                    for x in 0..buf.area.width {
                        let cell = &buf[(x, y)];
                        assert!(
                            !cell.modifier.contains(ratatui::style::Modifier::UNDERLINED),
                            "Unexpected UNDERLINED cell at ({x},{y}) on homepage item {idx} ({state_name})"
                        );
                    }
                }
                // Row directly beneath the menu item must remain clean blank background
                let below_y = item_area.y + 1;
                let below_row: String = (item_area.x..item_area.x + item_area.width)
                    .map(|x| buf[(x, below_y)].symbol())
                    .collect();
                assert!(
                    below_row.trim().is_empty(),
                    "Unexpected decoration beneath homepage item {idx} ({state_name}): {below_row:?}"
                );
            }
        }
        app.selection = 0;
        app.mouse_position = None;
        app.keyboard_focus = None;

        // 2. Dashboard: Compact 2-row Utility Bar matching Footer height (`NAV_STRIP_HEIGHT = 2`)
        // Old header items MUST NOT appear in the utility bar!
        app.screen = Screen::Dashboard;
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let dash_lines = buffer_lines(&terminal);
        let dash_text = dash_lines.join("\n");
        assert!(dash_lines[0].contains("Home"));
        assert!(dash_lines[0].contains("Previous"));
        assert!(dash_lines[0].contains("Next"));
        assert!(dash_lines[0].contains("Calendar"));
        assert!(!dash_lines[0].contains("Dashboard"));
        assert!(!dash_lines[0].contains("Transactions"));
        assert!(!dash_lines[0].contains("Contributions"));
        assert!(!dash_lines[0].contains("Settings"));
        assert!(!dash_lines[0].contains("Debtors"));
        assert!(!dash_lines[0].contains("Reports"));
        assert!(!dash_lines[0].contains("Tools"));
        // Header and Footer share identical 1-row button height and 2-row compact strip height
        let home_hit = app
            .hitboxes
            .iter()
            .find(|h| h.action == UiAction::Navigate(Screen::Home))
            .unwrap()
            .area;
        let footer_settings_hit = app
            .hitboxes
            .iter()
            .find(|h| h.action == UiAction::OpenSettingsModal)
            .unwrap()
            .area;
        assert_eq!(home_hit.height, 1);
        assert_eq!(home_hit.height, footer_settings_hit.height);
        assert_eq!(home_hit.y, 0);
        assert!(
            dash_lines[1].contains("────"),
            "Header bottom divider on row 1"
        );
        assert!(
            dash_lines[footer_settings_hit.y.saturating_sub(1) as usize].contains("────"),
            "Footer top divider immediately above footer buttons"
        );
        assert!(!dash_text.contains('▎'));
        // Clear vertical spacing row (row 2) between utility bar divider (row 1) and panels is completely blank
        assert!(dash_lines[2].trim().is_empty());
        // RECEIVED & PAID integrated directly into outer panel top border (no nested horizontal line!)
        let recv_row = dash_lines
            .iter()
            .position(|l| l.contains("RECEIVED") && l.contains('╭') && l.contains('╮'))
            .expect("RECEIVED must sit directly on the outer panel top border");
        assert!(
            dash_lines[recv_row].contains("PAID"),
            "PAID must sit directly on the outer panel top border alongside RECEIVED"
        );
        // Row directly beneath top border is the separated amount (not a second horizontal dash line)
        assert!(
            !dash_lines[recv_row + 1].contains("────"),
            "Must not draw a second nested horizontal line inside RECEIVED/PAID panels"
        );
        // Tools button lives in Dashboard footer (single authoritative instance)
        let tools_hits = app
            .hitboxes
            .iter()
            .filter(|h| h.action == UiAction::OpenToolsModal)
            .count();
        assert_eq!(tools_hits, 1);
        // Single Settings button on Dashboard (footer only — no duplicate!)
        let settings_hits = app
            .hitboxes
            .iter()
            .filter(|h| {
                matches!(
                    h.action,
                    UiAction::OpenSettingsModal | UiAction::Navigate(Screen::Settings)
                )
            })
            .count();
        assert_eq!(settings_hits, 1);

        // 3. Hovering "+ Add Entry" preserves EXACT hitbox geometry and never overwrites neighboring controls
        let add_hit = app
            .hitboxes
            .iter()
            .find(|h| {
                matches!(
                    h.action,
                    UiAction::AddTransaction(TransactionKind::CashReceived)
                )
            })
            .unwrap()
            .area;
        app.mouse_position = Some((add_hit.x + 1, add_hit.y));
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let add_hit_hovered = app
            .hitboxes
            .iter()
            .find(|h| {
                matches!(
                    h.action,
                    UiAction::AddTransaction(TransactionKind::CashReceived)
                )
            })
            .unwrap()
            .area;
        assert_eq!(add_hit, add_hit_hovered);
        let hovered_lines = buffer_lines(&terminal);
        // Row directly above button (hairline) is NOT overwritten; compact tooltip appears 1 blank row higher!
        assert!(hovered_lines[add_hit.y.saturating_sub(2) as usize].contains("[A]"));
        app.mouse_position = None;

        // 4. Secondary pages show ← Back at extreme left of footer and zero duplicate Settings
        for sec in [
            Screen::Transactions,
            Screen::Contributions,
            Screen::Debtors,
            Screen::Reports,
        ] {
            app.screen = sec;
            terminal.draw(|frame| draw(frame, &mut app)).unwrap();
            let text = buffer_lines(&terminal).join("\n");
            assert!(text.contains("← Back"), "Missing ← Back on {sec:?}");
            let back_hits = app
                .hitboxes
                .iter()
                .filter(|h| h.action == UiAction::NavigateBack)
                .count();
            assert_eq!(back_hits, 1, "Expected exactly 1 Back button on {sec:?}");
        }

        // 5. Transaction form vertical hierarchy (Received & Lent)
        app.screen = Screen::Dashboard;
        app.open_transaction_form(TransactionKind::CashReceived);
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let form_lines = buffer_lines(&terminal);
        let amount_row = form_lines
            .iter()
            .position(|l| l.contains("Amount ("))
            .unwrap();
        let type_row = form_lines.iter().position(|l| l.contains("Type:")).unwrap();
        let cat_row = form_lines
            .iter()
            .position(|l| l.contains("Category:"))
            .unwrap();
        let desc_row = form_lines
            .iter()
            .position(|l| l.contains("Description:"))
            .unwrap();
        let date_row = form_lines.iter().position(|l| l.contains("Date:")).unwrap();
        assert!(amount_row < type_row);
        assert!(type_row < cat_row);
        assert!(cat_row < desc_row);
        assert!(desc_row < date_row);
        assert!(!form_lines.iter().any(|l| l.contains("Person Name:")));
        // Input fields must NOT render unintended vertical `│` side bars inside the dialog!
        let after_label = form_lines[amount_row]
            .split("Amount (USD):")
            .nth(1)
            .unwrap();
        let before_dialog_border = after_label.split('│').next().unwrap();
        assert!(
            before_dialog_border.contains('▏'),
            "Cursor must appear directly inside the clean flat input field without a left `│` bar: {after_label}"
        );

        app.handle_action(UiAction::SelectTransactionKind(2), &mut database)
            .unwrap();
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let lent_lines = buffer_lines(&terminal);
        assert!(lent_lines.iter().any(|l| l.contains("Person Name:")));
        assert!(lent_lines.iter().any(|l| l.contains("Due Date:")));
    }

    #[test]
    fn settings_modal_overlay_and_unsaved_changes_guard() {
        use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();

        app.screen = Screen::Dashboard;
        app.handle_action(UiAction::OpenSettingsModal, &mut database)
            .unwrap();
        assert!(app.settings_modal);
        app.settings_section = SettingsSection::Appearance;
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let modal_lines = buffer_lines(&terminal);
        let modal_text = modal_lines.join("\n");
        assert!(modal_text.contains("SETTINGS"));
        assert!(modal_text.contains("Appearance & Themes"));
        assert!(modal_text.contains("Midnight Purple"));
        assert!(modal_text.contains("LIVE THEME PREVIEW"));
        assert!(!modal_text.contains('▎'));
        // LIVE THEME PREVIEW must have a blank breathing row directly below its top border
        let preview_top = modal_lines
            .iter()
            .position(|l| l.contains("LIVE THEME PREVIEW"))
            .unwrap();
        assert!(
            !modal_lines[preview_top + 1].contains("Normal Button"),
            "LIVE THEME PREVIEW buttons must not sit immediately against the heading border"
        );
        // SETTINGS title must be centered across the complete modal width
        let title_line = modal_lines
            .iter()
            .find(|l| l.contains("SETTINGS") && l.contains('╭') && l.contains('╮'))
            .expect("SETTINGS title should sit on the outer modal top border");
        let chars: Vec<char> = title_line.chars().collect();
        let title_start = chars
            .windows(8)
            .position(|w| w.iter().collect::<String>() == "SETTINGS")
            .unwrap();
        let left_corner = (0..title_start).rev().find(|&i| chars[i] == '╭').unwrap();
        let right_corner = ((title_start + 8)..chars.len())
            .find(|&i| chars[i] == '╮')
            .unwrap();
        let title_center = title_start + 4;
        let modal_center = (left_corner + right_corner) / 2;
        assert!(
            title_center.abs_diff(modal_center) <= 1,
            "SETTINGS title not centered across modal: title_center={title_center}, modal_center={modal_center}"
        );

        // Switch theme preset -> marks dirty & shows UNSAVED CHANGES
        app.handle_action(
            UiAction::SelectThemePreset(ThemePreset::DeepOcean),
            &mut database,
        )
        .unwrap();
        assert!(app.settings_dirty);
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        assert!(
            buffer_lines(&terminal)
                .join("\n")
                .contains("UNSAVED CHANGES")
        );

        // Pressing Esc with unsaved changes opens confirmation with Save / Discard / Cancel
        app.handle_key(
            KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
            &mut database,
        )
        .unwrap();
        assert!(app.settings_discard_confirm);
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let confirm_text = buffer_lines(&terminal).join("\n");
        assert!(confirm_text.contains("Save"));
        assert!(confirm_text.contains("Discard"));
        assert!(confirm_text.contains("Cancel"));

        // Save directly from confirmation -> persists theme and closes modal cleanly
        app.handle_action(UiAction::SaveAndCloseSettings, &mut database)
            .unwrap();
        assert!(!app.settings_modal);
        assert!(!app.settings_dirty);
        assert_eq!(database.setting("theme_preset").unwrap(), "deep_ocean");
    }

    #[test]
    fn no_green_or_red_accents_exist_in_rendered_screens() {
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let today = chrono::Local::now().date_naive();
        for (kind, desc, person, due) in [
            (TransactionKind::CashReceived, "Salary", None, None),
            (TransactionKind::CashGiven, "Rent", None, None),
            (
                TransactionKind::MoneyLent,
                "Loan",
                Some("Alex".into()),
                Some(today.pred_opt().unwrap()),
            ),
        ] {
            database
                .add_transaction(&crate::models::NewTransaction {
                    kind,
                    amount: crate::models::Money(10_000),
                    date: today,
                    description: desc.into(),
                    category: String::new(),
                    person,
                    notes: String::new(),
                    loan_id: None,
                    due_date: due,
                })
                .unwrap();
        }
        let mut app = App::new(&database).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
        for screen in Screen::ALL {
            app.screen = screen;
            terminal.draw(|frame| draw(frame, &mut app)).unwrap();
            for cell in &terminal.backend().buffer().content {
                if let ratatui::style::Color::Rgb(r, g, b) = cell.fg {
                    assert!(
                        !(g > r.saturating_add(40) && g > b.saturating_add(40)),
                        "Unexpected green fg ({r},{g},{b}) on screen {screen:?}"
                    );
                    assert!(
                        !(r > 200 && g < 120 && b < 120),
                        "Unexpected red fg ({r},{g},{b}) on screen {screen:?}"
                    );
                }
            }
        }
        app.screen = Screen::Dashboard;
        for tool in [
            ToolView::Menu,
            ToolView::MonthEndReview,
            ToolView::CarryForwardConfirm,
            ToolView::OpeningBalances,
            ToolView::SetOpeningBalance,
            ToolView::BalanceReconciliation,
            ToolView::FinancialSummary,
        ] {
            app.tools_view = Some(tool);
            terminal.draw(|frame| draw(frame, &mut app)).unwrap();
            for cell in &terminal.backend().buffer().content {
                if let ratatui::style::Color::Rgb(r, g, b) = cell.fg {
                    assert!(
                        !(g > r.saturating_add(40) && g > b.saturating_add(40)),
                        "Unexpected green fg ({r},{g},{b}) on tool {tool:?}"
                    );
                    assert!(
                        !(r > 200 && g < 120 && b < 120),
                        "Unexpected red fg ({r},{g},{b}) on tool {tool:?}"
                    );
                }
            }
        }
        app.tools_view = None;
    }

    #[test]
    fn redesigned_screens_and_settings_render_at_supported_sizes() {
        let directory = tempfile::tempdir().unwrap();
        let database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let mut app = App::new(&database).unwrap();
        for (width, height) in [(80, 24), (100, 30), (120, 40), (160, 50), (20, 8)] {
            let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
            for screen in Screen::ALL {
                app.screen = screen;
                terminal.draw(|frame| draw(frame, &mut app)).unwrap();
            }
            app.screen = Screen::Dashboard;
            app.settings_modal = true;
            for section in SettingsSection::ALL {
                app.settings_section = section;
                terminal.draw(|frame| draw(frame, &mut app)).unwrap();
            }
            app.settings_modal = false;
            for tool in [
                ToolView::Menu,
                ToolView::MonthEndReview,
                ToolView::CarryForwardConfirm,
                ToolView::OpeningBalances,
                ToolView::SetOpeningBalance,
                ToolView::BalanceReconciliation,
                ToolView::FinancialSummary,
            ] {
                app.tools_view = Some(tool);
                terminal.draw(|frame| draw(frame, &mut app)).unwrap();
            }
            app.tools_view = None;
            app.open_transaction_form(TransactionKind::MoneyLent);
            terminal.draw(|frame| draw(frame, &mut app)).unwrap();
            app.popup = Some(Popup::Calendar(CalendarTarget::DueDate));
            terminal.draw(|frame| draw(frame, &mut app)).unwrap();
            app.popup = None;
            app.form_mode = Some(FormMode::Contribution);
            app.form_fields = vec![String::new(); 6];
            terminal.draw(|frame| draw(frame, &mut app)).unwrap();
            app.form_mode = None;
        }
    }

    #[test]
    fn mouse_click_and_keyboard_interactions_work_end_to_end() {
        use crossterm::event::{
            KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
        };

        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        database.add_category("Salary").unwrap();
        let mut app = App::new(&database).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();

        // Click "Dashboard" on Homepage
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let dash_hit = app
            .hitboxes
            .iter()
            .find(|h| h.action == UiAction::HomeSelect(0))
            .unwrap()
            .area;
        app.handle_mouse(
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: dash_hit.x + 2,
                row: dash_hit.y,
                modifiers: KeyModifiers::NONE,
            },
            &mut database,
        )
        .unwrap();
        assert_eq!(app.screen, Screen::Dashboard);

        // Click "+ Add Entry" in centralized Dashboard footer
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let add_hit = app
            .hitboxes
            .iter()
            .find(|h| {
                matches!(
                    h.action,
                    UiAction::AddTransaction(TransactionKind::CashReceived)
                )
            })
            .unwrap()
            .area;
        app.handle_mouse(
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: add_hit.x + 1,
                row: add_hit.y,
                modifiers: KeyModifiers::NONE,
            },
            &mut database,
        )
        .unwrap();
        assert_eq!(app.form_mode, Some(FormMode::Transaction));

        for ch in ['a', '-', '1', '5', '0', '.', '7', '5', '9'] {
            app.handle_key(
                KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
                &mut database,
            )
            .unwrap();
        }
        assert_eq!(app.form_value("Amount"), Some("150.75"));

        // Click Type dropdown -> Lent -> Save
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let type_hit = app
            .hitboxes
            .iter()
            .find(|h| h.action == UiAction::OpenTypePicker)
            .unwrap()
            .area;
        app.handle_mouse(
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: type_hit.x + 2,
                row: type_hit.y,
                modifiers: KeyModifiers::NONE,
            },
            &mut database,
        )
        .unwrap();
        terminal.draw(|frame| draw(frame, &mut app)).unwrap();
        let lent_opt = app
            .hitboxes
            .iter()
            .find(|h| h.action == UiAction::SelectTransactionKind(2))
            .unwrap()
            .area;
        app.handle_mouse(
            MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: lent_opt.x + 2,
                row: lent_opt.y,
                modifiers: KeyModifiers::NONE,
            },
            &mut database,
        )
        .unwrap();
        app.set_form_value("Person Name", "Aarav");
        app.set_form_value("Due Date", "2027-01-15");
        app.handle_action(UiAction::SaveForm, &mut database)
            .unwrap();
        assert_eq!(database.list_loans().unwrap().len(), 1);
    }

    #[test]
    fn export_visual_verification_frames() {
        let Ok(out_dir) = std::env::var("FINTRACK_DUMP_FRAMES") else {
            return;
        };
        use crate::models::{ContributionNature, Money, NewContribution, NewTransaction};
        use chrono::NaiveDate;
        use std::fs;
        use std::path::Path;

        fs::create_dir_all(&out_dir).unwrap();
        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        for cat in [
            "Salary",
            "Freelance",
            "Groceries",
            "Rent",
            "Utilities",
            "Travel",
        ] {
            database.add_category(cat).unwrap();
        }
        database.set_setting("currency", "USD").unwrap();

        let d = |day: u32| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        let samples = [
            (
                TransactionKind::CashReceived,
                520_000,
                d(1),
                "Monthly Salary",
                "Salary",
                None,
                None,
            ),
            (
                TransactionKind::CashReceived,
                85_000,
                d(10),
                "Client Design Sprint",
                "Freelance",
                None,
                None,
            ),
            (
                TransactionKind::CashReceived,
                12_500,
                d(17),
                "Dividend Payout",
                "Salary",
                None,
                None,
            ),
            (
                TransactionKind::CashGiven,
                165_000,
                d(2),
                "Apartment Rent",
                "Rent",
                None,
                None,
            ),
            (
                TransactionKind::CashGiven,
                24_850,
                d(8),
                "Weekly Groceries",
                "Groceries",
                None,
                None,
            ),
            (
                TransactionKind::CashGiven,
                9_420,
                d(14),
                "Electricity & Fiber",
                "Utilities",
                None,
                None,
            ),
            (
                TransactionKind::MoneyLent,
                40_000,
                d(5),
                "Flight Ticket Loan",
                "Travel",
                Some("Rohan Mehta"),
                Some(NaiveDate::from_ymd_opt(2026, 12, 15).unwrap()),
            ),
            (
                TransactionKind::MoneyLent,
                25_000,
                d(16),
                "Laptop Repair Advance",
                "",
                Some("Priya Nair"),
                Some(NaiveDate::from_ymd_opt(2027, 1, 10).unwrap()),
            ),
            (
                TransactionKind::MoneyBorrowed,
                15_000,
                d(12),
                "Event Deposit Split",
                "",
                Some("Kabir Shah"),
                Some(NaiveDate::from_ymd_opt(2027, 1, 5).unwrap()),
            ),
        ];
        for (kind, amount, date, desc, cat, person, due) in samples {
            database
                .add_transaction(&NewTransaction {
                    kind,
                    amount: Money(amount),
                    date,
                    description: desc.into(),
                    category: cat.into(),
                    person: person.map(String::from),
                    notes: String::new(),
                    loan_id: None,
                    due_date: due,
                })
                .unwrap();
        }
        database
            .add_repayment(1, 15_000, d(18), "Partial repayment from Rohan", "")
            .unwrap();
        database
            .add_contribution(&NewContribution {
                nature: ContributionNature::Personal,
                amount: Money(30_000),
                date: d(4),
                contributor: None,
                recipient: None,
                description: "Year-End Retreat Pool".into(),
                notes: String::new(),
            })
            .unwrap();
        database
            .add_contribution(&NewContribution {
                nature: ContributionNature::HeldByOther,
                amount: Money(12_000),
                date: d(15),
                contributor: None,
                recipient: Some("Vikram Rao".into()),
                description: "Equipment Group Fund".into(),
                notes: String::new(),
            })
            .unwrap();

        let mut app = App::new(&database).unwrap();
        app.period = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        app.refresh(&database).unwrap();

        let dump = |name: &str, w: u16, h: u16, app: &mut App| {
            let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
            terminal.draw(|frame| draw(frame, app)).unwrap();
            let buf = terminal.backend().buffer();
            let mut out = String::new();
            out.push_str(&format!("{w} {h}\n"));
            for y in 0..h {
                for x in 0..w {
                    let cell = &buf[(x, y)];
                    let fg = color_to_hex(cell.fg, (230, 237, 243));
                    let bg = color_to_hex(cell.bg, (8, 10, 15));
                    let bold = u8::from(cell.modifier.contains(ratatui::style::Modifier::BOLD));
                    let under =
                        u8::from(cell.modifier.contains(ratatui::style::Modifier::UNDERLINED));
                    let sym = cell.symbol().replace(['\t', '\n'], " ");
                    out.push_str(&format!("{fg}\t{bg}\t{bold}\t{under}\t{sym}\n"));
                }
            }
            fs::write(Path::new(&out_dir).join(format!("{name}.frame")), out).unwrap();
        };

        // 1. Homepage (completely borderless menu, zero underline) + hover states
        app.screen = Screen::Home;
        dump("v5_01_home_120x40", 120, 40, &mut app);
        let home_dashboard_hit = app
            .hitboxes
            .iter()
            .find(|h| h.action == UiAction::HomeSelect(0))
            .unwrap()
            .area;
        app.mouse_position = Some((home_dashboard_hit.x + 2, home_dashboard_hit.y));
        dump("v5_02_home_hover_dashboard_120x40", 120, 40, &mut app);
        let home_settings_hit = app
            .hitboxes
            .iter()
            .find(|h| h.action == UiAction::HomeSelect(1))
            .unwrap()
            .area;
        app.mouse_position = Some((home_settings_hit.x + 2, home_settings_hit.y));
        dump("v5_02_home_hover_120x40", 120, 40, &mut app);
        app.mouse_position = None;

        // 2. Dashboard (outer-border RECEIVED/PAID + Tools in footer + breathing room above status)
        app.screen = Screen::Dashboard;
        app.status = "[√] ALL CHANGES SAVED".into();
        dump("v5_03_dashboard_120x40", 120, 40, &mut app);
        dump("v5_04_dashboard_80x24", 80, 24, &mut app);

        // 3. Settings Modal: Appearance (centered SETTINGS + spacious Live Theme Preview)
        app.handle_action(UiAction::OpenSettingsModal, &mut database)
            .unwrap();
        app.settings_section = SettingsSection::Appearance;
        app.settings_status = "[√] ALL CHANGES SAVED".into();
        dump("v5_05_settings_appearance_120x40", 120, 40, &mut app);

        // 4. Settings Modal: Keyboard Shortcuts active recording (Ctrl+B, zero clipping)
        app.settings_section = SettingsSection::KeyboardShortcuts;
        app.shortcut_capture = Some(crate::app::ShortcutCapture {
            action: crate::keybindings::BindableAction::AddTransaction,
            candidate: Some(crate::keybindings::KeyBinding {
                code: crossterm::event::KeyCode::Char('b'),
                modifiers: crossterm::event::KeyModifiers::CONTROL,
            }),
            conflict: None,
            error: None,
        });
        dump(
            "v5_06_settings_shortcuts_recording_120x40",
            120,
            40,
            &mut app,
        );
        app.shortcut_capture = None;

        // 5. Settings Modal: About (tight Label: Value + hanging wrap + spaced status)
        app.settings_section = SettingsSection::About;
        dump("v5_07_settings_about_120x40", 120, 40, &mut app);
        app.settings_modal = false;

        // 6. Tools Modal: Menu, Month-End Review, Carry Forward, Reconciliation
        app.tools_view = Some(ToolView::Menu);
        dump("v5_08_tools_menu_120x40", 120, 40, &mut app);
        app.tools_view = Some(ToolView::MonthEndReview);
        dump("v5_09_tools_month_end_120x40", 120, 40, &mut app);
        app.tools_view = Some(ToolView::CarryForwardConfirm);
        dump("v5_10_tools_carry_forward_120x40", 120, 40, &mut app);
        app.tools_view = Some(ToolView::BalanceReconciliation);
        dump("v5_11_tools_reconciliation_120x40", 120, 40, &mut app);
        app.tools_view = None;

        // 7. Debtors, Contributions & New Transaction Dialog (centered toolbars, spacing, zero blue bars)
        app.screen = Screen::Debtors;
        app.refresh(&database).unwrap();
        dump("v5_12_debtors_120x40", 120, 40, &mut app);

        app.screen = Screen::Contributions;
        app.refresh(&database).unwrap();
        dump("v5_13_contributions_120x40", 120, 40, &mut app);

        app.screen = Screen::Dashboard;
        app.open_transaction_form(TransactionKind::CashReceived);
        dump("v5_14_dialog_transaction_120x40", 120, 40, &mut app);
        app.form_mode = None;

        // 8. Additional documentation screens: Transactions, Reports, Settings (General & Backup)
        app.screen = Screen::Transactions;
        app.refresh(&database).unwrap();
        dump("v5_15_transactions_120x40", 120, 40, &mut app);

        app.screen = Screen::Reports;
        app.refresh(&database).unwrap();
        dump("v5_16_reports_120x40", 120, 40, &mut app);

        app.screen = Screen::Dashboard;
        app.handle_action(UiAction::OpenSettingsModal, &mut database)
            .unwrap();
        app.settings_section = SettingsSection::GeneralPreferences;
        dump("v5_17_settings_general_120x40", 120, 40, &mut app);

        app.settings_section = SettingsSection::Backup;
        dump("v5_18_settings_backup_120x40", 120, 40, &mut app);
        app.settings_modal = false;
    }

    fn color_to_hex(color: ratatui::style::Color, default: (u8, u8, u8)) -> String {
        let (r, g, b) = match color {
            ratatui::style::Color::Rgb(r, g, b) => (r, g, b),
            _ => default,
        };
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    #[test]
    fn dashboard_currency_alignment_and_settings_updates_render_cleanly() {
        use crate::models::{Money, NewTransaction};
        use crate::updater::{
            AssetInstallKind, ReleaseInfo, SelectedAsset, UpdateCheckOutcome, UpdateEvent,
            UpdatePhase,
        };
        use chrono::NaiveDate;

        let directory = tempfile::tempdir().unwrap();
        let mut database = Database::open(directory.path().join("finance.sqlite3")).unwrap();
        let dec = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        for (kind, cents, desc) in [
            (TransactionKind::CashReceived, 2_500, "Coffee Refund"),
            (TransactionKind::CashReceived, 243_000, "Client Fee"),
            (TransactionKind::CashGiven, 259_171, "Hardware"),
            (TransactionKind::CashReceived, 12_500_000, "Annual Bonus"),
        ] {
            database
                .add_transaction(&NewTransaction {
                    kind,
                    amount: Money(cents),
                    date: dec,
                    description: desc.into(),
                    category: "General".into(),
                    person: None,
                    notes: String::new(),
                    loan_id: None,
                    due_date: None,
                })
                .unwrap();
        }
        database.set_setting("currency", "INR").unwrap();

        let mut app = App::new(&database).unwrap();
        app.period = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        app.refresh(&database).unwrap();
        app.screen = Screen::Dashboard;

        // Render wide (120x40) and verify INR prefixes in RECEIVED rows align to the exact same column
        let mut wide = Terminal::new(TestBackend::new(120, 40)).unwrap();
        wide.draw(|frame| draw(frame, &mut app)).unwrap();
        let lines = buffer_lines(&wide);
        let row_cols: Vec<usize> = ["Coffee Refund", "Client Fee", "Annual Bonus"]
            .iter()
            .map(|needle| {
                let line = lines.iter().find(|l| l.contains(needle)).unwrap();
                line.find("INR ").expect("INR prefix must be visible")
            })
            .collect();
        assert_eq!(
            row_cols[0], row_cols[1],
            "INR prefixes must align vertically"
        );
        assert_eq!(
            row_cols[1], row_cols[2],
            "INR prefixes must align vertically"
        );

        // Also render cleanly at narrow 80x24 without panicking
        let mut narrow = Terminal::new(TestBackend::new(80, 24)).unwrap();
        narrow.draw(|frame| draw(frame, &mut app)).unwrap();

        // Render Settings -> Updates with subtle unread indicator, available update, confirm, and progress
        let rel = ReleaseInfo {
            version: "0.3.0".into(),
            tag_name: "v0.3.0".into(),
            title: "FinTrack-Rustpy v0.3.0".into(),
            published_date: Some("2027-01-15".into()),
            notes_summary: "Aligned currency and in-app updater".into(),
            html_url: "https://github.com/Java-Mx/fintrack-rustpy/releases/tag/v0.3.0".into(),
            asset: Some(SelectedAsset {
                name: "FinTrack-v0.3.0-Windows-x64-Setup.exe".into(),
                download_url: "https://github.com/Java-Mx/fintrack-rustpy/releases/download/v0.3.0/FinTrack-v0.3.0-Windows-x64-Setup.exe".into(),
                size: 2_500_000,
                kind: AssetInstallKind::WindowsInstallerExe,
            }),
            checksum_asset: None,
            has_signature_asset: false,
        };
        app.apply_update_event(UpdateEvent::CheckCompleted(Ok(
            UpdateCheckOutcome::UpdateAvailable {
                release: Box::new(rel),
            },
        )));
        app.handle_action(UiAction::OpenSettingsModal, &mut database)
            .unwrap();
        // While on General, sidebar should show the subtle unread dot next to Updates
        wide.draw(|frame| draw(frame, &mut app)).unwrap();
        let sidebar_text = buffer_lines(&wide).join("\n");
        assert!(sidebar_text.contains("Updates •"));

        // Selecting Updates clears indicator and displays version & Download button
        app.handle_action(
            UiAction::SelectSettingsSection(SettingsSection::Updates),
            &mut database,
        )
        .unwrap();
        wide.draw(|frame| draw(frame, &mut app)).unwrap();
        let upd_text = buffer_lines(&wide).join("\n");
        assert!(upd_text.contains("Application Updates"));
        assert!(upd_text.contains("v0.3.0"));
        assert!(upd_text.contains("Download and Install Update"));

        // Confirm & downloading views also render cleanly at both 120x40 and 80x24
        app.handle_action(UiAction::RequestInstallUpdate, &mut database)
            .unwrap();
        wide.draw(|frame| draw(frame, &mut app)).unwrap();
        narrow.draw(|frame| draw(frame, &mut app)).unwrap();

        app.updater.phase = UpdatePhase::Downloading {
            downloaded: 1_250_000,
            total: Some(2_500_000),
            phase: "Downloading update package...".into(),
        };
        wide.draw(|frame| draw(frame, &mut app)).unwrap();
        assert!(buffer_lines(&wide).join("\n").contains("50%"));
        narrow.draw(|frame| draw(frame, &mut app)).unwrap();
    }
}
