use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::{
    app::{App, ContributionFilter, DebtFilter, Popup, ReportView, TransactionFilter, UiAction},
    finance::period_label,
    models::TransactionKind,
    ui::{
        components::{
            ButtonItem, SectionHeader, TableCell, TableColumn, ToolbarItem,
            amount_column_constraint, draw_financial_table, draw_footer_bar,
            draw_secondary_toolbar, draw_summary_card,
        },
        icons,
        theme::SPACE_SECTION_GAP,
    },
};

// ─────────────────────────────────────────────────────────────────────────────
// TRANSACTIONS — Top filter bar; centered bottom footer with ← Back (0 duplicates)
// ─────────────────────────────────────────────────────────────────────────────

pub fn draw_transactions(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    let gap = if area.height >= 20 {
        SPACE_SECTION_GAP
    } else {
        0
    };
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),   // Filter & sort bar
            Constraint::Length(gap), // Clear vertical spacing
            Constraint::Min(6),      // Ledger table
            Constraint::Length(gap), // Clear vertical spacing
            Constraint::Length(2),   // Centered footer with ← Back
        ])
        .split(area);

    let filter_label = format!("Filter: {} ▾", app.transaction_filter.label());
    let sort_label = if app.sort_descending {
        "Sort: Newest ↓"
    } else {
        "Sort: Oldest ↑"
    };
    let history_active = app.transaction_filter == TransactionFilter::AllHistory;
    let history_label = icons::with_icon(icons::HISTORY, "All History");

    let toolbar = [
        ToolbarItem::Button(ButtonItem::contextual(
            &filter_label,
            UiAction::OpenFilterPicker,
            app.popup == Some(Popup::TransactionFilter),
        )),
        ToolbarItem::Button(ButtonItem::contextual(
            &history_label,
            UiAction::ToggleTransactionHistory,
            history_active,
        )),
        ToolbarItem::Separator,
        ToolbarItem::Button(ButtonItem::contextual(
            "Search",
            UiAction::Search,
            app.is_searching() || !app.search.is_empty(),
        )),
        ToolbarItem::Button(ButtonItem::secondary(sort_label, UiAction::ToggleSortOrder)),
    ];
    let period_hint = if history_active {
        "All Dates".to_string()
    } else {
        period_label(app.period)
    };
    draw_secondary_toolbar(frame, app, layout[0], &toolbar, Some(&period_hint));

    if app.popup == Some(Popup::TransactionFilter) {
        let anchor = app
            .hitboxes
            .iter()
            .rev()
            .find(|h| h.action == UiAction::OpenFilterPicker)
            .map(|h| h.area)
            .unwrap_or_else(|| Rect::new(layout[0].x, layout[0].y, 24, 1));
        app.dropdown_anchor = Some(anchor);
    }

    let t = app.theme.clone();
    let visible = app.visible_transactions();
    let has_rows = !visible.is_empty();
    let wide = area.width >= 96;
    let tx_amounts: Vec<i64> = visible.iter().map(|r| r.amount.0).collect();
    let tx_spec = app.amount_spec(&tx_amounts, 4);

    let rows: Vec<Vec<TableCell>> = visible
        .iter()
        .map(|record| {
            let (kind_short, semantic) = match record.kind {
                TransactionKind::CashReceived => ("Received", t.incoming),
                TransactionKind::CashGiven => ("Paid", t.outgoing),
                TransactionKind::MoneyLent => ("Lent", t.debt_warning),
                TransactionKind::MoneyBorrowed => ("Borrowed", t.debt_warning),
                TransactionKind::RepaymentReceived => ("Repay In", t.incoming),
                TransactionKind::RepaymentMade => ("Repay Out", t.outgoing),
            };
            let cat = if record.category.is_empty() {
                "—"
            } else {
                &record.category
            };
            let mut cells = vec![
                TableCell::new(app.format_date(record.date), t.text_secondary),
                TableCell::new(kind_short, semantic).bold(),
                TableCell::new(cat, t.text_secondary),
                TableCell::new(record.description.clone(), t.text_primary),
            ];
            if wide {
                cells.push(TableCell::new(
                    if record.person.is_empty() {
                        "—"
                    } else {
                        &record.person
                    },
                    t.text_secondary,
                ));
            }
            cells.push(
                TableCell::new(
                    app.format_amount_aligned(record.amount.0, tx_spec.number_width),
                    semantic,
                )
                .bold(),
            );
            cells
        })
        .collect();

    let columns = if wide {
        vec![
            TableColumn {
                title: "Date",
                constraint: Constraint::Length(12),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Type",
                constraint: Constraint::Length(11),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Category",
                constraint: Constraint::Length(14),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Description",
                constraint: Constraint::Min(14),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Person",
                constraint: Constraint::Length(14),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Amount",
                constraint: amount_column_constraint(tx_spec, 16, 24),
                align: Alignment::Right,
            },
        ]
    } else {
        vec![
            TableColumn {
                title: "Date",
                constraint: Constraint::Length(12),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Type",
                constraint: Constraint::Length(10),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Category",
                constraint: Constraint::Length(12),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Description",
                constraint: Constraint::Min(10),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Amount",
                constraint: amount_column_constraint(tx_spec, 15, 22),
                align: Alignment::Right,
            },
        ]
    };

    let (title_text, title_color) = if app.is_searching() {
        (format!("SEARCH: {}▏", app.search), t.accent_primary)
    } else if !app.search.is_empty() {
        (
            format!("TRANSACTIONS · \"{}\" ({})", app.search, rows.len()),
            t.text_primary,
        )
    } else {
        (
            format!(
                "TRANSACTIONS · {} ({})",
                app.transaction_filter.label().to_uppercase(),
                rows.len()
            ),
            t.text_primary,
        )
    };

    draw_financial_table(
        frame,
        app,
        layout[2],
        Some(SectionHeader {
            title: &title_text,
            title_color,
            amount: None,
        }),
        true,
        &columns,
        &rows,
        app.selection,
        "No transactions match the current filter",
        UiAction::SelectTransaction,
    );

    let add_label = icons::with_icon(icons::ADD, "Add Entry");
    let footer = [
        ToolbarItem::Button(ButtonItem::secondary("← Back", UiAction::NavigateBack)),
        ToolbarItem::Separator,
        ToolbarItem::Button(ButtonItem::primary(
            &add_label,
            UiAction::AddTransaction(TransactionKind::CashReceived),
        )),
        ToolbarItem::Separator,
        ToolbarItem::Button(
            ButtonItem::secondary("Edit Entry", UiAction::EditSelected).disabled(!has_rows),
        ),
        ToolbarItem::Button(
            ButtonItem::destructive("Delete", UiAction::DeleteSelected).disabled(!has_rows),
        ),
    ];
    draw_footer_bar(frame, app, layout[4], &footer);
}

// ─────────────────────────────────────────────────────────────────────────────
// CONTRIBUTIONS — Top view filter tabs; bottom footer with ← Back + History
// ─────────────────────────────────────────────────────────────────────────────

pub fn draw_contributions(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    let gap = if area.height >= 20 {
        SPACE_SECTION_GAP
    } else {
        0
    };
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(gap),
            Constraint::Min(6),
            Constraint::Length(gap),
            Constraint::Length(2),
        ])
        .split(area);

    let toolbar = [
        ToolbarItem::Button(ButtonItem::contextual(
            "Period",
            UiAction::ContributionFilter(ContributionFilter::ThisPeriod),
            app.contribution_filter == ContributionFilter::ThisPeriod,
        )),
        ToolbarItem::Button(ButtonItem::contextual(
            "Personal",
            UiAction::ContributionFilter(ContributionFilter::Personal),
            app.contribution_filter == ContributionFilter::Personal,
        )),
        ToolbarItem::Button(ButtonItem::contextual(
            "Received",
            UiAction::ContributionFilter(ContributionFilter::FromOthers),
            app.contribution_filter == ContributionFilter::FromOthers,
        )),
        ToolbarItem::Button(ButtonItem::contextual(
            "Distributed",
            UiAction::ContributionFilter(ContributionFilter::Distributed),
            app.contribution_filter == ContributionFilter::Distributed,
        )),
        ToolbarItem::Button(ButtonItem::contextual(
            "Held",
            UiAction::ContributionFilter(ContributionFilter::HeldOrOwed),
            app.contribution_filter == ContributionFilter::HeldOrOwed,
        )),
        ToolbarItem::Button(ButtonItem::contextual(
            "Summary",
            UiAction::ContributionFilter(ContributionFilter::Summary),
            app.contribution_filter == ContributionFilter::Summary,
        )),
    ];
    draw_secondary_toolbar(frame, app, layout[0], &toolbar, None);

    let t = app.theme.clone();
    let can_settle = app.contribution_filter != ContributionFilter::Summary
        && app
            .visible_contributions()
            .get(app.selection)
            .is_some_and(|r| r.outstanding.0 > 0);

    if app.contribution_filter == ContributionFilter::Summary {
        let share_vals: Vec<i64> = app
            .contribution_shares
            .iter()
            .map(|s| s.amount_cents)
            .collect();
        let share_spec = app.amount_spec(&share_vals, 4);
        let rows: Vec<Vec<TableCell>> = app
            .contribution_shares
            .iter()
            .map(|share| {
                let pct = format!(
                    "{}.{:02}%",
                    share.basis_points / 100,
                    share.basis_points % 100
                );
                let bars = ((share.basis_points / 500) as usize).clamp(1, 20);
                let bar_str = "█".repeat(bars);
                vec![
                    TableCell::new(share.person.clone(), t.text_primary).bold(),
                    TableCell::new(
                        app.format_amount_aligned(share.amount_cents, share_spec.number_width),
                        t.incoming,
                    )
                    .bold(),
                    TableCell::new(pct, t.accent_primary).bold(),
                    TableCell::new(bar_str, t.accent_secondary),
                ]
            })
            .collect();
        let columns = vec![
            TableColumn {
                title: "Contributor",
                constraint: Constraint::Length(22),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Total Amount",
                constraint: amount_column_constraint(share_spec, 16, 24),
                align: Alignment::Right,
            },
            TableColumn {
                title: "Share",
                constraint: Constraint::Length(10),
                align: Alignment::Right,
            },
            TableColumn {
                title: "Distribution",
                constraint: Constraint::Min(14),
                align: Alignment::Left,
            },
        ];
        draw_financial_table(
            frame,
            app,
            layout[2],
            Some(SectionHeader {
                title: "CONTRIBUTION SUMMARY",
                title_color: t.accent_secondary,
                amount: None,
            }),
            true,
            &columns,
            &rows,
            app.selection,
            "No contribution shares recorded",
            UiAction::SelectContribution,
        );
    } else {
        let records = app.visible_contributions();
        let total_cents: i64 = records.iter().map(|r| r.amount.0).sum();
        let contrib_vals: Vec<i64> = records
            .iter()
            .flat_map(|r| [r.amount.0, r.outstanding.0])
            .chain([total_cents])
            .collect();
        let contrib_spec = app.amount_spec(&contrib_vals, 4);
        let total_str = app.format_amount_aligned(total_cents, contrib_spec.number_width);
        let rows: Vec<Vec<TableCell>> = records
            .iter()
            .map(|record| {
                let party = match (record.contributor.is_empty(), record.recipient.is_empty()) {
                    (true, true) => "Self".to_string(),
                    (false, true) => format!("From {}", record.contributor),
                    (true, false) => format!("To {}", record.recipient),
                    (false, false) => format!("{} → {}", record.contributor, record.recipient),
                };
                let out_color = if record.outstanding.0 > 0 {
                    t.debt_warning
                } else {
                    t.text_muted
                };
                let (type_short, type_color) = match record.nature {
                    crate::models::ContributionNature::Personal => ("Personal", t.accent_primary),
                    crate::models::ContributionNature::FromOther => ("Received", t.incoming),
                    crate::models::ContributionNature::Distributed => ("Distributed", t.outgoing),
                    crate::models::ContributionNature::HeldByOther => ("Held", t.debt_warning),
                    crate::models::ContributionNature::OwedBack => ("Owed Back", t.debt_warning),
                };
                vec![
                    TableCell::new(app.format_date(record.date), t.text_secondary),
                    TableCell::new(type_short, type_color),
                    TableCell::new(record.description.clone(), t.text_primary),
                    TableCell::new(party, t.text_secondary),
                    TableCell::new(
                        app.format_amount_aligned(record.amount.0, contrib_spec.number_width),
                        t.text_primary,
                    )
                    .bold(),
                    TableCell::new(
                        if record.outstanding.0 > 0 {
                            app.format_amount_aligned(
                                record.outstanding.0,
                                contrib_spec.number_width,
                            )
                        } else {
                            "Settled".into()
                        },
                        out_color,
                    ),
                ]
            })
            .collect();
        let columns = vec![
            TableColumn {
                title: "Date",
                constraint: Constraint::Length(12),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Type",
                constraint: Constraint::Length(12),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Description",
                constraint: Constraint::Min(10),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Party",
                constraint: Constraint::Length(16),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Amount",
                constraint: amount_column_constraint(contrib_spec, 14, 22),
                align: Alignment::Right,
            },
            TableColumn {
                title: "Outstanding",
                constraint: amount_column_constraint(contrib_spec, 14, 22),
                align: Alignment::Right,
            },
        ];
        let heading = format!(
            "CONTRIBUTIONS · {}",
            app.contribution_filter.label().to_uppercase()
        );
        draw_financial_table(
            frame,
            app,
            layout[2],
            Some(SectionHeader {
                title: &heading,
                title_color: t.accent_secondary,
                amount: Some((&total_str, t.accent_secondary)),
            }),
            true,
            &columns,
            &rows,
            app.selection,
            "No contribution records found",
            UiAction::SelectContribution,
        );
    }

    let add_label = icons::with_icon(icons::ADD, "Contribution");
    let hist_label = icons::with_icon(icons::HISTORY, "History");
    let hist_active = app.contribution_filter == ContributionFilter::History;
    let footer = [
        ToolbarItem::Button(ButtonItem::secondary("← Back", UiAction::NavigateBack)),
        ToolbarItem::Separator,
        ToolbarItem::Button(ButtonItem::primary(&add_label, UiAction::AddContribution)),
        ToolbarItem::Button(
            ButtonItem::secondary("Settle", UiAction::SettleContribution).disabled(!can_settle),
        ),
        ToolbarItem::Button(ButtonItem::contextual(
            &hist_label,
            UiAction::ContributionFilter(if hist_active {
                ContributionFilter::ThisPeriod
            } else {
                ContributionFilter::History
            }),
            hist_active,
        )),
    ];
    draw_footer_bar(frame, app, layout[4], &footer);
}

// ─────────────────────────────────────────────────────────────────────────────
// DEBTORS — Top filter bar; bottom footer with ← Back + History (0 duplicates)
// ─────────────────────────────────────────────────────────────────────────────

pub fn draw_debtors(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    let gap = if area.height >= 22 {
        SPACE_SECTION_GAP
    } else {
        0
    };
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),   // Centered filter bar
            Constraint::Length(gap), // Clear vertical separation before totals strip
            Constraint::Length(1),   // Centered compact totals strip
            Constraint::Length(gap), // Clear vertical spacing
            Constraint::Min(6),      // Debtors / Repayments table
            Constraint::Length(gap), // Clear vertical spacing
            Constraint::Length(2),   // Centered footer with ← Back
        ])
        .split(area);

    let toolbar = [
        ToolbarItem::Button(ButtonItem::contextual(
            "Outstanding",
            UiAction::DebtFilter(DebtFilter::Outstanding),
            app.debt_filter == DebtFilter::Outstanding,
        )),
        ToolbarItem::Button(ButtonItem::contextual(
            "Overdue",
            UiAction::DebtFilter(DebtFilter::Overdue),
            app.debt_filter == DebtFilter::Overdue,
        )),
        ToolbarItem::Button(ButtonItem::contextual(
            "Repaid",
            UiAction::DebtFilter(DebtFilter::Repaid),
            app.debt_filter == DebtFilter::Repaid,
        )),
        ToolbarItem::Button(ButtonItem::contextual(
            "Repayments",
            UiAction::DebtFilter(DebtFilter::Repayments),
            app.debt_filter == DebtFilter::Repayments,
        )),
    ];
    draw_secondary_toolbar(frame, app, layout[0], &toolbar, None);

    let t = app.theme.clone();
    let total_lent_out: i64 = app
        .loans
        .iter()
        .filter(|l| l.direction == "lent")
        .map(|l| l.outstanding.0)
        .sum();
    let total_borrowed_out: i64 = app
        .loans
        .iter()
        .filter(|l| l.direction == "borrowed")
        .map(|l| l.outstanding.0)
        .sum();
    let overdue_count = app.loans.iter().filter(|l| l.status == "Overdue").count();

    // Semantic colours per Section 4: Receivables = Blue, Liabilities = Yellow, Overdue = Yellow
    let summary_line = Line::from(vec![
        Span::styled(" Receivables: ", Style::default().fg(t.text_secondary)),
        Span::styled(
            app.format_amount(total_lent_out),
            Style::default()
                .fg(if total_lent_out > 0 {
                    t.incoming
                } else {
                    t.text_primary
                })
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("   │   ", Style::default().fg(t.separator)),
        Span::styled("Liabilities: ", Style::default().fg(t.text_secondary)),
        Span::styled(
            app.format_amount(total_borrowed_out),
            Style::default()
                .fg(if total_borrowed_out > 0 {
                    t.debt_warning
                } else {
                    t.text_primary
                })
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("   │   ", Style::default().fg(t.separator)),
        Span::styled("Overdue: ", Style::default().fg(t.text_secondary)),
        Span::styled(
            overdue_count.to_string(),
            Style::default()
                .fg(if overdue_count > 0 {
                    t.debt_warning
                } else {
                    t.text_secondary
                })
                .add_modifier(Modifier::BOLD),
        ),
    ]);
    frame.render_widget(
        Paragraph::new(summary_line)
            .alignment(Alignment::Center)
            .style(Style::default().bg(t.bg_main)),
        layout[2],
    );

    let can_repay = app.debt_filter != DebtFilter::Repayments
        && app
            .visible_loans()
            .get(app.selection)
            .is_some_and(|l| l.outstanding.0 > 0);

    if app.debt_filter == DebtFilter::Repayments {
        let rep_vals: Vec<i64> = app.repayments.iter().map(|r| r.amount.0).collect();
        let rep_spec = app.amount_spec(&rep_vals, 4);
        let rows: Vec<Vec<TableCell>> = app
            .repayments
            .iter()
            .map(|rep| {
                let (dir_label, color) = if rep.direction == "lent" {
                    ("Received", t.incoming)
                } else {
                    ("Paid Back", t.outgoing)
                };
                vec![
                    TableCell::new(app.format_date(rep.date), t.text_secondary),
                    TableCell::new(rep.person.clone(), t.text_primary).bold(),
                    TableCell::new(dir_label, color),
                    TableCell::new(
                        format!("#{} {}", rep.loan_id, rep.description),
                        t.text_secondary,
                    ),
                    TableCell::new(
                        app.format_amount_aligned(rep.amount.0, rep_spec.number_width),
                        color,
                    )
                    .bold(),
                ]
            })
            .collect();
        let columns = vec![
            TableColumn {
                title: "Date",
                constraint: Constraint::Length(12),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Person",
                constraint: Constraint::Length(18),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Direction",
                constraint: Constraint::Length(11),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Description",
                constraint: Constraint::Min(12),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Amount",
                constraint: amount_column_constraint(rep_spec, 16, 24),
                align: Alignment::Right,
            },
        ];
        draw_financial_table(
            frame,
            app,
            layout[4],
            Some(SectionHeader {
                title: "REPAYMENT HISTORY",
                title_color: t.incoming,
                amount: None,
            }),
            true,
            &columns,
            &rows,
            app.selection,
            "No repayments recorded yet",
            UiAction::SelectLoan,
        );
    } else {
        let loans = app.visible_loans();
        let visible_out: i64 = loans.iter().map(|l| l.outstanding.0).sum();
        let loan_vals: Vec<i64> = loans
            .iter()
            .flat_map(|l| [l.principal.0, l.repaid.0, l.outstanding.0])
            .chain([visible_out])
            .collect();
        let loan_spec = app.amount_spec(&loan_vals, 4);
        let visible_out_str = app.format_amount_aligned(visible_out, loan_spec.number_width);
        let wide = area.width >= 96;
        let rows: Vec<Vec<TableCell>> = loans
            .iter()
            .map(|loan| {
                let status_color = match loan.status.as_str() {
                    "Fully Repaid" => t.incoming,
                    "Overdue" | "Outstanding" | "Partially Repaid" => t.debt_warning,
                    _ => t.text_secondary,
                };
                let due = loan
                    .due_on
                    .map(|d| app.format_date(d))
                    .unwrap_or_else(|| format!("Lent {}", loan.lent_on.format("%m-%d")));
                let role = if loan.direction == "lent" {
                    "Lent"
                } else {
                    "Borrowed"
                };
                let mut cells = vec![
                    TableCell::new(loan.person.clone(), t.text_primary).bold(),
                    TableCell::new(
                        role,
                        if loan.outstanding.0 > 0 {
                            t.debt_warning
                        } else {
                            t.text_secondary
                        },
                    ),
                    TableCell::new(
                        app.format_amount_aligned(loan.principal.0, loan_spec.number_width),
                        t.text_primary,
                    ),
                    TableCell::new(
                        app.format_amount_aligned(loan.repaid.0, loan_spec.number_width),
                        t.incoming,
                    ),
                    TableCell::new(
                        app.format_amount_aligned(loan.outstanding.0, loan_spec.number_width),
                        if loan.outstanding.0 > 0 {
                            t.debt_warning
                        } else {
                            t.incoming
                        },
                    )
                    .bold(),
                    TableCell::new(
                        due,
                        if loan.status == "Overdue" {
                            t.debt_warning
                        } else {
                            t.text_secondary
                        },
                    ),
                ];
                if wide {
                    cells.push(TableCell::new(loan.status.clone(), status_color).bold());
                }
                cells
            })
            .collect();

        let columns = if wide {
            vec![
                TableColumn {
                    title: "Person",
                    constraint: Constraint::Min(12),
                    align: Alignment::Left,
                },
                TableColumn {
                    title: "Type",
                    constraint: Constraint::Length(9),
                    align: Alignment::Left,
                },
                TableColumn {
                    title: "Principal",
                    constraint: amount_column_constraint(loan_spec, 14, 20),
                    align: Alignment::Right,
                },
                TableColumn {
                    title: "Repaid",
                    constraint: amount_column_constraint(loan_spec, 14, 20),
                    align: Alignment::Right,
                },
                TableColumn {
                    title: "Outstanding",
                    constraint: amount_column_constraint(loan_spec, 14, 20),
                    align: Alignment::Right,
                },
                TableColumn {
                    title: "Due Date",
                    constraint: Constraint::Length(12),
                    align: Alignment::Left,
                },
                TableColumn {
                    title: "Status",
                    constraint: Constraint::Length(16),
                    align: Alignment::Left,
                },
            ]
        } else {
            vec![
                TableColumn {
                    title: "Person",
                    constraint: Constraint::Min(10),
                    align: Alignment::Left,
                },
                TableColumn {
                    title: "Type",
                    constraint: Constraint::Length(8),
                    align: Alignment::Left,
                },
                TableColumn {
                    title: "Principal",
                    constraint: amount_column_constraint(loan_spec, 12, 17),
                    align: Alignment::Right,
                },
                TableColumn {
                    title: "Repaid",
                    constraint: amount_column_constraint(loan_spec, 12, 17),
                    align: Alignment::Right,
                },
                TableColumn {
                    title: "Balance",
                    constraint: amount_column_constraint(loan_spec, 12, 17),
                    align: Alignment::Right,
                },
                TableColumn {
                    title: "Due Date",
                    constraint: Constraint::Length(11),
                    align: Alignment::Left,
                },
            ]
        };

        let heading = match app.debt_filter {
            DebtFilter::Outstanding => "OUTSTANDING",
            DebtFilter::Overdue => "OVERDUE",
            DebtFilter::Repaid => "REPAID",
            DebtFilter::All => "DEBTORS · HISTORY",
            DebtFilter::Repayments => "REPAYMENTS",
        };
        draw_financial_table(
            frame,
            app,
            layout[4],
            Some(SectionHeader {
                title: heading,
                title_color: t.debt_warning,
                amount: Some((&visible_out_str, t.debt_warning)),
            }),
            true,
            &columns,
            &rows,
            app.selection,
            "No debtor records match this filter",
            UiAction::SelectLoan,
        );
    }

    let add_label = icons::with_icon(icons::ADD, "Add Debtor");
    let hist_label = icons::with_icon(icons::HISTORY, "History");
    let hist_active = app.debt_filter == DebtFilter::All;
    let footer = [
        ToolbarItem::Button(ButtonItem::secondary("← Back", UiAction::NavigateBack)),
        ToolbarItem::Separator,
        ToolbarItem::Button(ButtonItem::primary(
            &add_label,
            UiAction::AddTransaction(TransactionKind::MoneyLent),
        )),
        ToolbarItem::Button(ButtonItem::secondary(
            "Borrow",
            UiAction::AddTransaction(TransactionKind::MoneyBorrowed),
        )),
        ToolbarItem::Button(
            ButtonItem::secondary("Record Repayment", UiAction::RepaySelected).disabled(!can_repay),
        ),
        ToolbarItem::Button(ButtonItem::contextual(
            &hist_label,
            UiAction::DebtFilter(if hist_active {
                DebtFilter::Outstanding
            } else {
                DebtFilter::All
            }),
            hist_active,
        )),
    ];
    draw_footer_bar(frame, app, layout[6], &footer);
}

// ─────────────────────────────────────────────────────────────────────────────
// REPORTS — View tabs only (period controls live in Utility Bar); ← Back + Export
// ─────────────────────────────────────────────────────────────────────────────

pub fn draw_reports(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    let show_cards = area.height >= 22;
    let gap = if area.height >= 22 {
        SPACE_SECTION_GAP
    } else {
        0
    };
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),                              // Report view tabs
            Constraint::Length(gap),                            // Clear vertical spacing
            Constraint::Length(if show_cards { 4 } else { 0 }), // Summary cards
            Constraint::Length(if show_cards { gap } else { 0 }),
            Constraint::Min(6),      // Metrics table
            Constraint::Length(gap), // Clear vertical spacing
            Constraint::Length(2),   // Centered footer with ← Back
        ])
        .split(area);

    let toolbar: Vec<ToolbarItem<'_>> = ReportView::ALL
        .iter()
        .map(|view| {
            ToolbarItem::Button(ButtonItem::contextual(
                view.label(),
                UiAction::ReportView(*view),
                app.report_view == *view,
            ))
        })
        .collect();
    let period_text = if app.report_view == ReportView::Annual {
        format!("Year {}", app.period.format("%Y"))
    } else {
        period_label(app.period)
    };
    draw_secondary_toolbar(frame, app, layout[0], &toolbar, Some(&period_text));

    let t = app.theme.clone();
    let active_report = if app.report_view == ReportView::Annual {
        app.annual_report.clone()
    } else {
        app.report.clone()
    };

    let rep_amounts = [
        active_report.opening_balance,
        active_report.cash_received,
        active_report.expenses,
        active_report.money_lent,
        active_report.money_borrowed,
        active_report.repayments_received,
        active_report.repayments_made,
        active_report.contributions,
        active_report.net_cash_flow,
        active_report.closing_balance,
        active_report.receivables,
        active_report.liabilities,
        app.report.opening_balance,
        app.report.closing_balance,
        app.report.net_cash_flow,
    ];
    let mut all_rep_vals = rep_amounts.to_vec();
    all_rep_vals.extend(app.contributions.iter().map(|c| c.amount.0));
    all_rep_vals.extend(app.loans.iter().map(|l| l.outstanding.0));
    let rep_spec = app.amount_spec(&all_rep_vals, 4);
    let rnw = rep_spec.number_width;

    if show_cards {
        let card_slots = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(25),
                Constraint::Percentage(25),
                Constraint::Percentage(25),
                Constraint::Percentage(25),
            ])
            .split(layout[2]);
        draw_summary_card(
            frame,
            &t,
            Rect::new(
                card_slots[0].x,
                card_slots[0].y,
                card_slots[0].width.saturating_sub(1),
                card_slots[0].height,
            ),
            "Cash Received",
            &app.format_amount_aligned(active_report.cash_received, rnw),
            t.incoming,
        );
        draw_summary_card(
            frame,
            &t,
            Rect::new(
                card_slots[1].x,
                card_slots[1].y,
                card_slots[1].width.saturating_sub(1),
                card_slots[1].height,
            ),
            "Expenses Paid",
            &app.format_amount_aligned(active_report.expenses, rnw),
            t.outgoing,
        );
        draw_summary_card(
            frame,
            &t,
            Rect::new(
                card_slots[2].x,
                card_slots[2].y,
                card_slots[2].width.saturating_sub(1),
                card_slots[2].height,
            ),
            "Net Cash Flow",
            &app.format_amount_aligned(active_report.net_cash_flow, rnw),
            if active_report.net_cash_flow > 0 {
                t.incoming
            } else if active_report.net_cash_flow < 0 {
                t.outgoing
            } else {
                t.text_primary
            },
        );
        draw_summary_card(
            frame,
            &t,
            card_slots[3],
            "Receivables",
            &app.format_amount_aligned(active_report.receivables, rnw),
            if active_report.receivables > 0 {
                t.incoming
            } else {
                t.text_secondary
            },
        );
    }

    let rows: Vec<Vec<TableCell>> = match app.report_view {
        ReportView::Monthly | ReportView::Annual => {
            let mut list = vec![metric_row(
                &t,
                "Transaction Count",
                active_report.transaction_count.to_string(),
                t.text_primary,
            )];
            if app.report_view == ReportView::Monthly {
                list.push(metric_row(
                    &t,
                    "Opening Cash Balance",
                    app.format_amount_aligned(active_report.opening_balance, rnw),
                    t.accent_primary,
                ));
            }
            list.extend([
                metric_row(
                    &t,
                    "Cash Received",
                    app.format_amount_aligned(active_report.cash_received, rnw),
                    t.incoming,
                ),
                metric_row(
                    &t,
                    "Expenses / Paid",
                    app.format_amount_aligned(active_report.expenses, rnw),
                    t.outgoing,
                ),
                metric_row(
                    &t,
                    "Money Lent",
                    app.format_amount_aligned(active_report.money_lent, rnw),
                    t.debt_warning,
                ),
                metric_row(
                    &t,
                    "Money Borrowed",
                    app.format_amount_aligned(active_report.money_borrowed, rnw),
                    t.debt_warning,
                ),
                metric_row(
                    &t,
                    "Repayments Received",
                    app.format_amount_aligned(active_report.repayments_received, rnw),
                    t.incoming,
                ),
                metric_row(
                    &t,
                    "Repayments Made",
                    app.format_amount_aligned(active_report.repayments_made, rnw),
                    t.outgoing,
                ),
                metric_row(
                    &t,
                    "Contributions (Separate)",
                    app.format_amount_aligned(active_report.contributions, rnw),
                    t.accent_secondary,
                ),
                metric_row(
                    &t,
                    "Net Cash Flow",
                    app.format_amount_aligned(active_report.net_cash_flow, rnw),
                    if active_report.net_cash_flow >= 0 {
                        t.incoming
                    } else {
                        t.outgoing
                    },
                ),
            ]);
            if app.report_view == ReportView::Monthly {
                list.push(metric_row(
                    &t,
                    "Closing Cash Balance",
                    app.format_amount_aligned(active_report.closing_balance, rnw),
                    if active_report.closing_balance >= 0 {
                        t.accent_primary
                    } else {
                        t.debt_warning
                    },
                ));
            }
            list.extend([
                metric_row(
                    &t,
                    "Outstanding Receivables",
                    app.format_amount_aligned(active_report.receivables, rnw),
                    if active_report.receivables > 0 {
                        t.incoming
                    } else {
                        t.text_secondary
                    },
                ),
                metric_row(
                    &t,
                    "Outstanding Liabilities",
                    app.format_amount_aligned(active_report.liabilities, rnw),
                    if active_report.liabilities > 0 {
                        t.debt_warning
                    } else {
                        t.text_secondary
                    },
                ),
            ]);
            list
        }
        ReportView::CashFlow => vec![
            metric_row(
                &t,
                "Opening Cash Balance",
                app.format_amount_aligned(app.report.opening_balance, rnw),
                t.accent_primary,
            ),
            metric_row(
                &t,
                "Cash Received",
                app.format_amount_aligned(app.report.cash_received, rnw),
                t.incoming,
            ),
            metric_row(
                &t,
                "Expenses Paid",
                app.format_amount_aligned(app.report.expenses, rnw),
                t.outgoing,
            ),
            metric_row(
                &t,
                "Money Lent (Separate)",
                app.format_amount_aligned(app.report.money_lent, rnw),
                t.debt_warning,
            ),
            metric_row(
                &t,
                "Money Borrowed (Separate)",
                app.format_amount_aligned(app.report.money_borrowed, rnw),
                t.debt_warning,
            ),
            metric_row(
                &t,
                "Repayments Received",
                app.format_amount_aligned(app.report.repayments_received, rnw),
                t.incoming,
            ),
            metric_row(
                &t,
                "Repayments Made",
                app.format_amount_aligned(app.report.repayments_made, rnw),
                t.outgoing,
            ),
            metric_row(
                &t,
                "Closing Cash Balance",
                app.format_amount_aligned(app.report.closing_balance, rnw),
                if app.report.closing_balance >= 0 {
                    t.accent_primary
                } else {
                    t.debt_warning
                },
            ),
            metric_row(
                &t,
                "Selected-Period Net Cash Flow",
                app.format_amount_aligned(app.report.net_cash_flow, rnw),
                if app.report.net_cash_flow >= 0 {
                    t.incoming
                } else {
                    t.outgoing
                },
            ),
        ],
        ReportView::Contributions => app
            .contributions
            .iter()
            .map(|r| {
                metric_row(
                    &t,
                    &format!(
                        "{}  ·  {}  ·  {}",
                        app.format_date(r.date),
                        r.nature.label(),
                        r.description
                    ),
                    app.format_amount_aligned(r.amount.0, rnw),
                    t.accent_secondary,
                )
            })
            .collect(),
        ReportView::Debt => app
            .loans
            .iter()
            .map(|l| {
                metric_row(
                    &t,
                    &format!("{}  ·  {}  ·  {}", l.person, l.direction, l.status),
                    app.format_amount_aligned(l.outstanding.0, rnw),
                    if l.outstanding.0 > 0 {
                        t.debt_warning
                    } else {
                        t.incoming
                    },
                )
            })
            .collect(),
        ReportView::Statistics => vec![
            metric_row(
                &t,
                "Selected Period",
                period_label(app.period),
                t.accent_primary,
            ),
            metric_row(
                &t,
                "Transactions This Period",
                app.report.transaction_count.to_string(),
                t.text_primary,
            ),
            metric_row(
                &t,
                "Contributions This Period",
                app.format_amount_aligned(app.report.contributions, rnw),
                t.accent_secondary,
            ),
            metric_row(
                &t,
                "Tracked Loans",
                app.loans.len().to_string(),
                t.text_primary,
            ),
            metric_row(
                &t,
                "Tracked Repayments",
                app.repayments.len().to_string(),
                t.text_primary,
            ),
            metric_row(
                &t,
                "Active Categories",
                app.categories.len().to_string(),
                t.text_primary,
            ),
        ],
    };

    let columns = vec![
        TableColumn {
            title: "Metric",
            constraint: Constraint::Min(22),
            align: Alignment::Left,
        },
        TableColumn {
            title: "Value",
            constraint: amount_column_constraint(rep_spec, 20, 26),
            align: Alignment::Right,
        },
    ];
    let heading = format!(
        "{} REPORT · {}",
        app.report_view.label().to_uppercase(),
        period_text.to_uppercase()
    );
    draw_financial_table(
        frame,
        app,
        layout[4],
        Some(SectionHeader {
            title: &heading,
            title_color: t.text_primary,
            amount: None,
        }),
        true,
        &columns,
        &rows,
        app.selection,
        "No report entries available for this period",
        UiAction::SelectTransaction,
    );

    let footer = [
        ToolbarItem::Button(ButtonItem::secondary("← Back", UiAction::NavigateBack)),
        ToolbarItem::Separator,
        ToolbarItem::Button(ButtonItem::primary("Export CSV", UiAction::ExportCsv)),
    ];
    draw_footer_bar(frame, app, layout[6], &footer);
}

fn metric_row(
    theme: &crate::ui::theme::Theme,
    label: &str,
    value: String,
    color: ratatui::style::Color,
) -> Vec<TableCell> {
    vec![
        TableCell::new(label, theme.text_secondary),
        TableCell::new(value, color).bold(),
    ]
}
