use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::Style,
    widgets::{Clear, Paragraph},
};

use crate::{
    app::{App, CalendarTarget, FormMode, Popup, TransactionFilter, UiAction},
    models::{ContributionNature, TransactionKind},
    ui::{
        components::{
            ButtonVariant, centered_rect, dim_backdrop, draw_button, draw_date_field,
            draw_dropdown_field, draw_dropdown_popup, draw_horizontal_rule, draw_save_cancel_reset,
            draw_text_input, inset_rect,
        },
        theme::{PAD_DIALOG_X, PAD_DIALOG_Y},
    },
};

pub fn draw_form(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    dim_backdrop(frame, screen);
    app.hitboxes.clear();
    app.hovered_tooltip = None;
    let t = app.theme.clone();
    if screen.width < 46 || screen.height < 16 {
        let area = centered_rect(screen, screen.width.min(44), screen.height.min(5));
        frame.render_widget(Clear, area);
        frame.render_widget(t.dialog_block(" DIALOG ", t.border), area);
        if area.height > 2 {
            frame.render_widget(
                Paragraph::new("Resize terminal to use form · Esc cancels")
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(t.text_primary).bg(t.surface_primary)),
                inset_rect(area, 1, 1),
            );
        }
        return;
    }

    match app.form_mode {
        Some(FormMode::Transaction) => draw_transaction_dialog(frame, app, screen),
        Some(FormMode::Contribution) => draw_contribution_dialog(frame, app, screen),
        Some(FormMode::ContributionSettlement) => {
            draw_simple_dialog(frame, app, screen, "SETTLE CONTRIBUTION")
        }
        Some(FormMode::Category) => draw_simple_dialog(frame, app, screen, "NEW CATEGORY"),
        None => {}
    }
}

fn draw_transaction_dialog(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = app.theme.clone();
    let fields = app.form_field_labels();
    let kind = TransactionKind::ALL[app.form_kind % TransactionKind::ALL.len()];
    let title = if app.is_editing_transaction() {
        "EDIT TRANSACTION"
    } else if kind == TransactionKind::MoneyBorrowed {
        "RECORD BORROWING"
    } else if matches!(
        kind,
        TransactionKind::RepaymentReceived | TransactionKind::RepaymentMade
    ) {
        "RECORD REPAYMENT"
    } else {
        "NEW TRANSACTION"
    };

    let total_rows = fields.len() + 1;
    let spaced = screen.height >= (total_rows as u16 * 2 + 12);
    let row_step: u16 = if spaced { 2 } else { 1 };
    let content_h = (total_rows as u16) * row_step;

    let dialog_w = 58_u16.min(screen.width.saturating_sub(4)).max(46);
    let dialog_h = (content_h + 9).min(screen.height.saturating_sub(2));
    let area = centered_rect(screen, dialog_w, dialog_h);

    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(format!(" {title} "), t.separator), area);

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    let label_w: u16 = 15;
    let mut y = inner.y + u16::from(spaced);
    let limit_y = area.y + area.height.saturating_sub(5);

    for (index, label) in fields.iter().enumerate() {
        if y >= limit_y {
            break;
        }
        draw_form_field_row(
            frame,
            app,
            Rect::new(inner.x, y, inner.width, 1),
            label,
            index,
            label_w,
        );
        y = y.saturating_add(row_step);

        if *label == "Amount" && y < limit_y {
            let (type_text, type_color) = match kind {
                TransactionKind::CashReceived => ("Received", t.incoming),
                TransactionKind::CashGiven => ("Paid", t.outgoing),
                TransactionKind::MoneyLent => ("Lent", t.debt_warning),
                TransactionKind::MoneyBorrowed => ("Borrowed", t.debt_warning),
                TransactionKind::RepaymentReceived => ("Repayment Received", t.incoming),
                TransactionKind::RepaymentMade => ("Repayment Made", t.outgoing),
            };
            let selectable = app.transaction_type_selectable();
            let box_rect = draw_dropdown_field(
                frame,
                app,
                Rect::new(inner.x, y, inner.width, 1),
                "Type",
                type_text,
                type_color,
                UiAction::OpenTypePicker,
                selectable && app.form_focus == 1,
                !selectable,
                label_w,
            );
            if app.popup == Some(Popup::TransactionType) {
                app.dropdown_anchor = Some(box_rect);
            }
            y = y.saturating_add(row_step);
        }
    }

    draw_dialog_footer(frame, app, area);
}

fn draw_contribution_dialog(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = app.theme.clone();
    let fields = app.form_field_labels();
    let total_rows = fields.len() + 1;
    let spaced = screen.height >= (total_rows as u16 * 2 + 12);
    let row_step: u16 = if spaced { 2 } else { 1 };
    let content_h = (total_rows as u16) * row_step;

    let dialog_w = 60_u16.min(screen.width.saturating_sub(4)).max(46);
    let dialog_h = (content_h + 9).min(screen.height.saturating_sub(2));
    let area = centered_rect(screen, dialog_w, dialog_h);

    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(" NEW CONTRIBUTION ", t.separator), area);

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    let label_w: u16 = 15;
    let mut y = inner.y + u16::from(spaced);
    let limit_y = area.y + area.height.saturating_sub(5);

    for (index, label) in fields.iter().enumerate() {
        if y >= limit_y {
            break;
        }
        draw_form_field_row(
            frame,
            app,
            Rect::new(inner.x, y, inner.width, 1),
            label,
            index,
            label_w,
        );
        y = y.saturating_add(row_step);

        if *label == "Amount" && y < limit_y {
            let nature = ContributionNature::ALL[app.contribution_nature];
            let box_rect = draw_dropdown_field(
                frame,
                app,
                Rect::new(inner.x, y, inner.width, 1),
                "Type",
                nature.label(),
                t.text_primary,
                UiAction::OpenNaturePicker,
                app.form_focus == 1,
                false,
                label_w,
            );
            if app.popup == Some(Popup::ContributionNature) {
                app.dropdown_anchor = Some(box_rect);
            }
            y = y.saturating_add(row_step);
        }
    }

    draw_dialog_footer(frame, app, area);
}

fn draw_simple_dialog(frame: &mut Frame<'_>, app: &mut App, screen: Rect, title: &str) {
    let t = app.theme.clone();
    let fields = app.form_field_labels();
    let dialog_w = 52_u16.min(screen.width.saturating_sub(4)).max(42);
    let dialog_h = (fields.len() as u16 * 2 + 9).min(screen.height.saturating_sub(2));
    let area = centered_rect(screen, dialog_w, dialog_h);

    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(format!(" {title} "), t.separator), area);

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    for (index, label) in fields.iter().enumerate() {
        draw_form_field_row(
            frame,
            app,
            Rect::new(inner.x, inner.y + 1 + (index as u16) * 2, inner.width, 1),
            label,
            index,
            18,
        );
    }

    draw_dialog_footer(frame, app, area);
}

fn draw_form_field_row(
    frame: &mut Frame<'_>,
    app: &mut App,
    area: Rect,
    label: &str,
    index: usize,
    label_w: u16,
) {
    let value = app.form_fields.get(index).cloned().unwrap_or_default();
    let focus = app.form_field_focus(index);
    let focused = app.form_focus == focus;
    let t = app.theme.clone();

    match label {
        "Amount" => {
            let lbl = format!("Amount ({})", app.currency);
            draw_text_input(
                frame, app, area, &lbl, &value, "0.00", index, focused, label_w,
            );
        }
        "Category" => {
            let shown = if value.is_empty() {
                "Uncategorized"
            } else {
                &value
            };
            let box_rect = draw_dropdown_field(
                frame,
                app,
                area,
                "Category",
                shown,
                if value.is_empty() {
                    t.text_secondary
                } else {
                    t.text_primary
                },
                UiAction::OpenCategoryPicker,
                focused,
                false,
                label_w,
            );
            if app.popup == Some(Popup::Category) {
                app.dropdown_anchor = Some(box_rect);
            }
        }
        "Date" => draw_date_field(
            frame,
            app,
            area,
            "Date",
            &value,
            "YYYY-MM-DD",
            index,
            UiAction::OpenCalendar(CalendarTarget::TransactionDate),
            focused,
            label_w,
        ),
        "Due Date" => draw_date_field(
            frame,
            app,
            area,
            "Due Date",
            &value,
            "Select due date",
            index,
            UiAction::OpenCalendar(CalendarTarget::DueDate),
            focused,
            label_w,
        ),
        "Person Name" => draw_text_input(
            frame,
            app,
            area,
            "Person Name",
            &value,
            "Enter person name",
            index,
            focused,
            label_w,
        ),
        "Description" => draw_text_input(
            frame,
            app,
            area,
            "Description",
            &value,
            "N/A",
            index,
            focused,
            label_w,
        ),
        _ => draw_text_input(frame, app, area, label, &value, "", index, focused, label_w),
    }
}

fn draw_dialog_footer(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    let t = app.theme.clone();
    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    let divider_y = area.y + area.height.saturating_sub(5);
    let action_y = area.y + area.height.saturating_sub(4);

    draw_horizontal_rule(
        frame,
        &t,
        Rect::new(inner.x, divider_y, inner.width, 1),
        t.surface_primary,
    );

    let save_focus = app.form_save_focus();
    let status_owned = app.status.clone();
    draw_save_cancel_reset(
        frame,
        app,
        Rect::new(inner.x, action_y, inner.width, 2),
        t.surface_primary,
        UiAction::SaveForm,
        app.form_focus == save_focus,
        UiAction::CancelForm,
        app.form_focus == save_focus + 1,
        None,
        if status_owned.is_empty() {
            None
        } else {
            Some(status_owned.as_str())
        },
    );

    let help_y = area.y + area.height.saturating_sub(2);
    if status_owned.is_empty() {
        frame.render_widget(
            Paragraph::new("Enter Next · Tab Move · Ctrl+Enter Save · Esc Cancel")
                .alignment(Alignment::Center)
                .style(Style::default().fg(t.text_muted).bg(t.surface_primary)),
            Rect::new(inner.x, help_y, inner.width, 1),
        );
    }
}

pub fn draw_confirmation(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    dim_backdrop(frame, screen);
    app.hitboxes.clear();
    app.hovered_tooltip = None;
    let t = app.theme.clone();
    let area = centered_rect(
        screen,
        screen.width.saturating_sub(4).min(50),
        8.min(screen.height),
    );
    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(" CONFIRM DELETION ", t.debt_warning), area);

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    let id = app.confirmation_id.unwrap_or_default();
    frame.render_widget(
        Paragraph::new(format!(
            "Delete transaction #{id}?\nThis action cannot be undone."
        ))
        .alignment(Alignment::Center)
        .style(Style::default().fg(t.text_primary).bg(t.surface_primary)),
        Rect::new(inner.x, inner.y, inner.width, 2),
    );

    draw_horizontal_rule(
        frame,
        &t,
        Rect::new(inner.x, inner.y + 3, inner.width, 1),
        t.surface_primary,
    );

    let btn_y = area.y + area.height.saturating_sub(2);
    let btn_w = 12_u16;
    let gap = 3_u16;
    let start_x = inner.x + inner.width.saturating_sub(btn_w * 2 + gap) / 2;

    draw_button(
        frame,
        app,
        Rect::new(start_x, btn_y, btn_w, 1),
        "Delete",
        UiAction::ConfirmDelete,
        ButtonVariant::Destructive,
        app.selection.is_multiple_of(2),
        false,
    );
    draw_button(
        frame,
        app,
        Rect::new(start_x + btn_w + gap, btn_y, btn_w, 1),
        "Cancel",
        UiAction::CancelDelete,
        ButtonVariant::Secondary,
        app.selection % 2 == 1,
        false,
    );
}

pub fn draw_discard_settings_confirm(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    dim_backdrop(frame, screen);
    app.hitboxes.clear();
    app.hovered_tooltip = None;
    let t = app.theme.clone();
    let area = centered_rect(
        screen,
        screen.width.saturating_sub(4).min(56),
        8.min(screen.height),
    );
    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(" UNSAVED CHANGES ", t.debt_warning), area);

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    frame.render_widget(
        Paragraph::new("You have unsaved settings changes.\nSave before closing or discard?")
            .alignment(Alignment::Center)
            .style(Style::default().fg(t.text_primary).bg(t.surface_primary)),
        Rect::new(inner.x, inner.y, inner.width, 2),
    );

    draw_horizontal_rule(
        frame,
        &t,
        Rect::new(inner.x, inner.y + 3, inner.width, 1),
        t.surface_primary,
    );

    let btn_y = area.y + area.height.saturating_sub(2);
    let btn_w = 12_u16;
    let gap = 2_u16;
    let total_w = btn_w * 3 + gap * 2;
    let start_x = inner.x + inner.width.saturating_sub(total_w) / 2;

    let sel = app.discard_confirm_selection % 3;
    draw_button(
        frame,
        app,
        Rect::new(start_x, btn_y, btn_w, 1),
        "Save",
        UiAction::SaveAndCloseSettings,
        ButtonVariant::Primary,
        sel == 0,
        false,
    );
    draw_button(
        frame,
        app,
        Rect::new(start_x + btn_w + gap, btn_y, btn_w, 1),
        "Discard",
        UiAction::ConfirmDiscardSettings,
        ButtonVariant::Destructive,
        sel == 1,
        false,
    );
    draw_button(
        frame,
        app,
        Rect::new(start_x + (btn_w + gap) * 2, btn_y, btn_w, 1),
        "Cancel",
        UiAction::KeepEditingSettings,
        ButtonVariant::Secondary,
        sel == 2,
        false,
    );
}

pub fn draw_type_picker(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = &app.theme;
    let mut items = vec![
        (
            "Received  (Incoming cash)".into(),
            t.incoming,
            UiAction::SelectTransactionKind(0),
        ),
        (
            "Paid      (Outgoing cash)".into(),
            t.outgoing,
            UiAction::SelectTransactionKind(1),
        ),
    ];
    if !app.is_editing_transaction() {
        items.push((
            "Lent      (Receivable)".into(),
            t.debt_warning,
            UiAction::SelectTransactionKind(2),
        ));
    }
    draw_dropdown_popup(frame, app, screen, "Transaction Type", &items);
}

pub fn draw_category_picker(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = &app.theme;
    let items: Vec<(String, ratatui::style::Color, UiAction)> = std::iter::once((
        "Uncategorized".to_string(),
        t.text_secondary,
        UiAction::SelectCategory(None),
    ))
    .chain(app.categories.iter().cloned().map(|category| {
        (
            category.clone(),
            t.text_primary,
            UiAction::SelectCategory(Some(category)),
        )
    }))
    .collect();
    draw_dropdown_popup(frame, app, screen, "Category", &items);
}

pub fn draw_nature_picker(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = &app.theme;
    let items: Vec<(String, ratatui::style::Color, UiAction)> = ContributionNature::ALL
        .iter()
        .enumerate()
        .map(|(index, nature)| {
            (
                nature.label().to_string(),
                t.text_primary,
                UiAction::SelectContributionNature(index),
            )
        })
        .collect();
    draw_dropdown_popup(frame, app, screen, "Contribution Type", &items);
}

pub fn draw_filter_picker(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = &app.theme;
    let items: Vec<(String, ratatui::style::Color, UiAction)> = TransactionFilter::ALL
        .iter()
        .map(|filter| {
            let color = match filter {
                TransactionFilter::Incoming => t.incoming,
                TransactionFilter::Outgoing => t.outgoing,
                TransactionFilter::Lent | TransactionFilter::Borrowed => t.debt_warning,
                _ => t.text_primary,
            };
            (
                filter.label().to_string(),
                color,
                UiAction::TransactionFilter(*filter),
            )
        })
        .collect();
    draw_dropdown_popup(frame, app, screen, "Filter Transactions", &items);
}
