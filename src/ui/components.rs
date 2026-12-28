use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::{
    app::{App, CalendarTarget, HitBox, Screen, UiAction, rect_contains},
    finance::{MoneyColumnSpec, period_label},
    ui::{
        icons,
        theme::{
            PAD_PANEL_X, PAD_PANEL_Y, SPACE_BUTTON_GAP, SPACE_COMPACT, SPACE_STANDARD, Theme,
            dim_color,
        },
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Destructive,
    Contextual,
}

#[derive(Debug, Clone)]
pub struct ButtonItem<'a> {
    pub label: &'a str,
    pub action: UiAction,
    pub variant: ButtonVariant,
    pub active: bool,
    pub disabled: bool,
}

impl<'a> ButtonItem<'a> {
    pub fn primary(label: &'a str, action: UiAction) -> Self {
        Self {
            label,
            action,
            variant: ButtonVariant::Primary,
            active: false,
            disabled: false,
        }
    }

    pub fn secondary(label: &'a str, action: UiAction) -> Self {
        Self {
            label,
            action,
            variant: ButtonVariant::Secondary,
            active: false,
            disabled: false,
        }
    }

    pub fn destructive(label: &'a str, action: UiAction) -> Self {
        Self {
            label,
            action,
            variant: ButtonVariant::Destructive,
            active: false,
            disabled: false,
        }
    }

    pub fn contextual(label: &'a str, action: UiAction, active: bool) -> Self {
        Self {
            label,
            action,
            variant: ButtonVariant::Contextual,
            active,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(Debug, Clone)]
pub enum ToolbarItem<'a> {
    Button(ButtonItem<'a>),
    Separator,
}

/// Unified button component — strictly identical geometry across Normal, Hover, Focus,
/// Pressed, and Disabled states (no expanding borders, no oversized hover boxes, no left blue bars).
#[allow(clippy::too_many_arguments)]
pub fn draw_button(
    frame: &mut Frame<'_>,
    app: &mut App,
    area: Rect,
    label: &str,
    action: UiAction,
    variant: ButtonVariant,
    selected: bool,
    disabled: bool,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let shortcut_hint = if !disabled && app.show_hover_hints {
        app.keybindings.shortcut_for_ui_action(&action)
    } else {
        None
    };

    let (hovered, keyboard_focused, pressed) = if disabled {
        (false, false, false)
    } else {
        let hitbox_index = app.hitboxes.len();
        let kf = app.keyboard_focus == Some(hitbox_index);
        let pr = app.pressed_hitbox == Some(hitbox_index);
        app.hitboxes.push(HitBox { area, action });
        let hov = app
            .mouse_position
            .is_some_and(|(x, y)| rect_contains(area, x, y));
        (hov, kf, pr)
    };

    if hovered && let Some(key) = &shortcut_hint {
        app.hovered_tooltip = Some((area, key.clone()));
    }

    let t = &app.theme;
    let (fg, bg, border_fg, bold) = resolve_button_style(
        t,
        variant,
        selected,
        hovered,
        keyboard_focused,
        pressed,
        disabled,
    );

    let style = Style::default().fg(fg).bg(bg).add_modifier(if bold {
        Modifier::BOLD
    } else {
        Modifier::empty()
    });

    if area.height >= 3 {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(
                Style::default()
                    .fg(border_fg)
                    .bg(t.bg_main)
                    .remove_modifier(Modifier::BOLD),
            )
            .style(Style::default().bg(bg));
        let inner = block.inner(area);
        frame.render_widget(block, area);
        frame.render_widget(
            Paragraph::new(truncate(label, inner.width as usize))
                .alignment(Alignment::Center)
                .style(style),
            inner,
        );
    } else {
        let display = truncate(label, area.width as usize);
        frame.render_widget(
            Paragraph::new(display)
                .alignment(Alignment::Center)
                .style(style),
            area,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_button_style(
    t: &Theme,
    variant: ButtonVariant,
    selected: bool,
    hovered: bool,
    focused: bool,
    pressed: bool,
    disabled: bool,
) -> (Color, Color, Color, bool) {
    if disabled {
        return (t.text_muted, t.surface_primary, t.border, false);
    }
    if pressed {
        return (t.text_bright, t.surface_pressed, t.separator, true);
    }
    if hovered {
        let fg = match variant {
            ButtonVariant::Destructive => t.debt_warning,
            _ => t.text_bright,
        };
        return (fg, t.surface_hover, t.separator, true);
    }

    match variant {
        ButtonVariant::Primary => {
            if focused || selected {
                (t.text_bright, t.surface_active, t.border_focus, true)
            } else {
                (t.text_primary, t.surface_raised, t.border, true)
            }
        }
        ButtonVariant::Secondary => {
            if focused || selected {
                (t.accent_primary, t.surface_active, t.border_focus, true)
            } else {
                (t.text_primary, t.surface_raised, t.border, false)
            }
        }
        ButtonVariant::Destructive => {
            if focused || selected {
                (t.debt_warning, t.surface_active, t.debt_warning, true)
            } else {
                (t.debt_warning, t.surface_raised, t.border, false)
            }
        }
        ButtonVariant::Contextual => {
            if selected {
                (
                    t.accent_secondary,
                    t.surface_active,
                    t.accent_secondary,
                    true,
                )
            } else if focused {
                (t.accent_primary, t.surface_active, t.border_focus, true)
            } else {
                (t.text_secondary, t.surface_raised, t.border, false)
            }
        }
    }
}

/// Compact non-overlapping shortcut tooltip.
/// Never touches the hovered button's edge (always leaves at least 1 row of clear breathing room)
/// and never overlaps any other button or control.
pub fn draw_hover_tooltip(frame: &mut Frame<'_>, app: &App, screen: Rect) {
    let Some((target, key)) = &app.hovered_tooltip else {
        return;
    };
    if !app.show_hover_hints || screen.width < 20 || screen.height < 8 {
        return;
    }

    let badge = format!(" [{key}] ");
    let tip_w = (badge.chars().count() as u16).min(screen.width.saturating_sub(2));
    let center_x = target.x + target.width / 2;
    let x = center_x.saturating_sub(tip_w / 2).clamp(
        screen.x + 1,
        screen.x + screen.width.saturating_sub(tip_w + 1),
    );

    // Candidate Y slots strictly separated by >= 1 row from the button so hover geometry never merges
    let mut candidates = Vec::new();
    if target.y >= screen.y + 3 {
        candidates.push(target.y - 2);
    }
    if target.y + target.height + 1 < screen.y + screen.height.saturating_sub(1) {
        candidates.push(target.y + target.height + 1);
    }

    let chosen_y = candidates.into_iter().find(|&cy| {
        // Never draw over top utility bar or hairline
        if cy < screen.y + 2 {
            return false;
        }
        let rect = Rect::new(x, cy, tip_w, 1);
        // Must not overlap any hitbox
        let overlaps_hitbox = app.hitboxes.iter().any(|hb| rects_overlap(rect, hb.area));
        if overlaps_hitbox {
            return false;
        }
        // Check that buffer cells in that span are blank (no text/border collision!)
        let buf = frame.buffer_mut();
        (rect.x..rect.x + rect.width).all(|cx| {
            let sym = buf[(cx, cy)].symbol();
            sym == " " || sym.is_empty()
        })
    });

    let Some(y) = chosen_y else {
        return;
    };

    let t = &app.theme;
    let area = Rect::new(x, y, tip_w, 1);
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            badge,
            Style::default()
                .fg(t.accent_primary)
                .bg(t.surface_tooltip)
                .add_modifier(Modifier::BOLD),
        )))
        .alignment(Alignment::Center)
        .style(Style::default().bg(t.surface_tooltip)),
        area,
    );
}

fn rects_overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x.saturating_add(b.width)
        && a.x.saturating_add(a.width) > b.x
        && a.y < b.y.saturating_add(b.height)
        && a.y.saturating_add(a.height) > b.y
}

/// Dims every cell in the current frame buffer to create a subdued modal backdrop.
pub fn dim_backdrop(frame: &mut Frame<'_>, area: Rect) {
    let buf = frame.buffer_mut();
    for y in area.y..area.y.saturating_add(area.height) {
        for x in area.x..area.x.saturating_add(area.width) {
            let cell = &mut buf[(x, y)];
            cell.fg = dim_color(cell.fg);
            cell.bg = dim_color(cell.bg);
            cell.modifier.remove(Modifier::BOLD);
        }
    }
}

/// Shared navigation-strip shell used by BOTH the top header (`draw_utility_bar`)
/// and the bottom footer (`draw_footer_bar`) so both strips share identical height (`NAV_STRIP_HEIGHT = 2`),
/// identical `surface_primary` background, identical hairline separator, and identical vertical centering.
fn draw_nav_strip_shell(
    frame: &mut Frame<'_>,
    theme: &Theme,
    area: Rect,
    rule_on_top: bool,
) -> u16 {
    let (ctrl_y, rule_y) = if area.height >= 2 {
        if rule_on_top {
            (area.y + 1, Some(area.y))
        } else {
            (area.y, Some(area.y + 1))
        }
    } else {
        (area.y, None)
    };
    frame.render_widget(
        Block::default().style(Style::default().bg(theme.surface_primary)),
        Rect::new(area.x, ctrl_y, area.width, 1),
    );
    if let Some(ry) = rule_y {
        draw_horizontal_rule(
            frame,
            theme,
            Rect::new(area.x, ry, area.width, 1),
            theme.bg_main,
        );
    }
    ctrl_y
}

/// Single compact Utility Bar replacing the old navigation header completely:
/// LEFT: [ Home ]  |  CENTRE: [ << ] [ < Previous ] MONTH YEAR [ Next > ] [ >> ] [ Calendar ]  |  RIGHT: Time
pub fn draw_utility_bar(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    if area.height == 0 || area.width < 32 {
        return;
    }

    let t = app.theme.clone();
    let ctrl_y = draw_nav_strip_shell(frame, &t, area, false);

    // LEFT: [ Home ] anchored to the extreme left (exact unchanged dimensions)
    let home_label = icons::with_icon(icons::HOME, "Home");
    let home_w = (home_label.chars().count() as u16 + 2).min(12);
    let home_x = area.x + 1;
    draw_button(
        frame,
        app,
        Rect::new(home_x, ctrl_y, home_w, 1),
        &home_label,
        UiAction::Navigate(Screen::Home),
        ButtonVariant::Secondary,
        false,
        false,
    );

    // RIGHT: Current local system time anchored to the extreme right
    let time_text = app.format_time();
    let time_w = time_text.chars().count() as u16 + 2;
    let time_x = area.x + area.width.saturating_sub(time_w);
    frame.render_widget(
        Paragraph::new(format!(" {time_text} "))
            .alignment(Alignment::Right)
            .style(Style::default().fg(t.text_secondary).bg(t.surface_primary)),
        Rect::new(time_x, ctrl_y, time_w, 1),
    );

    // CENTRE: Month/Year controls + Calendar horizontally centered relative to the full width
    let compact = area.width < 94;
    let period_text = period_label(app.period).to_uppercase();
    let prev_lbl = if compact { "< Prev" } else { "< Previous" };
    let next_lbl = "Next >";
    let cal_lbl = if compact {
        icons::with_icon(icons::CALENDAR, "Cal")
    } else {
        icons::with_icon(icons::CALENDAR, "Calendar")
    };

    let y_prev_w = 3_u16;
    let m_prev_w = prev_lbl.chars().count() as u16 + 2;
    let period_w = (period_text.chars().count() as u16 + 4).max(16);
    let m_next_w = next_lbl.chars().count() as u16 + 2;
    let y_next_w = 3_u16;
    let cal_w = cal_lbl.chars().count() as u16 + 2;
    let gap = 1_u16;
    let cal_gap = if compact { 1_u16 } else { 2_u16 };

    let total_w = y_prev_w
        + gap
        + m_prev_w
        + gap
        + period_w
        + gap
        + m_next_w
        + gap
        + y_next_w
        + cal_gap
        + cal_w;

    let min_x = home_x + home_w + 2;
    let max_right = time_x.saturating_sub(2);
    let ideal_x = area.x + area.width.saturating_sub(total_w) / 2;
    let mut x = if max_right >= min_x + total_w {
        ideal_x.clamp(min_x, max_right - total_w)
    } else {
        min_x
    };

    if x + y_prev_w <= max_right {
        draw_button(
            frame,
            app,
            Rect::new(x, ctrl_y, y_prev_w, 1),
            "«",
            UiAction::ChangeYear(-1),
            ButtonVariant::Secondary,
            false,
            false,
        );
        x += y_prev_w + gap;
    }
    if x + m_prev_w <= max_right {
        draw_button(
            frame,
            app,
            Rect::new(x, ctrl_y, m_prev_w, 1),
            prev_lbl,
            UiAction::ChangeMonth(-1),
            ButtonVariant::Secondary,
            false,
            false,
        );
        x += m_prev_w + gap;
    }
    if x + period_w <= max_right {
        frame.render_widget(
            Paragraph::new(period_text)
                .alignment(Alignment::Center)
                .style(
                    Style::default()
                        .fg(t.text_bright)
                        .bg(t.surface_raised)
                        .add_modifier(Modifier::BOLD),
                ),
            Rect::new(x, ctrl_y, period_w, 1),
        );
        x += period_w + gap;
    }
    if x + m_next_w <= max_right {
        draw_button(
            frame,
            app,
            Rect::new(x, ctrl_y, m_next_w, 1),
            next_lbl,
            UiAction::ChangeMonth(1),
            ButtonVariant::Secondary,
            false,
            false,
        );
        x += m_next_w + gap;
    }
    if x + y_next_w <= max_right {
        draw_button(
            frame,
            app,
            Rect::new(x, ctrl_y, y_next_w, 1),
            "»",
            UiAction::ChangeYear(1),
            ButtonVariant::Secondary,
            false,
            false,
        );
        x += y_next_w + cal_gap;
    }
    if x + cal_w <= max_right {
        draw_button(
            frame,
            app,
            Rect::new(x, ctrl_y, cal_w, 1),
            &cal_lbl,
            UiAction::OpenCalendar(CalendarTarget::Period),
            ButtonVariant::Secondary,
            false,
            false,
        );
    }
}

pub fn draw_secondary_toolbar(
    frame: &mut Frame<'_>,
    app: &mut App,
    area: Rect,
    items: &[ToolbarItem<'_>],
    right_hint: Option<&str>,
) {
    if area.height == 0 || area.width == 0 {
        return;
    }
    let t = app.theme.clone();
    frame.render_widget(Block::default().style(Style::default().bg(t.bg_main)), area);

    let (pad, gap, sep_w) = {
        let wide = measure_toolbar(items, 4, SPACE_BUTTON_GAP, 3);
        if wide <= area.width.saturating_sub(2) {
            (4_u16, SPACE_BUTTON_GAP, 3_u16)
        } else {
            let med = measure_toolbar(items, 2, SPACE_COMPACT, 1);
            if med <= area.width.saturating_sub(2) {
                (2_u16, SPACE_COMPACT, 1_u16)
            } else {
                (1_u16, SPACE_COMPACT, 1_u16)
            }
        }
    };

    let hint_w = right_hint
        .map(|h| h.chars().count() as u16 + 2)
        .unwrap_or(0);
    let total_w = measure_toolbar(items, pad, gap, sep_w).min(area.width);
    let max_x = area.x.saturating_add(area.width);
    let ideal_x = area.x + area.width.saturating_sub(total_w) / 2;
    let mut x = if hint_w > 0 && ideal_x + total_w + hint_w > max_x {
        area.x
            .max(max_x.saturating_sub(total_w + hint_w + 1))
            .min(ideal_x)
    } else {
        ideal_x
    };

    for (idx, item) in items.iter().enumerate() {
        match item {
            ToolbarItem::Separator => {
                if x + sep_w <= max_x {
                    let s = if sep_w >= 3 { " │ " } else { "│" };
                    frame.render_widget(
                        Paragraph::new(s).style(Style::default().fg(t.separator).bg(t.bg_main)),
                        Rect::new(x, area.y, sep_w, 1),
                    );
                    x = x.saturating_add(sep_w);
                }
            }
            ToolbarItem::Button(spec) => {
                let w = (spec.label.chars().count() as u16 + pad).min(max_x.saturating_sub(x));
                if w == 0 {
                    break;
                }
                draw_button(
                    frame,
                    app,
                    Rect::new(x, area.y, w, 1),
                    spec.label,
                    spec.action.clone(),
                    spec.variant,
                    spec.active,
                    spec.disabled,
                );
                x = x.saturating_add(w);
                if idx + 1 < items.len()
                    && !matches!(items.get(idx + 1), Some(ToolbarItem::Separator))
                {
                    x = x.saturating_add(gap);
                }
            }
        }
    }

    if let Some(hint) = right_hint {
        let hw = hint.chars().count() as u16 + 1;
        if x + hw < max_x {
            frame.render_widget(
                Paragraph::new(hint)
                    .alignment(Alignment::Right)
                    .style(Style::default().fg(t.text_secondary).bg(t.bg_main)),
                Rect::new(max_x.saturating_sub(hw), area.y, hw, 1),
            );
        }
    }
}

/// Centralized, horizontally aligned and centered footer action bar.
/// Uses the exact same shared navigation-strip shell (`draw_nav_strip_shell`) as the top header.
pub fn draw_footer_bar(
    frame: &mut Frame<'_>,
    app: &mut App,
    area: Rect,
    items: &[ToolbarItem<'_>],
) {
    if area.height == 0 || area.width == 0 {
        return;
    }
    let t = app.theme.clone();
    let btn_y = draw_nav_strip_shell(frame, &t, area, true);

    let (pad, gap, sep_w) = {
        let wide = measure_toolbar(items, 4, SPACE_STANDARD, 3);
        if wide <= area.width.saturating_sub(2) {
            (4_u16, SPACE_STANDARD, 3_u16)
        } else {
            let med = measure_toolbar(items, 2, SPACE_COMPACT, 1);
            if med <= area.width.saturating_sub(2) {
                (2_u16, SPACE_COMPACT, 1_u16)
            } else {
                (1_u16, SPACE_COMPACT, 1_u16)
            }
        }
    };

    let total_w = measure_toolbar(items, pad, gap, sep_w).min(area.width);
    let mut x = area.x + area.width.saturating_sub(total_w) / 2;
    let max_x = area.x.saturating_add(area.width);

    for (idx, item) in items.iter().enumerate() {
        match item {
            ToolbarItem::Separator => {
                if x + sep_w <= max_x {
                    let s = if sep_w >= 3 { " │ " } else { "│" };
                    frame.render_widget(
                        Paragraph::new(s)
                            .style(Style::default().fg(t.separator).bg(t.surface_primary)),
                        Rect::new(x, btn_y, sep_w, 1),
                    );
                    x = x.saturating_add(sep_w);
                }
            }
            ToolbarItem::Button(spec) => {
                let w = (spec.label.chars().count() as u16 + pad).min(max_x.saturating_sub(x));
                if w == 0 {
                    break;
                }
                draw_button(
                    frame,
                    app,
                    Rect::new(x, btn_y, w, 1),
                    spec.label,
                    spec.action.clone(),
                    spec.variant,
                    spec.active,
                    spec.disabled,
                );
                x = x.saturating_add(w);
                if idx + 1 < items.len()
                    && !matches!(items.get(idx + 1), Some(ToolbarItem::Separator))
                {
                    x = x.saturating_add(gap);
                }
            }
        }
    }
}

/// Unified `[ Save ]   [ Cancel ]   [ Reset ]` (or `[ Save ]   [ Cancel ]`) strip.
/// Text-only (NO icons on Save, Cancel, Reset).
#[allow(clippy::too_many_arguments)]
pub fn draw_save_cancel_reset(
    frame: &mut Frame<'_>,
    app: &mut App,
    area: Rect,
    bg: Color,
    save_action: UiAction,
    save_focused: bool,
    cancel_action: UiAction,
    cancel_focused: bool,
    reset_action: Option<UiAction>,
    status_text: Option<&str>,
) {
    if area.height == 0 || area.width < 20 {
        return;
    }
    frame.render_widget(Block::default().style(Style::default().bg(bg)), area);

    let count = if reset_action.is_some() { 3_u16 } else { 2_u16 };
    let btn_w = 14_u16.min(area.width.saturating_sub(6) / count);
    let gap = 3_u16;
    let total_w = btn_w * count + gap * (count - 1);
    let mut x = area.x + area.width.saturating_sub(total_w) / 2;
    let btn_y = area.y;

    draw_button(
        frame,
        app,
        Rect::new(x, btn_y, btn_w, 1),
        "Save",
        save_action,
        ButtonVariant::Primary,
        save_focused,
        false,
    );
    x += btn_w + gap;

    draw_button(
        frame,
        app,
        Rect::new(x, btn_y, btn_w, 1),
        "Cancel",
        cancel_action,
        ButtonVariant::Secondary,
        cancel_focused,
        false,
    );

    if let Some(reset) = reset_action {
        x += btn_w + gap;
        draw_button(
            frame,
            app,
            Rect::new(x, btn_y, btn_w, 1),
            "Reset",
            reset,
            ButtonVariant::Secondary,
            false,
            false,
        );
    }

    if let Some(msg) = status_text
        && !msg.is_empty()
        && area.height >= 2
    {
        let status_y = if area.height >= 3 {
            btn_y + 2
        } else {
            btn_y + 1
        };
        frame.render_widget(
            Paragraph::new(app.theme.format_status_line(msg))
                .alignment(Alignment::Center)
                .style(Style::default().bg(bg)),
            Rect::new(area.x, status_y, area.width, 1),
        );
    }
}

fn measure_toolbar(items: &[ToolbarItem<'_>], pad: u16, gap: u16, sep_w: u16) -> u16 {
    let mut width = 0_u16;
    for (idx, item) in items.iter().enumerate() {
        match item {
            ToolbarItem::Separator => width = width.saturating_add(sep_w),
            ToolbarItem::Button(spec) => {
                width = width.saturating_add(spec.label.chars().count() as u16 + pad);
                if idx + 1 < items.len()
                    && !matches!(items.get(idx + 1), Some(ToolbarItem::Separator))
                {
                    width = width.saturating_add(gap);
                }
            }
        }
    }
    width
}

pub fn draw_horizontal_rule(frame: &mut Frame<'_>, theme: &Theme, area: Rect, bg: Color) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let line = "─".repeat(area.width as usize);
    frame.render_widget(
        Paragraph::new(line).style(Style::default().fg(theme.border).bg(bg)),
        area,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn draw_text_input(
    frame: &mut Frame<'_>,
    app: &mut App,
    area: Rect,
    label: &str,
    value: &str,
    placeholder: &str,
    field_index: usize,
    focused: bool,
    label_width: u16,
) {
    if area.width < 10 || area.height == 0 {
        return;
    }
    let lw = label_width.min(area.width / 2);
    let label_area = Rect::new(area.x, area.y, lw, 1);
    let box_area = Rect::new(area.x + lw, area.y, area.width.saturating_sub(lw), 1);

    let hitbox_idx = app.hitboxes.len();
    let hovered = app
        .mouse_position
        .is_some_and(|(x, y)| rect_contains(box_area, x, y));
    app.hitboxes.push(HitBox {
        area: box_area,
        action: UiAction::FocusField(field_index),
    });
    let active = focused || app.keyboard_focus == Some(hitbox_idx);
    let t = &app.theme;

    frame.render_widget(
        Paragraph::new(format!("{label}:")).style(
            Style::default()
                .fg(if active {
                    t.text_primary
                } else {
                    t.text_secondary
                })
                .bg(t.surface_primary)
                .add_modifier(if active {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        ),
        label_area,
    );

    let bg = if active {
        t.surface_active
    } else if hovered {
        t.surface_hover
    } else {
        t.bg_main
    };

    let inner_w = box_area.width.saturating_sub(4) as usize;
    let line = if value.is_empty() && !active {
        let shown = truncate(placeholder, inner_w);
        let pad = " ".repeat(inner_w.saturating_sub(shown.chars().count()));
        Line::from(vec![
            Span::styled("  ", Style::default().bg(bg)),
            Span::styled(shown, Style::default().fg(t.text_muted).bg(bg)),
            Span::styled(pad, Style::default().bg(bg)),
            Span::styled("  ", Style::default().bg(bg)),
        ])
    } else if active {
        let (before, after) = slice_with_cursor(value, app.form_cursor, inner_w.saturating_sub(1));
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

/// Returns `(before_cursor, after_cursor)` clipped cleanly to at most `max_chars` characters,
/// keeping the cursor position always visible inside the input window.
pub fn slice_with_cursor(
    value: &str,
    cursor_char_idx: usize,
    max_chars: usize,
) -> (String, String) {
    if max_chars == 0 {
        return (String::new(), String::new());
    }
    let chars: Vec<char> = value.chars().collect();
    let len = chars.len();
    let cur = cursor_char_idx.min(len);
    let start = if len <= max_chars {
        0
    } else if cur >= max_chars {
        (cur - max_chars + 1).min(len.saturating_sub(max_chars))
    } else {
        0
    };
    let end = (start + max_chars).min(len);
    let before: String = chars[start..cur.clamp(start, end)].iter().collect();
    let after: String = chars[cur.clamp(start, end)..end].iter().collect();
    (before, after)
}

#[allow(clippy::too_many_arguments)]
pub fn draw_dropdown_field(
    frame: &mut Frame<'_>,
    app: &mut App,
    area: Rect,
    label: &str,
    value: &str,
    value_color: Color,
    action: UiAction,
    focused: bool,
    locked: bool,
    label_width: u16,
) -> Rect {
    if area.width < 10 || area.height == 0 {
        return Rect::default();
    }
    let lw = label_width.min(area.width / 2);
    let label_area = Rect::new(area.x, area.y, lw, 1);
    let box_area = Rect::new(area.x + lw, area.y, area.width.saturating_sub(lw), 1);

    let (hovered, active) = if locked {
        (false, false)
    } else {
        let hitbox_idx = app.hitboxes.len();
        app.hitboxes.push(HitBox {
            area: box_area,
            action,
        });
        let hov = app
            .mouse_position
            .is_some_and(|(x, y)| rect_contains(box_area, x, y));
        (hov, focused || app.keyboard_focus == Some(hitbox_idx))
    };
    let t = &app.theme;

    frame.render_widget(
        Paragraph::new(format!("{label}:")).style(
            Style::default()
                .fg(if active {
                    t.text_primary
                } else {
                    t.text_secondary
                })
                .bg(t.surface_primary)
                .add_modifier(if active {
                    Modifier::BOLD
                } else {
                    Modifier::empty()
                }),
        ),
        label_area,
    );

    let bg = if locked {
        t.surface_raised
    } else if active {
        t.surface_active
    } else if hovered {
        t.surface_hover
    } else {
        t.bg_main
    };
    let chevron = if locked { " " } else { "▾" };
    let inner_w = box_area.width.saturating_sub(6) as usize;
    let shown = truncate(value, inner_w);
    let pad = " ".repeat(inner_w.saturating_sub(shown.chars().count()));

    // Clean flat dropdown surface with consistent horizontal padding (no vertical side bars)
    let line = Line::from(vec![
        Span::styled("  ", Style::default().bg(bg)),
        Span::styled(
            shown,
            Style::default()
                .fg(value_color)
                .bg(bg)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(pad, Style::default().bg(bg)),
        Span::styled(
            format!(" {chevron}  "),
            Style::default()
                .fg(if active {
                    t.accent_primary
                } else {
                    t.text_secondary
                })
                .bg(bg),
        ),
    ]);
    frame.render_widget(Paragraph::new(line), box_area);
    box_area
}

#[allow(clippy::too_many_arguments)]
pub fn draw_date_field(
    frame: &mut Frame<'_>,
    app: &mut App,
    area: Rect,
    label: &str,
    value: &str,
    placeholder: &str,
    field_index: usize,
    calendar_action: UiAction,
    focused: bool,
    label_width: u16,
) {
    if area.width < 16 || area.height == 0 {
        return;
    }
    let cal_btn_w = 8_u16;
    let input_area = Rect::new(area.x, area.y, area.width.saturating_sub(cal_btn_w + 1), 1);
    let cal_area = Rect::new(
        area.x + area.width.saturating_sub(cal_btn_w),
        area.y,
        cal_btn_w,
        1,
    );
    draw_text_input(
        frame,
        app,
        input_area,
        label,
        value,
        placeholder,
        field_index,
        focused,
        label_width,
    );
    draw_button(
        frame,
        app,
        cal_area,
        &icons::with_icon(icons::CALENDAR, "Cal"),
        calendar_action,
        ButtonVariant::Secondary,
        false,
        false,
    );
}

pub fn draw_dropdown_popup(
    frame: &mut Frame<'_>,
    app: &mut App,
    screen: Rect,
    title: &str,
    items: &[(String, Color, UiAction)],
) {
    let max_label = items
        .iter()
        .map(|(l, _, _)| l.chars().count())
        .max()
        .unwrap_or(14) as u16;
    let desired_w = (max_label + 8)
        .clamp(22, 44)
        .min(screen.width.saturating_sub(2));
    let desired_h = (items.len() as u16 + 2)
        .min(12)
        .min(screen.height.saturating_sub(2));

    let area = if let Some(anchor) = app.dropdown_anchor {
        let w = anchor
            .width
            .max(desired_w)
            .min(screen.width.saturating_sub(2));
        let x = anchor.x.min(screen.x + screen.width.saturating_sub(w));
        let below_y = anchor.y.saturating_add(1);
        let y = if below_y + desired_h <= screen.y + screen.height {
            below_y
        } else {
            anchor.y.saturating_sub(desired_h).max(screen.y)
        };
        Rect::new(x, y, w, desired_h)
    } else {
        centered_rect(screen, desired_w, desired_h)
    };

    let t = app.theme.clone();
    app.popup_area = area;
    frame.render_widget(Clear, area);
    frame.render_widget(t.dialog_block(format!(" {title} "), t.separator), area);

    let visible = area.height.saturating_sub(2) as usize;
    if visible == 0 || items.is_empty() {
        return;
    }
    let start = app
        .popup_selection
        .saturating_sub(visible.saturating_sub(1));

    for (offset, (idx, (label, color, action))) in items
        .iter()
        .enumerate()
        .skip(start)
        .take(visible)
        .enumerate()
    {
        let row_rect = Rect::new(
            area.x + 1,
            area.y + 1 + offset as u16,
            area.width.saturating_sub(2),
            1,
        );
        let hovered = app
            .mouse_position
            .is_some_and(|(x, y)| rect_contains(row_rect, x, y));
        app.hitboxes.push(HitBox {
            area: row_rect,
            action: action.clone(),
        });
        let selected = idx == app.popup_selection;
        let bg = if hovered {
            t.surface_hover
        } else if selected {
            t.surface_active
        } else {
            t.surface_primary
        };
        let prefix = if selected { "› " } else { "  " };
        let text = truncate(label, row_rect.width.saturating_sub(3) as usize);
        let line = Line::from(vec![
            Span::styled(prefix, Style::default().fg(t.accent_primary).bg(bg)),
            Span::styled(
                text,
                Style::default()
                    .fg(if hovered { t.text_bright } else { *color })
                    .bg(bg)
                    .add_modifier(if selected || hovered {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            ),
        ]);
        frame.render_widget(
            Paragraph::new(line).style(Style::default().bg(bg)),
            row_rect,
        );
    }
}

#[derive(Debug, Clone)]
pub struct TableColumn<'a> {
    pub title: &'a str,
    pub constraint: Constraint,
    pub align: Alignment,
}

#[derive(Debug, Clone)]
pub struct TableCell {
    pub text: String,
    pub color: Color,
    pub bold: bool,
}

impl TableCell {
    pub fn new(text: impl Into<String>, color: Color) -> Self {
        Self {
            text: text.into(),
            color,
            bold: false,
        }
    }

    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
}

#[derive(Debug, Clone)]
pub struct SectionHeader<'a> {
    pub title: &'a str,
    pub title_color: Color,
    pub amount: Option<(&'a str, Color)>,
}

/// Renders `"Label: Value"` pairs with tight colon-value alignment and clean hanging
/// indentation when long values wrap across multiple lines. Never drops wrapped text to column 0.
pub fn draw_key_value_lines(
    frame: &mut Frame<'_>,
    theme: &Theme,
    area: Rect,
    bg: Color,
    items: &[(&str, String, Color, bool)],
) -> u16 {
    if area.width < 8 || area.height == 0 {
        return 0;
    }
    let mut y = area.y;
    let max_y = area.y + area.height;
    for (label, value, value_color, bold) in items {
        if y >= max_y {
            break;
        }
        let prefix = format!("{label}: ");
        let prefix_len = prefix.chars().count();
        let avail_first = (area.width as usize).saturating_sub(prefix_len).max(6);
        let indent = prefix_len.min((area.width as usize) / 2);
        let avail_cont = (area.width as usize).saturating_sub(indent).max(6);

        let wrapped = wrap_words(value, avail_first, avail_cont);
        let val_style = Style::default()
            .fg(*value_color)
            .bg(bg)
            .add_modifier(if *bold {
                Modifier::BOLD
            } else {
                Modifier::empty()
            });

        for (line_idx, segment) in wrapped.into_iter().enumerate() {
            if y >= max_y {
                break;
            }
            let line = if line_idx == 0 {
                Line::from(vec![
                    Span::styled(
                        prefix.clone(),
                        Style::default().fg(theme.text_secondary).bg(bg),
                    ),
                    Span::styled(segment, val_style),
                ])
            } else {
                Line::from(vec![
                    Span::styled(" ".repeat(indent), Style::default().bg(bg)),
                    Span::styled(segment, val_style),
                ])
            };
            frame.render_widget(
                Paragraph::new(line).style(Style::default().bg(bg)),
                Rect::new(area.x, y, area.width, 1),
            );
            y += 1;
        }
    }
    y.saturating_sub(area.y)
}

fn wrap_words(text: &str, first_w: usize, cont_w: usize) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut limit = first_w.max(1);

    for word in text.split_whitespace() {
        let wlen = word.chars().count();
        if current.is_empty() {
            if wlen <= limit {
                current.push_str(word);
            } else {
                let mut chars = word.chars().peekable();
                while chars.peek().is_some() {
                    let chunk: String = chars.by_ref().take(limit).collect();
                    if chars.peek().is_some() {
                        lines.push(chunk);
                        limit = cont_w.max(1);
                    } else {
                        current = chunk;
                    }
                }
            }
        } else if current.chars().count() + 1 + wlen <= limit {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(current);
            limit = cont_w.max(1);
            if wlen <= limit {
                current = word.to_string();
            } else {
                current = String::new();
                let mut chars = word.chars().peekable();
                while chars.peek().is_some() {
                    let chunk: String = chars.by_ref().take(limit).collect();
                    if chars.peek().is_some() {
                        lines.push(chunk);
                    } else {
                        current = chunk;
                    }
                }
            }
        }
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

/// Reusable aligned-column financial table whose section title is integrated directly
/// into the OUTER panel top border (no nested borders or duplicate horizontal lines),
/// with an optional separated period total centered cleanly beneath the top border.
#[allow(clippy::too_many_arguments)]
pub fn draw_financial_table<F>(
    frame: &mut Frame<'_>,
    app: &mut App,
    area: Rect,
    header: Option<SectionHeader<'_>>,
    focused: bool,
    columns: &[TableColumn<'_>],
    rows: &[Vec<TableCell>],
    selection: usize,
    empty_message: &str,
    row_action: F,
) where
    F: Fn(usize) -> UiAction,
{
    let t = app.theme.clone();
    let amount_banner = if let Some(h) = header {
        let border_title = Line::from(Span::styled(
            format!(" {} ", h.title),
            Style::default()
                .fg(h.title_color)
                .add_modifier(Modifier::BOLD),
        ));
        let mut block = t.panel_block(border_title, true);
        if focused {
            block = block.border_style(Style::default().fg(t.separator));
        }
        frame.render_widget(block, area);
        h.amount.map(|(amt, col)| (amt.to_string(), col))
    } else {
        frame.render_widget(t.plain_panel_block(focused), area);
        None
    };

    let pad_x = if area.width >= 44 { PAD_PANEL_X } else { 1 };
    let inner = inset_rect(area, pad_x, PAD_PANEL_Y);
    if inner.width < 6 || inner.height < 3 {
        return;
    }

    let table_top_y = if let Some((amt, amt_color)) = amount_banner {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                amt,
                Style::default()
                    .fg(amt_color)
                    .bg(t.surface_primary)
                    .add_modifier(Modifier::BOLD),
            )))
            .alignment(Alignment::Center)
            .style(Style::default().bg(t.surface_primary)),
            Rect::new(inner.x, inner.y, inner.width, 1),
        );
        if inner.height >= 6 {
            inner.y + 2
        } else {
            inner.y + 1
        }
    } else {
        inner.y
    };

    let avail_h = (inner.y + inner.height).saturating_sub(table_top_y);
    if avail_h < 3 {
        return;
    }

    let body_capacity = avail_h.saturating_sub(2) as usize;
    let has_scrollbar = rows.len() > body_capacity;
    let content_w = if has_scrollbar {
        inner.width.saturating_sub(2)
    } else {
        inner.width
    };
    let constraints: Vec<Constraint> = columns.iter().map(|c| c.constraint).collect();
    let col_spacing: u16 = if content_w >= 56 { 2 } else { 1 };

    // Column headers
    let header_area = Rect::new(inner.x, table_top_y, content_w, 1);
    let col_rects = Layout::default()
        .direction(Direction::Horizontal)
        .spacing(col_spacing)
        .constraints(constraints.clone())
        .split(header_area);

    for (col, col_rect) in columns.iter().zip(col_rects.iter()) {
        frame.render_widget(
            Paragraph::new(truncate(col.title, col_rect.width as usize))
                .alignment(col.align)
                .style(
                    Style::default()
                        .fg(t.text_secondary)
                        .bg(t.surface_primary)
                        .add_modifier(Modifier::BOLD),
                ),
            *col_rect,
        );
    }

    // Rule beneath column headers
    draw_horizontal_rule(
        frame,
        &t,
        Rect::new(inner.x, table_top_y + 1, inner.width, 1),
        t.surface_primary,
    );

    let body_y = table_top_y + 2;
    if rows.is_empty() {
        let mid_y = body_y + (body_capacity as u16) / 2;
        frame.render_widget(
            Paragraph::new(empty_message)
                .alignment(Alignment::Center)
                .style(Style::default().fg(t.text_muted).bg(t.surface_primary)),
            Rect::new(inner.x, mid_y, inner.width, 1),
        );
        return;
    }

    let clamped_sel = selection.min(rows.len().saturating_sub(1));
    let start = if clamped_sel >= body_capacity {
        clamped_sel + 1 - body_capacity
    } else {
        0
    };

    for (screen_idx, row) in rows.iter().skip(start).take(body_capacity).enumerate() {
        let data_idx = start + screen_idx;
        let y = body_y + screen_idx as u16;
        let full_row = Rect::new(inner.x, y, content_w, 1);

        let hovered = app
            .mouse_position
            .is_some_and(|(x, py)| rect_contains(full_row, x, py));
        app.hitboxes.push(HitBox {
            area: full_row,
            action: row_action(data_idx),
        });

        let selected = focused && data_idx == clamped_sel;
        let row_bg = if hovered {
            t.surface_hover
        } else if selected {
            t.surface_active
        } else {
            t.surface_primary
        };

        frame.render_widget(
            Block::default().style(Style::default().bg(row_bg)),
            full_row,
        );

        let row_cols = Layout::default()
            .direction(Direction::Horizontal)
            .spacing(col_spacing)
            .constraints(constraints.clone())
            .split(full_row);

        for ((col, col_rect), cell) in columns.iter().zip(row_cols.iter()).zip(row.iter()) {
            let fg = if hovered && cell.color == t.text_primary {
                t.text_bright
            } else {
                cell.color
            };
            let mut style = Style::default().fg(fg).bg(row_bg);
            if cell.bold || selected {
                style = style.add_modifier(Modifier::BOLD);
            }
            frame.render_widget(
                Paragraph::new(truncate(&cell.text, col_rect.width as usize))
                    .alignment(col.align)
                    .style(style),
                *col_rect,
            );
        }
    }

    if has_scrollbar && body_capacity > 0 {
        let sb_x = inner.x + inner.width - 1;
        let thumb_h = ((body_capacity * body_capacity) / rows.len()).max(1);
        let max_scroll = rows.len().saturating_sub(body_capacity).max(1);
        let thumb_top = (start * body_capacity.saturating_sub(thumb_h)) / max_scroll;
        for row_off in 0..body_capacity {
            let is_thumb = row_off >= thumb_top && row_off < thumb_top + thumb_h;
            frame.render_widget(
                Paragraph::new(if is_thumb { "┃" } else { "│" }).style(
                    Style::default()
                        .fg(if is_thumb { t.separator } else { t.border })
                        .bg(t.surface_primary),
                ),
                Rect::new(sb_x, body_y + row_off as u16, 1, 1),
            );
        }
    }
}

pub fn draw_summary_card(
    frame: &mut Frame<'_>,
    theme: &Theme,
    area: Rect,
    label: &str,
    value: &str,
    value_color: Color,
) {
    if area.width < 6 || area.height < 2 {
        return;
    }
    if area.height >= 4 {
        let block = theme.card_block();
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let max_w = inner.width as usize;
        let text = vec![
            Line::from(Span::styled(
                truncate(label, max_w),
                Style::default()
                    .fg(theme.text_secondary)
                    .bg(theme.surface_raised),
            )),
            Line::from(Span::styled(
                truncate(value, max_w),
                Style::default()
                    .fg(value_color)
                    .bg(theme.surface_raised)
                    .add_modifier(Modifier::BOLD),
            )),
        ];
        frame.render_widget(
            Paragraph::new(text)
                .alignment(Alignment::Center)
                .style(Style::default().bg(theme.surface_raised)),
            inner,
        );
    } else {
        frame.render_widget(
            Block::default().style(Style::default().bg(theme.surface_raised)),
            area,
        );
        let max_w = area.width.saturating_sub(2) as usize;
        let text = vec![
            Line::from(Span::styled(
                truncate(label, max_w),
                Style::default()
                    .fg(theme.text_secondary)
                    .bg(theme.surface_raised),
            )),
            Line::from(Span::styled(
                truncate(value, max_w),
                Style::default()
                    .fg(value_color)
                    .bg(theme.surface_raised)
                    .add_modifier(Modifier::BOLD),
            )),
        ];
        frame.render_widget(
            Paragraph::new(text)
                .alignment(Alignment::Center)
                .style(Style::default().bg(theme.surface_raised)),
            Rect::new(
                area.x + 1,
                area.y,
                area.width.saturating_sub(2),
                area.height,
            ),
        );
    }
}

/// Minimal unified status bar (`[√]`, `[!]`, `[×]` using theme accents).
/// Reserves row 0 as clear breathing space when given 2 rows so text never touches footer buttons.
pub fn draw_notification_bar(frame: &mut Frame<'_>, app: &App, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let t = &app.theme;
    frame.render_widget(Block::default().style(Style::default().bg(t.bg_main)), area);
    let text_rect = Rect::new(
        area.x,
        area.y + area.height.saturating_sub(1),
        area.width,
        1,
    );

    let show_status =
        !app.status.is_empty() && !(app.is_in_settings() && app.status == app.settings_status);

    if show_status {
        let mut line = t.format_status_line(&app.status);
        if let Some(reminder) = &app.reminder {
            line.spans
                .push(Span::styled("   │   ", Style::default().fg(t.separator)));
            line.spans.push(Span::styled(
                format!("[!] {reminder}"),
                Style::default().fg(t.debt_warning),
            ));
        }
        frame.render_widget(
            Paragraph::new(line)
                .alignment(Alignment::Center)
                .style(Style::default().bg(t.bg_main)),
            text_rect,
        );
    } else if let Some(reminder) = &app.reminder {
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled(
                format!("[!] {reminder}"),
                Style::default().fg(t.debt_warning),
            )))
            .alignment(Alignment::Center)
            .style(Style::default().bg(t.bg_main)),
            text_rect,
        );
    }
}

/// Computes a safe fixed-width `Constraint` for aligned monetary columns so that
/// currency prefixes and right-aligned numbers never clip or destabilise sibling columns.
pub fn amount_column_constraint(spec: MoneyColumnSpec, min_w: u16, max_w: u16) -> Constraint {
    let needed = (spec.total_width() as u16).clamp(min_w, max_w.max(min_w));
    Constraint::Length(needed)
}

pub fn truncate(value: &str, max_width: usize) -> String {
    if max_width == 0 {
        return String::new();
    }
    if UnicodeWidthStr::width(value) <= max_width {
        return value.to_string();
    }
    if max_width == 1 {
        return "…".to_string();
    }
    let target = max_width - 1;
    let mut out = String::new();
    let mut used = 0_usize;
    for ch in value.chars() {
        let cw = UnicodeWidthChar::width(ch).unwrap_or(0);
        if used + cw > target {
            break;
        }
        out.push(ch);
        used += cw;
    }
    out.push('…');
    out
}

pub fn visible_tail(value: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    if value.chars().count() <= width {
        value.to_string()
    } else if width == 1 {
        "…".to_string()
    } else {
        let tail: String = value
            .chars()
            .rev()
            .take(width - 1)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        format!("…{tail}")
    }
}

pub fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    )
}

pub fn inset_rect(area: Rect, horizontal: u16, vertical: u16) -> Rect {
    Rect::new(
        area.x.saturating_add(horizontal),
        area.y.saturating_add(vertical),
        area.width.saturating_sub(horizontal.saturating_mul(2)),
        area.height.saturating_sub(vertical.saturating_mul(2)),
    )
}
