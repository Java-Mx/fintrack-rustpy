use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Color,
};

use crate::{
    app::{App, DashboardPane, Screen, UiAction},
    finance::MoneyColumnSpec,
    models::{TransactionKind, TransactionRecord},
    ui::{
        components::{
            ButtonItem, SectionHeader, TableCell, TableColumn, ToolbarItem,
            amount_column_constraint, draw_financial_table, draw_footer_bar, draw_summary_card,
        },
        icons,
        theme::{NAV_STRIP_HEIGHT, SPACE_PANEL_GAP, SPACE_SECTION_GAP, Theme},
    },
};

pub fn draw(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    if area.height < 10 || area.width < 30 {
        return;
    }

    let wide_cards = area.width >= 106;
    let tall_screen = area.height >= 24 && !app.compact_density;
    let summary_h: u16 = if wide_cards {
        if tall_screen { 4 } else { 2 }
    } else if area.height >= 28 && !app.compact_density {
        8
    } else {
        4
    };
    let section_gap = if area.height >= 22 {
        SPACE_SECTION_GAP
    } else {
        0
    };

    // Vertical hierarchy:
    //   [Utility Bar + SPACE_UTILITY_GAP rendered in ui/mod.rs]
    //   0: Equal-width RECEIVED | PAID ledger panels
    //   1: Clear vertical spacing
    //   2: Compact 6-card financial summary
    //   3: Clear vertical spacing
    //   4: Centered action footer (single authoritative Settings entry point)
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(9),
            Constraint::Length(section_gap),
            Constraint::Length(summary_h),
            Constraint::Length(section_gap),
            Constraint::Length(NAV_STRIP_HEIGHT),
        ])
        .split(area);

    let panel_gap = if area.width >= 96 { SPACE_PANEL_GAP } else { 1 };
    let (left_area, right_area) = if area.width >= 64 {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(50),
                Constraint::Length(panel_gap),
                Constraint::Percentage(50),
            ])
            .split(sections[0]);
        (cols[0], cols[2])
    } else {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(sections[0]);
        (rows[0], rows[1])
    };

    app.incoming_area = left_area;
    app.outgoing_area = right_area;

    let t = app.theme.clone();
    let panel_amounts: Vec<i64> = app
        .dashboard
        .incoming
        .iter()
        .chain(app.dashboard.outgoing.iter())
        .map(|r| r.amount.0)
        .chain([app.dashboard.incoming_cents, app.dashboard.outgoing_cents])
        .collect();
    let panel_spec = app.amount_spec(&panel_amounts, 4);
    let incoming_total =
        app.format_amount_aligned(app.dashboard.incoming_cents, panel_spec.number_width);
    let outgoing_total =
        app.format_amount_aligned(app.dashboard.outgoing_cents, panel_spec.number_width);
    let incoming_rows =
        build_cash_rows(app, &app.dashboard.incoming, true, panel_spec.number_width);
    let outgoing_rows =
        build_cash_rows(app, &app.dashboard.outgoing, false, panel_spec.number_width);

    // Standardized ledger-style headings with horizontal line separators and separated amount
    let columns = cash_columns(left_area.width, panel_spec);
    draw_financial_table(
        frame,
        app,
        left_area,
        Some(SectionHeader {
            title: "RECEIVED",
            title_color: t.incoming,
            amount: Some((&incoming_total, t.incoming)),
        }),
        app.dashboard_pane == DashboardPane::Incoming,
        &columns,
        &incoming_rows,
        app.incoming_selection,
        "No incoming transactions",
        |idx| UiAction::SelectDashboardRow(DashboardPane::Incoming, idx),
    );

    let out_columns = cash_columns(right_area.width, panel_spec);
    draw_financial_table(
        frame,
        app,
        right_area,
        Some(SectionHeader {
            title: "PAID",
            title_color: t.outgoing,
            amount: Some((&outgoing_total, t.outgoing)),
        }),
        app.dashboard_pane == DashboardPane::Outgoing,
        &out_columns,
        &outgoing_rows,
        app.outgoing_selection,
        "No outgoing transactions",
        |idx| UiAction::SelectDashboardRow(DashboardPane::Outgoing, idx),
    );

    draw_summary_strip(frame, app, sections[2], wide_cards);

    // Centralized dashboard action footer (including Tools & Settings modals).
    // Adapts compactly on narrow terminals (80x24) so all 7 actions remain fully readable without clipping.
    let compact = area.width < 94;
    let add_lbl = if compact {
        "+ Add".to_string()
    } else {
        icons::with_icon(icons::ADD, "Add Entry")
    };
    let hist_lbl = if compact {
        "History".to_string()
    } else {
        icons::with_icon(icons::HISTORY, "History")
    };
    let contrib_lbl = if compact {
        "Contrib.".to_string()
    } else {
        icons::with_icon(icons::CONTRIBUTIONS, "Contributions")
    };
    let debt_lbl = if compact {
        "Debtors".to_string()
    } else {
        icons::with_icon(icons::DEBTORS, "Debtors")
    };
    let rep_lbl = if compact {
        "Reports".to_string()
    } else {
        icons::with_icon(icons::REPORTS, "Reports")
    };
    let tools_lbl = if compact {
        "Tools".to_string()
    } else {
        icons::with_icon(icons::TOOLS, "Tools")
    };
    let set_lbl = if compact {
        "Settings".to_string()
    } else {
        icons::with_icon(icons::SETTINGS, "Settings")
    };

    let footer_items = [
        ToolbarItem::Button(ButtonItem::primary(
            &add_lbl,
            UiAction::AddTransaction(TransactionKind::CashReceived),
        )),
        ToolbarItem::Separator,
        ToolbarItem::Button(ButtonItem::secondary(
            &hist_lbl,
            UiAction::Navigate(Screen::Transactions),
        )),
        ToolbarItem::Button(ButtonItem::secondary(
            &contrib_lbl,
            UiAction::Navigate(Screen::Contributions),
        )),
        ToolbarItem::Button(ButtonItem::secondary(
            &debt_lbl,
            UiAction::Navigate(Screen::Debtors),
        )),
        ToolbarItem::Button(ButtonItem::secondary(
            &rep_lbl,
            UiAction::Navigate(Screen::Reports),
        )),
        ToolbarItem::Button(ButtonItem::secondary(&tools_lbl, UiAction::OpenToolsModal)),
        ToolbarItem::Separator,
        ToolbarItem::Button(ButtonItem::secondary(&set_lbl, UiAction::OpenSettingsModal)),
    ];
    draw_footer_bar(frame, app, sections[4], &footer_items);
}

fn cash_columns(panel_width: u16, amount_spec: MoneyColumnSpec) -> Vec<TableColumn<'static>> {
    if panel_width >= 48 {
        let max_amt = panel_width.saturating_sub(32).max(14);
        vec![
            TableColumn {
                title: "Date",
                constraint: Constraint::Length(7),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Description",
                constraint: Constraint::Min(10),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Category",
                constraint: Constraint::Length(12),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Amount",
                constraint: amount_column_constraint(amount_spec, 14, max_amt),
                align: Alignment::Right,
            },
        ]
    } else {
        let max_amt = panel_width.saturating_sub(21).max(12);
        vec![
            TableColumn {
                title: "Date",
                constraint: Constraint::Length(6),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Description",
                constraint: Constraint::Min(6),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Cat",
                constraint: Constraint::Length(6),
                align: Alignment::Left,
            },
            TableColumn {
                title: "Amount",
                constraint: amount_column_constraint(amount_spec, 12, max_amt),
                align: Alignment::Right,
            },
        ]
    }
}

fn build_cash_rows(
    app: &App,
    records: &[TransactionRecord],
    incoming: bool,
    amount_num_width: usize,
) -> Vec<Vec<TableCell>> {
    let t = &app.theme;
    records
        .iter()
        .map(|record| {
            let amount_color = if incoming {
                t.incoming
            } else if record.kind == TransactionKind::MoneyLent {
                t.debt_warning
            } else {
                t.outgoing
            };
            let category = if record.category.is_empty() {
                "—"
            } else {
                &record.category
            };
            vec![
                TableCell::new(record.date.format("%m-%d").to_string(), t.text_secondary),
                TableCell::new(record.description.clone(), t.text_primary),
                TableCell::new(category, t.text_secondary),
                TableCell::new(
                    app.format_amount_aligned(record.amount.0, amount_num_width),
                    amount_color,
                )
                .bold(),
            ]
        })
        .collect()
}

fn draw_summary_strip(frame: &mut Frame<'_>, app: &App, area: Rect, single_row: bool) {
    let t = &app.theme;
    let card_spec = app.amount_spec(
        &[
            app.dashboard.incoming_cents,
            app.dashboard.outgoing_cents,
            app.dashboard.net_cents,
            app.report.receivables,
            app.report.liabilities,
        ],
        4,
    );
    let nw = card_spec.number_width;
    let cards: [(&str, String, Color); 6] = [
        (
            "Received",
            app.format_amount_aligned(app.dashboard.incoming_cents, nw),
            t.incoming,
        ),
        (
            "Paid",
            app.format_amount_aligned(app.dashboard.outgoing_cents, nw),
            t.outgoing,
        ),
        (
            "Net Cash Flow",
            app.format_amount_aligned(app.dashboard.net_cents, nw),
            if app.dashboard.net_cents > 0 {
                t.incoming
            } else if app.dashboard.net_cents < 0 {
                t.outgoing
            } else {
                t.text_primary
            },
        ),
        (
            "Receivables",
            app.format_amount_aligned(app.report.receivables, nw),
            if app.report.receivables > 0 {
                t.incoming
            } else {
                t.text_secondary
            },
        ),
        (
            "Liabilities",
            app.format_amount_aligned(app.report.liabilities, nw),
            if app.report.liabilities > 0 {
                t.debt_warning
            } else {
                t.text_secondary
            },
        ),
        (
            "Transactions",
            app.dashboard.transaction_count.to_string(),
            t.text_primary,
        ),
    ];

    if single_row {
        draw_card_row(frame, t, area, &cards);
    } else {
        let row_h = (area.height / 2).max(2);
        let top_rect = Rect::new(area.x, area.y, area.width, row_h);
        let bot_rect = Rect::new(
            area.x,
            area.y + row_h,
            area.width,
            row_h.min(area.height.saturating_sub(row_h)),
        );
        draw_card_row(frame, t, top_rect, &cards[..3]);
        draw_card_row(frame, t, bot_rect, &cards[3..]);
    }
}

fn draw_card_row(
    frame: &mut Frame<'_>,
    theme: &Theme,
    area: Rect,
    cards: &[(&str, String, Color)],
) {
    if cards.is_empty() || area.width == 0 || area.height == 0 {
        return;
    }
    let gap = 1_u16;
    let total_gaps = gap.saturating_mul(cards.len().saturating_sub(1) as u16);
    let usable_w = area.width.saturating_sub(total_gaps);
    let base_w = usable_w / cards.len() as u16;
    let mut x = area.x;
    for (idx, (label, value, color)) in cards.iter().enumerate() {
        let w = if idx + 1 == cards.len() {
            area.x + area.width - x
        } else {
            base_w
        };
        draw_summary_card(
            frame,
            theme,
            Rect::new(x, area.y, w, area.height),
            label,
            value,
            *color,
        );
        x = x.saturating_add(w + gap);
    }
}
