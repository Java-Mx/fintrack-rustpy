use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph, Wrap},
};

use crate::{
    app::{App, HitBox, ToolView, UiAction, rect_contains},
    finance::{parse_signed_cents, period_label},
    ui::{
        components::{
            ButtonVariant, centered_rect, dim_backdrop, draw_button, draw_horizontal_rule,
            draw_key_value_lines, inset_rect, slice_with_cursor, truncate, visible_tail,
        },
        theme::{PAD_DIALOG_X, PAD_DIALOG_Y},
    },
};

/// Renders the active Tools modal or accounting utility dialog centered over the dimmed screen.
pub fn draw_modal(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let Some(view) = app.tools_view else {
        return;
    };
    dim_backdrop(frame, screen);
    app.hitboxes.clear();
    app.hovered_tooltip = None;
    if screen.width < 28 || screen.height < 12 {
        return;
    }

    match view {
        ToolView::Menu => draw_tools_menu(frame, app, screen),
        ToolView::MonthEndReview => draw_month_end_review(frame, app, screen),
        ToolView::CarryForwardConfirm => draw_carry_forward_confirm(frame, app, screen),
        ToolView::OpeningBalances => draw_opening_balances(frame, app, screen),
        ToolView::SetOpeningBalance => draw_set_opening_balance(frame, app, screen),
        ToolView::BalanceReconciliation => draw_balance_reconciliation(frame, app, screen),
        ToolView::FinancialSummary => draw_financial_summary(frame, app, screen),
    }
}

enum ToolMenuRow {
    Group(&'static str),
    Action(usize, &'static str, UiAction),
}

fn draw_tools_menu(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = app.theme.clone();
    let width = 54_u16.min(screen.width.saturating_sub(4));
    let height = 22_u16.min(screen.height.saturating_sub(2));
    let area = centered_rect(screen, width, height);

    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(" TOOLS ", t.separator), area);

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    if inner.width < 20 || inner.height < 10 {
        return;
    }

    let rows = [
        ToolMenuRow::Group("FINANCIAL PERIOD"),
        ToolMenuRow::Action(
            0,
            "Month-End Review",
            UiAction::SelectTool(ToolView::MonthEndReview),
        ),
        ToolMenuRow::Action(
            1,
            "Carry Forward Balance",
            UiAction::SelectTool(ToolView::CarryForwardConfirm),
        ),
        ToolMenuRow::Action(
            2,
            "Opening Balances",
            UiAction::SelectTool(ToolView::OpeningBalances),
        ),
        ToolMenuRow::Group("RECONCILIATION"),
        ToolMenuRow::Action(
            3,
            "Balance Reconciliation",
            UiAction::SelectTool(ToolView::BalanceReconciliation),
        ),
        ToolMenuRow::Action(
            4,
            "Financial Summary",
            UiAction::SelectTool(ToolView::FinancialSummary),
        ),
        ToolMenuRow::Action(5, "Transaction Integrity Check", UiAction::IntegrityCheck),
        ToolMenuRow::Group("DATA MANAGEMENT"),
        ToolMenuRow::Action(6, "Backup Database", UiAction::Backup),
        ToolMenuRow::Action(7, "Restore Latest Backup", UiAction::Restore),
        ToolMenuRow::Action(8, "Export Transactions CSV", UiAction::ExportCsv),
    ];

    let mut y = inner.y;
    let footer_top = area.y + area.height.saturating_sub(4);
    for row in rows {
        if y >= footer_top {
            break;
        }
        match row {
            ToolMenuRow::Group(name) => {
                if y > inner.y {
                    y += 1;
                }
                if y >= footer_top {
                    break;
                }
                frame.render_widget(
                    Paragraph::new(name).style(
                        Style::default()
                            .fg(t.text_muted)
                            .bg(t.surface_primary)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Rect::new(inner.x, y, inner.width, 1),
                );
                y += 1;
            }
            ToolMenuRow::Action(idx, label, action) => {
                let row_rect = Rect::new(inner.x, y, inner.width, 1);
                let hovered = app
                    .mouse_position
                    .is_some_and(|(mx, my)| rect_contains(row_rect, mx, my));
                let hb_idx = app.hitboxes.len();
                let kf = app.keyboard_focus == Some(hb_idx);
                app.hitboxes.push(HitBox {
                    area: row_rect,
                    action,
                });
                let selected = app.tools_selection == idx || kf;
                let bg = if hovered {
                    t.surface_hover
                } else if selected {
                    t.surface_active
                } else {
                    t.surface_primary
                };
                let fg = if hovered {
                    t.text_bright
                } else if selected {
                    t.accent_primary
                } else {
                    t.text_primary
                };
                frame.render_widget(
                    Paragraph::new(format!(
                        "  {}",
                        truncate(label, inner.width.saturating_sub(3) as usize)
                    ))
                    .style(Style::default().fg(fg).bg(bg).add_modifier(
                        if selected || hovered {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        },
                    )),
                    row_rect,
                );
                y += 1;
            }
        }
    }

    draw_tool_modal_footer(
        frame,
        app,
        area,
        &[(
            "Close",
            UiAction::CloseToolsModal,
            ButtonVariant::Secondary,
            false,
        )],
    );
}

fn draw_month_end_review(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = app.theme.clone();
    let width = 66_u16.min(screen.width.saturating_sub(4));
    let height = 22_u16.min(screen.height.saturating_sub(2));
    let area = centered_rect(screen, width, height);

    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(" MONTH-END REVIEW ", t.separator), area);

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    let r = app.month_end_review.clone();
    let period_status = if r.locked { "Locked" } else { "Open" };
    let nw = app
        .amount_spec(
            &[
                r.opening_cents,
                r.total_inflows_cents,
                r.total_outflows_cents,
                r.net_cash_flow_cents,
                r.closing_cents,
                r.receivables_cents,
                r.liabilities_cents,
            ],
            4,
        )
        .number_width;

    let items = [
        (
            "Selected Period",
            format!("{} ({period_status})", period_label(app.period)),
            t.text_primary,
            true,
        ),
        (
            "Opening Cash Balance",
            format!(
                "{} ({})",
                app.format_amount_aligned(r.opening_cents, nw),
                r.opening_source
            ),
            t.text_primary,
            true,
        ),
        (
            "Total Received",
            format!(
                "{}  (Income: {})",
                app.format_amount_aligned(r.total_inflows_cents, nw),
                app.format_amount(r.cash_received_cents)
            ),
            t.incoming,
            true,
        ),
        (
            "Total Paid",
            format!(
                "{}  (Expenses: {})",
                app.format_amount_aligned(r.total_outflows_cents, nw),
                app.format_amount(r.expenses_cents)
            ),
            t.outgoing,
            true,
        ),
        (
            "Net Cash Flow",
            app.format_amount_aligned(r.net_cash_flow_cents, nw),
            if r.net_cash_flow_cents >= 0 {
                t.incoming
            } else {
                t.outgoing
            },
            true,
        ),
        (
            "Closing Cash Balance",
            app.format_amount_aligned(r.closing_cents, nw),
            if r.closing_cents >= 0 {
                t.accent_primary
            } else {
                t.debt_warning
            },
            true,
        ),
        (
            "Receivables Outstanding",
            app.format_amount_aligned(r.receivables_cents, nw),
            if r.receivables_cents > 0 {
                t.incoming
            } else {
                t.text_secondary
            },
            true,
        ),
        (
            "Liabilities Outstanding",
            app.format_amount_aligned(r.liabilities_cents, nw),
            if r.liabilities_cents > 0 {
                t.debt_warning
            } else {
                t.text_secondary
            },
            true,
        ),
        (
            "Outstanding Debtor Count",
            r.outstanding_debtor_count.to_string(),
            t.text_primary,
            false,
        ),
    ];

    let kv_h = inner.height.saturating_sub(8);
    let used = draw_key_value_lines(
        frame,
        &t,
        Rect::new(inner.x, inner.y + 1, inner.width, kv_h),
        t.surface_primary,
        &items,
    );

    let audit_y = inner.y + 2 + used;
    let footer_top = area.y + area.height.saturating_sub(5);
    if audit_y + 1 < footer_top && !app.audit_log.is_empty() {
        frame.render_widget(
            Paragraph::new("RECENT ACCOUNTING AUDIT LOG").style(
                Style::default()
                    .fg(t.text_muted)
                    .bg(t.surface_primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Rect::new(inner.x, audit_y, inner.width, 1),
        );
        for (i, entry) in app.audit_log.iter().take(2).enumerate() {
            let ry = audit_y + 1 + i as u16;
            if ry >= footer_top {
                break;
            }
            let prev = entry
                .previous_cents
                .map(|v| app.format_amount(v))
                .unwrap_or_else(|| "—".into());
            let next = entry
                .new_cents
                .map(|v| app.format_amount(v))
                .unwrap_or_else(|| "—".into());
            let line = format!(
                "{} · {} ({} -> {}) · {} [{}]",
                entry.period, entry.action, prev, next, entry.reason, entry.created_at
            );
            frame.render_widget(
                Paragraph::new(truncate(&line, inner.width as usize))
                    .style(Style::default().fg(t.text_secondary).bg(t.surface_primary)),
                Rect::new(inner.x, ry, inner.width, 1),
            );
        }
    }

    let lock_label = if r.locked {
        "Unlock Period"
    } else {
        "Lock Period"
    };
    draw_tool_modal_footer(
        frame,
        app,
        area,
        &[
            (
                "Carry Forward",
                UiAction::SelectTool(ToolView::CarryForwardConfirm),
                ButtonVariant::Primary,
                false,
            ),
            (
                lock_label,
                UiAction::TogglePeriodLock,
                ButtonVariant::Secondary,
                false,
            ),
            (
                "Back",
                UiAction::SelectTool(ToolView::Menu),
                ButtonVariant::Secondary,
                false,
            ),
        ],
    );
}

fn draw_carry_forward_confirm(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = app.theme.clone();
    let width = 64_u16.min(screen.width.saturating_sub(4));
    let height = 18_u16.min(screen.height.saturating_sub(2));
    let area = centered_rect(screen, width, height);

    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(" CARRY FORWARD BALANCE ", t.separator), area);

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    let r = app.month_end_review.clone();

    let items = [
        (
            "Source Period",
            period_label(app.period),
            t.text_primary,
            true,
        ),
        (
            "Target Period",
            r.target_period_key.clone(),
            t.accent_primary,
            true,
        ),
        (
            "Closing Balance",
            app.format_amount(r.closing_cents),
            if r.closing_cents >= 0 {
                t.incoming
            } else {
                t.debt_warning
            },
            true,
        ),
        (
            "Next Opening Balance",
            app.format_amount(r.closing_cents),
            t.accent_primary,
            true,
        ),
    ];

    let used = draw_key_value_lines(
        frame,
        &t,
        Rect::new(inner.x, inner.y + 1, inner.width, 6),
        t.surface_primary,
        &items,
    );

    let mut note_y = inner.y + 2 + used;
    let footer_top = area.y + area.height.saturating_sub(5);
    if r.discrepancies > 0 && note_y < footer_top {
        frame.render_widget(
            Paragraph::new(format!(
                "[!] {} unreconciled loan discrepancy(ies) detected. Resolve before carrying forward.",
                r.discrepancies
            ))
            .style(Style::default().fg(t.debt_warning).bg(t.surface_primary))
            .wrap(Wrap { trim: true }),
            Rect::new(inner.x, note_y, inner.width, 2),
        );
        note_y += 2;
    } else if r.target_locked && note_y < footer_top {
        frame.render_widget(
            Paragraph::new(format!(
                "[!] Target period {} is locked. Unlock it before carrying forward.",
                r.target_period_key
            ))
            .style(Style::default().fg(t.debt_warning).bg(t.surface_primary))
            .wrap(Wrap { trim: true }),
            Rect::new(inner.x, note_y, inner.width, 2),
        );
        note_y += 2;
    } else if let Some(existing) = r.target_existing_opening_cents
        && note_y < footer_top
    {
        frame.render_widget(
            Paragraph::new(format!(
                "[!] Target period {} already has an opening balance ({}). Confirming will safely update it in the audit log.",
                r.target_period_key,
                app.format_amount(existing)
            ))
            .style(Style::default().fg(t.debt_warning).bg(t.surface_primary))
            .wrap(Wrap { trim: true }),
            Rect::new(inner.x, note_y, inner.width, 2),
        );
        note_y += 2;
    }

    if note_y < footer_top {
        frame.render_widget(
            Paragraph::new(
                "Historical transactions and outstanding debts remain untouched; carried balance is not recorded as fresh income.",
            )
            .style(Style::default().fg(t.text_muted).bg(t.surface_primary))
            .wrap(Wrap { trim: true }),
            Rect::new(
                inner.x,
                note_y,
                inner.width,
                footer_top.saturating_sub(note_y),
            ),
        );
    }

    let blocked = r.discrepancies > 0 || r.target_locked;
    draw_tool_modal_footer(
        frame,
        app,
        area,
        &[
            (
                "Confirm Carry Forward",
                UiAction::ExecuteCarryForward,
                ButtonVariant::Primary,
                blocked,
            ),
            (
                "Cancel",
                UiAction::SelectTool(ToolView::Menu),
                ButtonVariant::Secondary,
                false,
            ),
        ],
    );
}

fn draw_opening_balances(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = app.theme.clone();
    let width = 72_u16.min(screen.width.saturating_sub(4));
    let height = 22_u16.min(screen.height.saturating_sub(2));
    let area = centered_rect(screen, width, height);

    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(" OPENING BALANCES ", t.separator), area);

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    let r = app.month_end_review.clone();
    let ob_vals: Vec<i64> = app
        .period_balances
        .iter()
        .map(|b| b.opening_cents)
        .chain([r.previous_month_closing_cents, r.opening_cents])
        .collect();
    let ob_nw = app.amount_spec(&ob_vals, 4).number_width;

    let summary = [
        (
            "Current Period",
            format!(
                "{} ({})",
                period_label(app.period),
                if r.locked { "Locked" } else { "Open" }
            ),
            t.text_primary,
            true,
        ),
        (
            "Previous Month Closing",
            format!(
                "{} ({})",
                app.format_amount_aligned(r.previous_month_closing_cents, ob_nw),
                r.previous_period_key
            ),
            t.text_secondary,
            false,
        ),
        (
            "Opening Balance",
            format!(
                "{} ({})",
                app.format_amount_aligned(r.opening_cents, ob_nw),
                r.opening_source
            ),
            t.accent_primary,
            true,
        ),
    ];
    let used = draw_key_value_lines(
        frame,
        &t,
        Rect::new(inner.x, inner.y + 1, inner.width, 4),
        t.surface_primary,
        &summary,
    );

    let list_y = inner.y + 1 + used + 1;
    let footer_top = area.y + area.height.saturating_sub(5);
    if list_y + 2 < footer_top {
        frame.render_widget(
            Paragraph::new("RECORDED PERIOD BALANCES").style(
                Style::default()
                    .fg(t.text_muted)
                    .bg(t.surface_primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Rect::new(inner.x, list_y, inner.width, 1),
        );
        draw_horizontal_rule(
            frame,
            &t,
            Rect::new(inner.x, list_y + 1, inner.width, 1),
            t.surface_primary,
        );

        let mut row_y = list_y + 2;
        if app.period_balances.is_empty() {
            frame.render_widget(
                Paragraph::new("No explicit opening balances recorded yet.")
                    .style(Style::default().fg(t.text_muted).bg(t.surface_primary)),
                Rect::new(inner.x, row_y, inner.width, 1),
            );
        } else {
            for bal in &app.period_balances {
                if row_y >= footer_top {
                    break;
                }
                let lock_tag = if bal.locked { "Locked" } else { "Open" };
                let note = if bal.reason.is_empty() {
                    bal.effective_date.clone()
                } else {
                    format!("{} · {}", bal.effective_date, bal.reason)
                };
                let text = format!(
                    "{} · {} · {} ({}) · {}",
                    bal.period,
                    app.format_amount_aligned(bal.opening_cents, ob_nw),
                    bal.source,
                    lock_tag,
                    note
                );
                frame.render_widget(
                    Paragraph::new(truncate(&text, inner.width as usize))
                        .style(Style::default().fg(t.text_primary).bg(t.surface_primary)),
                    Rect::new(inner.x, row_y, inner.width, 1),
                );
                row_y += 1;
            }
        }
    }

    draw_tool_modal_footer(
        frame,
        app,
        area,
        &[
            (
                "Set / Adjust Balance",
                UiAction::SelectTool(ToolView::SetOpeningBalance),
                ButtonVariant::Primary,
                r.locked,
            ),
            (
                "Back",
                UiAction::SelectTool(ToolView::Menu),
                ButtonVariant::Secondary,
                false,
            ),
        ],
    );
}

fn draw_set_opening_balance(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = app.theme.clone();
    let width = 62_u16.min(screen.width.saturating_sub(4));
    let height = 16_u16.min(screen.height.saturating_sub(2));
    let area = centered_rect(screen, width, height);

    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(" SET OPENING BALANCE ", t.separator), area);

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    frame.render_widget(
        Paragraph::new(format!(
            "Period: {}  (recorded in audit history; transactions unchanged)",
            period_label(app.period)
        ))
        .style(Style::default().fg(t.text_secondary).bg(t.surface_primary))
        .wrap(Wrap { trim: true }),
        Rect::new(inner.x, inner.y + 1, inner.width, 1),
    );

    let labels = [
        (format!("Amount ({})", app.currency), "0.00"),
        ("Effective Date".to_string(), "YYYY-MM-DD"),
        ("Reason".to_string(), "Required explanation"),
    ];
    let footer_top = area.y + area.height.saturating_sub(5);
    for (idx, (label, placeholder)) in labels.iter().enumerate() {
        let y = inner.y + 3 + (idx as u16) * 2;
        if y >= footer_top {
            break;
        }
        let val = app.tool_fields.get(idx).cloned().unwrap_or_default();
        draw_tool_input(
            frame,
            app,
            Rect::new(inner.x, y, inner.width, 1),
            label,
            &val,
            placeholder,
            idx,
            app.tool_focus == idx,
        );
    }

    draw_tool_modal_footer(
        frame,
        app,
        area,
        &[
            (
                "Save",
                UiAction::SubmitOpeningBalance,
                ButtonVariant::Primary,
                false,
            ),
            (
                "Cancel",
                UiAction::SelectTool(ToolView::OpeningBalances),
                ButtonVariant::Secondary,
                false,
            ),
        ],
    );
}

fn draw_balance_reconciliation(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = app.theme.clone();
    let width = 68_u16.min(screen.width.saturating_sub(4));
    let height = 22_u16.min(screen.height.saturating_sub(2));
    let area = centered_rect(screen, width, height);

    frame.render_widget(Clear, area);
    frame.render_widget(
        t.dialog_block(" BALANCE RECONCILIATION ", t.separator),
        area,
    );

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    let calc_cents = app.month_end_review.closing_cents;
    let exp_input = app.tool_fields.first().cloned().unwrap_or_default();
    let notes_input = app.tool_fields.get(1).cloned().unwrap_or_default();
    let parsed_exp = parse_signed_cents(&exp_input).ok();
    let diff = parsed_exp.map(|e| e - calc_cents);
    let mut rec_vals = vec![calc_cents];
    if let Some(e) = parsed_exp {
        rec_vals.push(e);
    }
    if let Some(d) = diff {
        rec_vals.push(d);
    }
    let rec_nw = app.amount_spec(&rec_vals, 4).number_width;

    let (diff_str, status_str, status_color) = match diff {
        Some(0) => (
            app.format_amount_aligned(0, rec_nw),
            "Matched".to_string(),
            t.accent_primary,
        ),
        Some(d) => (
            app.format_amount_aligned(d, rec_nw),
            "Discrepancy".to_string(),
            t.debt_warning,
        ),
        None => (
            "—".to_string(),
            "Enter expected balance".to_string(),
            t.text_muted,
        ),
    };

    let summary = [
        (
            "Selected Period",
            period_label(app.period),
            t.text_primary,
            true,
        ),
        (
            "Calculated Balance",
            app.format_amount_aligned(calc_cents, rec_nw),
            t.accent_primary,
            true,
        ),
        (
            "Expected Balance",
            parsed_exp
                .map(|c| app.format_amount_aligned(c, rec_nw))
                .unwrap_or_else(|| "—".into()),
            t.text_primary,
            true,
        ),
        ("Difference", diff_str, status_color, true),
        ("Status", status_str, status_color, true),
    ];

    let used = draw_key_value_lines(
        frame,
        &t,
        Rect::new(inner.x, inner.y + 1, inner.width, 6),
        t.surface_primary,
        &summary,
    );

    let f_y = inner.y + 1 + used + 1;
    let footer_top = area.y + area.height.saturating_sub(5);
    let exp_lbl = format!("Expected ({})", app.currency);
    if f_y < footer_top {
        draw_tool_input(
            frame,
            app,
            Rect::new(inner.x, f_y, inner.width, 1),
            &exp_lbl,
            &exp_input,
            "0.00",
            0,
            app.tool_focus == 0,
        );
    }
    if f_y + 2 < footer_top {
        draw_tool_input(
            frame,
            app,
            Rect::new(inner.x, f_y + 2, inner.width, 1),
            "Notes",
            &notes_input,
            "Optional investigation note",
            1,
            app.tool_focus == 1,
        );
    }

    let hist_y = f_y + 4;
    if hist_y + 1 < footer_top && !app.reconciliations.is_empty() {
        frame.render_widget(
            Paragraph::new("RECENT RECONCILIATIONS").style(
                Style::default()
                    .fg(t.text_muted)
                    .bg(t.surface_primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Rect::new(inner.x, hist_y, inner.width, 1),
        );
        for (i, rec) in app.reconciliations.iter().take(2).enumerate() {
            let ry = hist_y + 1 + i as u16;
            if ry >= footer_top {
                break;
            }
            let note_suffix = if rec.notes.is_empty() {
                rec.created_at.clone()
            } else {
                format!("{} · {}", rec.notes, rec.created_at)
            };
            let line = format!(
                "{} · Expected {} vs Calc {} · Diff {} ({}) · {}",
                rec.period,
                app.format_amount(rec.expected_cents),
                app.format_amount(rec.calculated_cents),
                app.format_amount(rec.difference_cents),
                rec.status,
                note_suffix
            );
            frame.render_widget(
                Paragraph::new(truncate(&line, inner.width as usize))
                    .style(Style::default().fg(t.text_secondary).bg(t.surface_primary)),
                Rect::new(inner.x, ry, inner.width, 1),
            );
        }
    }

    draw_tool_modal_footer(
        frame,
        app,
        area,
        &[
            (
                "Record Reconciliation",
                UiAction::SubmitReconciliation,
                ButtonVariant::Primary,
                false,
            ),
            (
                "Back",
                UiAction::SelectTool(ToolView::Menu),
                ButtonVariant::Secondary,
                false,
            ),
        ],
    );
}

fn draw_financial_summary(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let t = app.theme.clone();
    let width = 68_u16.min(screen.width.saturating_sub(4));
    let height = 22_u16.min(screen.height.saturating_sub(2));
    let area = centered_rect(screen, width, height);

    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(" FINANCIAL SUMMARY ", t.separator), area);

    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    let r = app.month_end_review.clone();
    let net_worth_cash_plus_rec_minus_liab = r
        .closing_cents
        .saturating_add(r.receivables_cents)
        .saturating_sub(r.liabilities_cents);
    let fs_nw = app
        .amount_spec(
            &[
                r.closing_cents,
                r.receivables_cents,
                r.liabilities_cents,
                net_worth_cash_plus_rec_minus_liab,
                r.cash_received_cents,
                r.expenses_cents,
                r.contributions_cents,
            ],
            4,
        )
        .number_width;

    let items = [
        ("Period", period_label(app.period), t.text_primary, true),
        (
            "Cash Position (Asset)",
            app.format_amount_aligned(r.closing_cents, fs_nw),
            if r.closing_cents >= 0 {
                t.incoming
            } else {
                t.debt_warning
            },
            true,
        ),
        (
            "Receivables (Asset)",
            app.format_amount_aligned(r.receivables_cents, fs_nw),
            t.incoming,
            true,
        ),
        (
            "Liabilities (Owed)",
            app.format_amount_aligned(r.liabilities_cents, fs_nw),
            if r.liabilities_cents > 0 {
                t.debt_warning
            } else {
                t.text_secondary
            },
            true,
        ),
        (
            "Net Position",
            app.format_amount_aligned(net_worth_cash_plus_rec_minus_liab, fs_nw),
            t.accent_primary,
            true,
        ),
        (
            "Period Income",
            app.format_amount_aligned(r.cash_received_cents, fs_nw),
            t.incoming,
            false,
        ),
        (
            "Period Expenses",
            app.format_amount_aligned(r.expenses_cents, fs_nw),
            t.outgoing,
            false,
        ),
        (
            "Contributions (Separate)",
            app.format_amount_aligned(r.contributions_cents, fs_nw),
            t.accent_secondary,
            false,
        ),
        (
            "Audit Entries Logged",
            app.audit_log.len().to_string(),
            t.text_secondary,
            false,
        ),
    ];

    let kv_h = inner.height.saturating_sub(8);
    let used = draw_key_value_lines(
        frame,
        &t,
        Rect::new(inner.x, inner.y + 1, inner.width, kv_h),
        t.surface_primary,
        &items,
    );

    let audit_y = inner.y + 2 + used;
    let footer_top = area.y + area.height.saturating_sub(5);
    if audit_y + 1 < footer_top && !app.audit_log.is_empty() {
        frame.render_widget(
            Paragraph::new("RECENT ACCOUNTING AUDIT LOG").style(
                Style::default()
                    .fg(t.text_muted)
                    .bg(t.surface_primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Rect::new(inner.x, audit_y, inner.width, 1),
        );
        for (i, entry) in app.audit_log.iter().take(2).enumerate() {
            let ry = audit_y + 1 + i as u16;
            if ry >= footer_top {
                break;
            }
            let prev = entry
                .previous_cents
                .map(|v| app.format_amount(v))
                .unwrap_or_else(|| "—".into());
            let next = entry
                .new_cents
                .map(|v| app.format_amount(v))
                .unwrap_or_else(|| "—".into());
            let line = format!(
                "{} · {} ({} -> {}) · {} [{}]",
                entry.period, entry.action, prev, next, entry.reason, entry.created_at
            );
            frame.render_widget(
                Paragraph::new(truncate(&line, inner.width as usize))
                    .style(Style::default().fg(t.text_secondary).bg(t.surface_primary)),
                Rect::new(inner.x, ry, inner.width, 1),
            );
        }
    }

    draw_tool_modal_footer(
        frame,
        app,
        area,
        &[(
            "Back",
            UiAction::SelectTool(ToolView::Menu),
            ButtonVariant::Secondary,
            false,
        )],
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_tool_input(
    frame: &mut Frame<'_>,
    app: &mut App,
    area: Rect,
    label: &str,
    value: &str,
    placeholder: &str,
    field_index: usize,
    focused: bool,
) {
    if area.width < 16 || area.height == 0 {
        return;
    }
    let lw = 16_u16.min(area.width / 2);
    let label_area = Rect::new(area.x, area.y, lw, 1);
    let box_area = Rect::new(area.x + lw, area.y, area.width.saturating_sub(lw), 1);

    let hovered = app
        .mouse_position
        .is_some_and(|(x, y)| rect_contains(box_area, x, y));
    app.hitboxes.push(HitBox {
        area: box_area,
        action: UiAction::ToolFocusField(field_index),
    });

    let t = &app.theme;
    frame.render_widget(
        Paragraph::new(format!("{label}:")).style(
            Style::default()
                .fg(if focused {
                    t.text_primary
                } else {
                    t.text_secondary
                })
                .bg(t.surface_primary)
                .add_modifier(if focused {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        ),
        label_area,
    );

    let bg = if focused {
        t.surface_active
    } else if hovered {
        t.surface_hover
    } else {
        t.bg_main
    };
    let inner_w = box_area.width.saturating_sub(4) as usize;
    let line = if value.is_empty() && !focused {
        let shown = truncate(placeholder, inner_w);
        let pad = " ".repeat(inner_w.saturating_sub(shown.chars().count()));
        Line::from(vec![
            Span::styled("  ", Style::default().bg(bg)),
            Span::styled(shown, Style::default().fg(t.text_muted).bg(bg)),
            Span::styled(pad, Style::default().bg(bg)),
            Span::styled("  ", Style::default().bg(bg)),
        ])
    } else if focused {
        let (before, after) = slice_with_cursor(value, app.tool_cursor, inner_w.saturating_sub(1));
        let used = before.chars().count() + 1 + after.chars().count();
        let pad = " ".repeat(inner_w.saturating_sub(used));
        let txt_style = Style::default()
            .fg(t.text_primary)
            .bg(bg)
            .add_modifier(Modifier::BOLD);
        Line::from(vec![
            Span::styled("  ", Style::default().bg(bg)),
            Span::styled(before, txt_style),
            Span::styled("▏", Style::default().fg(t.accent_primary).bg(bg)),
            Span::styled(after, txt_style),
            Span::styled(pad, Style::default().bg(bg)),
            Span::styled("  ", Style::default().bg(bg)),
        ])
    } else {
        let shown = visible_tail(value, inner_w);
        let pad = " ".repeat(inner_w.saturating_sub(shown.chars().count()));
        Line::from(vec![
            Span::styled("  ", Style::default().bg(bg)),
            Span::styled(shown, Style::default().fg(t.text_primary).bg(bg)),
            Span::styled(pad, Style::default().bg(bg)),
            Span::styled("  ", Style::default().bg(bg)),
        ])
    };
    frame.render_widget(Paragraph::new(line), box_area);
}

fn draw_tool_modal_footer(
    frame: &mut Frame<'_>,
    app: &mut App,
    area: Rect,
    buttons: &[(&str, UiAction, ButtonVariant, bool)],
) {
    let t = app.theme.clone();
    let inner = inset_rect(area, PAD_DIALOG_X, PAD_DIALOG_Y);
    let divider_y = area.y + area.height.saturating_sub(5);
    let btn_y = area.y + area.height.saturating_sub(4);
    let status_y = area.y + area.height.saturating_sub(2);

    draw_horizontal_rule(
        frame,
        &t,
        Rect::new(inner.x, divider_y, inner.width, 1),
        t.surface_primary,
    );

    let gap = 2_u16;
    let widths: Vec<u16> = buttons
        .iter()
        .map(|(lbl, _, _, _)| (lbl.chars().count() as u16 + 4).max(10))
        .collect();
    let total_w: u16 =
        widths.iter().sum::<u16>() + gap.saturating_mul(buttons.len().saturating_sub(1) as u16);
    let mut x = inner.x + inner.width.saturating_sub(total_w) / 2;
    let focused_idx = if matches!(
        app.tools_view,
        Some(
            ToolView::MonthEndReview
                | ToolView::CarryForwardConfirm
                | ToolView::OpeningBalances
                | ToolView::FinancialSummary
        )
    ) && !buttons.is_empty()
    {
        Some(app.tool_footer_selection % buttons.len())
    } else {
        None
    };

    for (idx, ((label, action, variant, disabled), w)) in
        buttons.iter().zip(widths.iter()).enumerate()
    {
        let clamped_w = (*w).min((inner.x + inner.width).saturating_sub(x));
        if clamped_w == 0 {
            break;
        }
        draw_button(
            frame,
            app,
            Rect::new(x, btn_y, clamped_w, 1),
            label,
            action.clone(),
            *variant,
            focused_idx == Some(idx),
            *disabled,
        );
        x += clamped_w + gap;
    }

    if !app.tool_status.is_empty() && status_y < area.y + area.height - 1 {
        frame.render_widget(
            Paragraph::new(t.format_status_line(&app.tool_status))
                .alignment(Alignment::Center)
                .style(Style::default().bg(t.surface_primary)),
            Rect::new(inner.x, status_y, inner.width, 1),
        );
    }
}
