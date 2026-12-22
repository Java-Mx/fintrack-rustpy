use chrono::{Datelike, Local, NaiveDate};
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    widgets::{Clear, Paragraph},
};

use crate::{
    app::{App, HitBox, UiAction, rect_contains},
    ui::components::{ButtonVariant, centered_rect, draw_button, draw_horizontal_rule, inset_rect},
};

pub fn draw(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    let width = 44_u16.min(screen.width.saturating_sub(2));
    let height = 17_u16.min(screen.height.saturating_sub(2));
    let area = centered_rect(screen, width, height);
    app.popup_area = area;

    let t = app.theme.clone();
    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(" SELECT DATE ", t.separator), area);

    if area.width < 34 || area.height < 15 {
        frame.render_widget(
            Paragraph::new("Resize terminal for calendar · Esc closes")
                .alignment(Alignment::Center)
                .style(Style::default().fg(t.text_primary).bg(t.surface_primary)),
            inset_rect(area, 1, 1),
        );
        return;
    }

    let inner = inset_rect(area, 2, 1);

    let nav_y = inner.y;
    let btn_w = 4_u16;
    draw_button(
        frame,
        app,
        Rect::new(inner.x, nav_y, btn_w, 1),
        "«",
        UiAction::ShiftCalendarMonth(-12),
        ButtonVariant::Secondary,
        false,
        false,
    );
    draw_button(
        frame,
        app,
        Rect::new(inner.x + btn_w + 1, nav_y, btn_w, 1),
        "‹",
        UiAction::ShiftCalendarMonth(-1),
        ButtonVariant::Secondary,
        false,
        false,
    );

    let title_x = inner.x + (btn_w + 1) * 2;
    let title_w = inner.width.saturating_sub((btn_w + 1) * 4);
    frame.render_widget(
        Paragraph::new(app.calendar_date.format("%B %Y").to_string().to_uppercase())
            .alignment(Alignment::Center)
            .style(
                Style::default()
                    .fg(t.text_primary)
                    .bg(t.surface_primary)
                    .add_modifier(Modifier::BOLD),
            ),
        Rect::new(title_x, nav_y, title_w, 1),
    );

    draw_button(
        frame,
        app,
        Rect::new(
            inner.x + inner.width.saturating_sub(btn_w * 2 + 1),
            nav_y,
            btn_w,
            1,
        ),
        "›",
        UiAction::ShiftCalendarMonth(1),
        ButtonVariant::Secondary,
        false,
        false,
    );
    draw_button(
        frame,
        app,
        Rect::new(inner.x + inner.width.saturating_sub(btn_w), nav_y, btn_w, 1),
        "»",
        UiAction::ShiftCalendarMonth(12),
        ButtonVariant::Secondary,
        false,
        false,
    );

    draw_horizontal_rule(
        frame,
        &t,
        Rect::new(inner.x, inner.y + 1, inner.width, 1),
        t.surface_primary,
    );

    let weekdays = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
    let cell_w = (inner.width / 7).max(4);
    let grid_w = cell_w * 7;
    let grid_x = inner.x + inner.width.saturating_sub(grid_w) / 2;

    for (col, day_name) in weekdays.iter().enumerate() {
        frame.render_widget(
            Paragraph::new(*day_name)
                .alignment(Alignment::Center)
                .style(
                    Style::default()
                        .fg(t.text_secondary)
                        .bg(t.surface_primary)
                        .add_modifier(Modifier::BOLD),
                ),
            Rect::new(grid_x + col as u16 * cell_w, inner.y + 2, cell_w, 1),
        );
    }

    let first = app.calendar_date.with_day(1).unwrap_or(app.calendar_date);
    let offset = first.weekday().num_days_from_monday() as i32;
    let days = days_in_month(first) as i32;
    let today = Local::now().date_naive();

    for index in 0..42_i32 {
        let day = index - offset + 1;
        if !(1..=days).contains(&day) {
            continue;
        }
        let date = first.with_day(day as u32).unwrap_or(first);
        let row = (index / 7) as u16;
        let col = (index % 7) as u16;
        let cell = Rect::new(grid_x + col * cell_w, inner.y + 3 + row, cell_w, 1);

        let is_selected = date == app.calendar_date;
        let is_today = date == today;
        let hovered = app
            .mouse_position
            .is_some_and(|(x, y)| rect_contains(cell, x, y));

        app.hitboxes.push(HitBox {
            area: cell,
            action: UiAction::SelectCalendarDate(date),
        });

        let label = if is_selected {
            format!("[{day:>2}]")
        } else {
            format!("{day:>2}")
        };

        let (fg, bg, mods) = if is_selected {
            (t.accent_primary, t.surface_active, Modifier::BOLD)
        } else if is_today && hovered {
            (
                t.accent_secondary,
                t.surface_hover,
                Modifier::BOLD | Modifier::UNDERLINED,
            )
        } else if is_today {
            (
                t.accent_secondary,
                t.surface_raised,
                Modifier::BOLD | Modifier::UNDERLINED,
            )
        } else if hovered {
            (t.text_bright, t.surface_hover, Modifier::BOLD)
        } else {
            (t.text_primary, t.surface_primary, Modifier::empty())
        };

        frame.render_widget(
            Paragraph::new(label)
                .alignment(Alignment::Center)
                .style(Style::default().fg(fg).bg(bg).add_modifier(mods)),
            cell,
        );
    }

    let controls_y = inner.y + 10;
    draw_horizontal_rule(
        frame,
        &t,
        Rect::new(inner.x, inner.y + 9, inner.width, 1),
        t.surface_primary,
    );

    let prev_w = 12_u16;
    let today_w = 9_u16;
    let next_w = 10_u16;
    let row1_total = prev_w + 2 + today_w + 2 + next_w;
    let row1_x = inner.x + inner.width.saturating_sub(row1_total) / 2;

    draw_button(
        frame,
        app,
        Rect::new(row1_x, controls_y, prev_w, 1),
        "< Previous",
        UiAction::ShiftCalendarMonth(-1),
        ButtonVariant::Secondary,
        false,
        false,
    );
    draw_button(
        frame,
        app,
        Rect::new(row1_x + prev_w + 2, controls_y, today_w, 1),
        "Today",
        UiAction::CalendarToday,
        ButtonVariant::Contextual,
        app.calendar_date == today,
        false,
    );
    draw_button(
        frame,
        app,
        Rect::new(row1_x + prev_w + 2 + today_w + 2, controls_y, next_w, 1),
        "Next >",
        UiAction::ShiftCalendarMonth(1),
        ButtonVariant::Secondary,
        false,
        false,
    );

    let confirm_y = controls_y + 2;
    let select_w = 12_u16;
    let cancel_w = 10_u16;
    let row2_total = select_w + 3 + cancel_w;
    let row2_x = inner.x + inner.width.saturating_sub(row2_total) / 2;

    draw_button(
        frame,
        app,
        Rect::new(row2_x, confirm_y, select_w, 1),
        "Select",
        UiAction::ConfirmCalendar,
        ButtonVariant::Primary,
        true,
        false,
    );
    draw_button(
        frame,
        app,
        Rect::new(row2_x + select_w + 3, confirm_y, cancel_w, 1),
        "Cancel",
        UiAction::CancelPopup,
        ButtonVariant::Secondary,
        false,
        false,
    );

    if inner.height >= 15 {
        frame.render_widget(
            Paragraph::new("Arrows Day · PgUp/Dn Mo · [/] Yr · Esc")
                .alignment(Alignment::Center)
                .style(Style::default().fg(t.text_muted).bg(t.surface_primary)),
            Rect::new(inner.x, inner.y + 14, inner.width, 1),
        );
    } else if inner.height >= 14 {
        frame.render_widget(
            Paragraph::new("Arrows Day · PgUp/Dn Mo · [/] Yr · Esc")
                .alignment(Alignment::Center)
                .style(Style::default().fg(t.text_muted).bg(t.surface_primary)),
            Rect::new(inner.x, inner.y + 13, inner.width, 1),
        );
    }
}

fn days_in_month(month: NaiveDate) -> u32 {
    month
        .checked_add_months(chrono::Months::new(1))
        .and_then(|next| next.pred_opt())
        .map_or(31, |last| last.day())
}
