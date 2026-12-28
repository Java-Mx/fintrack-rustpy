use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
};

use crate::{
    app::{
        App, CURRENCIES, DATE_FORMATS, DebtFilter, HitBox, SettingsSection, TransactionFilter,
        UiAction, rect_contains,
    },
    finance::currency_symbol,
    keybindings::BindableAction,
    ui::{
        components::{
            ButtonVariant, TableCell, TableColumn, centered_rect, dim_backdrop, draw_button,
            draw_financial_table, draw_horizontal_rule, draw_key_value_lines,
            draw_save_cancel_reset, inset_rect, truncate,
        },
        theme::{
            PAD_PANEL_X, PAD_PANEL_Y, PAD_PREVIEW_X, SPACE_BUTTON_GAP, Theme, ThemeColorSlot,
            ThemePreset, color_to_hex,
        },
    },
    updater::{CURRENT_VERSION, UpdatePhase, format_bytes},
};

#[derive(Clone, Copy)]
enum MenuRow {
    Group(&'static str),
    Item(SettingsSection),
}

fn section_supports_reset(section: SettingsSection) -> bool {
    matches!(
        section,
        SettingsSection::GeneralPreferences
            | SettingsSection::Currency
            | SettingsSection::DateTime
            | SettingsSection::Appearance
            | SettingsSection::KeyboardShortcuts
            | SettingsSection::MouseSettings
            | SettingsSection::NavigationPreferences
            | SettingsSection::TransactionPreferences
            | SettingsSection::ReminderSettings
    )
}

/// Centered modal overlay for Settings (substantially smaller than the full viewport).
/// Dims the underlying screen, traps mouse/focus inside the modal, and uses the single
/// shared two-panel Settings component.
pub fn draw_modal(frame: &mut Frame<'_>, app: &mut App, screen: Rect) {
    dim_backdrop(frame, screen);
    app.hitboxes.clear();
    app.hovered_tooltip = None;

    let t = app.theme.clone();
    let modal_w = (screen.width * 82 / 100)
        .clamp(74, 114)
        .min(screen.width.saturating_sub(2));
    let modal_h = (screen.height * 86 / 100)
        .clamp(22, 36)
        .min(screen.height.saturating_sub(2));
    let modal = centered_rect(screen, modal_w, modal_h);

    frame.render_widget(Clear, modal);
    frame.render_widget(t.dialog_block(" SETTINGS ", t.separator), modal);

    let inner = inset_rect(modal, if modal.width >= 80 { 2 } else { 1 }, 1);
    draw(frame, app, inner);
}

pub fn draw(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    if area.width < 32 || area.height < 8 {
        return;
    }

    let left_w = if area.width >= 92 {
        26
    } else if area.width >= 76 {
        23
    } else {
        20
    };

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(left_w),
            Constraint::Length(1),
            Constraint::Min(26),
        ])
        .split(area);

    app.settings_menu_area = cols[0];
    draw_left_nav(frame, app, cols[0]);
    draw_right_content(frame, app, cols[2]);
}

fn build_menu_rows() -> Vec<MenuRow> {
    let mut rows = Vec::new();
    let mut last_group = "";
    for section in SettingsSection::ALL {
        let group = section.group();
        if group != last_group {
            rows.push(MenuRow::Group(group));
            last_group = group;
        }
        rows.push(MenuRow::Item(section));
    }
    rows
}

fn draw_left_nav(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    let t = app.theme.clone();
    frame.render_widget(
        t.panel_block(
            Line::from(Span::styled(
                " CATEGORIES ",
                Style::default()
                    .fg(t.text_primary)
                    .add_modifier(Modifier::BOLD),
            )),
            true,
        ),
        area,
    );

    let pad_x = if area.width >= 24 { PAD_PANEL_X } else { 1 };
    let inner = inset_rect(area, pad_x, PAD_PANEL_Y);
    if inner.width < 6 || inner.height < 2 {
        return;
    }

    let rows = build_menu_rows();
    let active_row_idx = rows
        .iter()
        .position(|r| matches!(r, MenuRow::Item(s) if *s == app.settings_section))
        .unwrap_or(0);

    let visible = inner.height as usize;
    let start = if active_row_idx >= visible {
        active_row_idx + 1 - visible
    } else {
        0
    };

    for (screen_idx, row) in rows.iter().skip(start).take(visible).enumerate() {
        let y = inner.y + screen_idx as u16;
        let row_rect = Rect::new(inner.x, y, inner.width, 1);
        match *row {
            MenuRow::Group(name) => {
                frame.render_widget(
                    Paragraph::new(format!(" {name}")).style(
                        Style::default()
                            .fg(t.text_muted)
                            .bg(t.surface_primary)
                            .add_modifier(Modifier::BOLD),
                    ),
                    row_rect,
                );
            }
            MenuRow::Item(section) => {
                let hovered = app
                    .mouse_position
                    .is_some_and(|(x, py)| rect_contains(row_rect, x, py));
                let hitbox_idx = app.hitboxes.len();
                let kf = app.keyboard_focus == Some(hitbox_idx);
                app.hitboxes.push(HitBox {
                    area: row_rect,
                    action: UiAction::SelectSettingsSection(section),
                });
                let selected = app.settings_section == section;
                let bg = if hovered {
                    t.surface_hover
                } else if selected || kf {
                    t.surface_active
                } else {
                    t.surface_primary
                };
                let fg = if hovered {
                    t.text_bright
                } else if selected || kf {
                    t.accent_primary
                } else {
                    t.text_secondary
                };
                let show_dot = section == SettingsSection::Updates && app.updater.indicator_unread;
                let max_lbl = if show_dot {
                    inner.width.saturating_sub(5) as usize
                } else {
                    inner.width.saturating_sub(3) as usize
                };
                let mut spans = vec![
                    Span::styled("  ", Style::default().bg(bg)),
                    Span::styled(
                        truncate(section.label(), max_lbl),
                        Style::default()
                            .fg(fg)
                            .bg(bg)
                            .add_modifier(if selected || hovered || kf {
                                Modifier::BOLD
                            } else {
                                Modifier::empty()
                            }),
                    ),
                ];
                if show_dot {
                    spans.push(Span::styled(
                        " •",
                        Style::default()
                            .fg(t.accent_primary)
                            .bg(bg)
                            .add_modifier(Modifier::BOLD),
                    ));
                }
                let line = Line::from(spans);
                frame.render_widget(
                    Paragraph::new(line).style(Style::default().bg(bg)),
                    row_rect,
                );
            }
        }
    }
}

fn draw_right_content(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    let t = app.theme.clone();
    let title = format!(
        " {}  ·  {} ",
        app.settings_section.group(),
        app.settings_section.label()
    );
    frame.render_widget(
        t.panel_block(
            Line::from(Span::styled(
                title,
                Style::default()
                    .fg(t.text_primary)
                    .add_modifier(Modifier::BOLD),
            )),
            true,
        ),
        area,
    );

    let pad_x = if area.width >= 56 { 3 } else { PAD_PANEL_X };
    let inner = inset_rect(area, pad_x, PAD_PANEL_Y);
    if inner.width < 16 || inner.height < 6 {
        return;
    }

    let top_pad = u16::from(inner.height >= 20);
    let footer_h = if inner.height >= 18 { 5 } else { 4 };
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(top_pad),
            Constraint::Min(4),
            Constraint::Length(footer_h),
        ])
        .split(inner);

    let body = chunks[1];
    let footer = chunks[2];

    match app.settings_section {
        SettingsSection::GeneralPreferences => draw_general(frame, app, body),
        SettingsSection::Currency => draw_currency(frame, app, body),
        SettingsSection::DateTime => draw_date_time(frame, app, body),
        SettingsSection::Appearance => draw_appearance(frame, app, body),
        SettingsSection::KeyboardShortcuts => draw_keyboard_shortcuts(frame, app, body),
        SettingsSection::MouseSettings => draw_mouse_settings(frame, app, body),
        SettingsSection::NavigationPreferences => draw_navigation_prefs(frame, app, body),
        SettingsSection::Categories => draw_categories(frame, app, body),
        SettingsSection::TransactionPreferences => draw_transaction_prefs(frame, app, body),
        SettingsSection::ReminderSettings => draw_reminders(frame, app, body),
        SettingsSection::DatabaseInfo => draw_database_info(frame, app, body),
        SettingsSection::Backup => draw_backup(frame, app, body),
        SettingsSection::Restore => draw_restore(frame, app, body),
        SettingsSection::Export => draw_export(frame, app, body),
        SettingsSection::Updates => draw_updates(frame, app, body),
        SettingsSection::About => draw_about(frame, &app.theme, body),
    }

    let t_now = app.theme.clone();
    draw_horizontal_rule(
        frame,
        &t_now,
        Rect::new(footer.x, footer.y, footer.width, 1),
        t_now.surface_primary,
    );
    let action_y = if footer.height >= 5 {
        footer.y + 2
    } else {
        footer.y + 1
    };
    let action_area = Rect::new(
        footer.x,
        action_y,
        footer.width,
        (footer.y + footer.height).saturating_sub(action_y),
    );
    let reset_action = if section_supports_reset(app.settings_section) {
        Some(UiAction::ResetSettingsSection)
    } else {
        None
    };
    let status_owned = if !app.settings_status.is_empty() {
        app.settings_status.clone()
    } else if app.settings_dirty {
        "Warning: UNSAVED CHANGES".to_string()
    } else {
        String::new()
    };
    draw_save_cancel_reset(
        frame,
        app,
        action_area,
        t_now.surface_primary,
        UiAction::SaveSettings,
        false,
        UiAction::CancelSettings,
        false,
        reset_action,
        if status_owned.is_empty() {
            None
        } else {
            Some(status_owned.as_str())
        },
    );
}

fn draw_section_heading(
    frame: &mut Frame<'_>,
    theme: &Theme,
    area: Rect,
    heading: &str,
    subtitle: &str,
) {
    frame.render_widget(
        Paragraph::new(heading).style(
            Style::default()
                .fg(theme.text_primary)
                .bg(theme.surface_primary)
                .add_modifier(Modifier::BOLD),
        ),
        Rect::new(area.x, area.y, area.width, 1),
    );
    if area.height >= 2 {
        frame.render_widget(
            Paragraph::new(subtitle)
                .style(
                    Style::default()
                        .fg(theme.text_secondary)
                        .bg(theme.surface_primary),
                )
                .wrap(Wrap { trim: true }),
            Rect::new(area.x, area.y + 1, area.width, 1),
        );
    }
    if area.height >= 3 {
        draw_horizontal_rule(
            frame,
            theme,
            Rect::new(area.x, area.y + 2, area.width, 1),
            theme.surface_primary,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_setting_row(
    frame: &mut Frame<'_>,
    app: &mut App,
    y: u16,
    inner: Rect,
    label: &str,
    value_label: &str,
    action: UiAction,
    active: bool,
) {
    if y >= inner.y + inner.height {
        return;
    }
    let t = &app.theme;
    let btn_w = (value_label.chars().count() as u16 + 4)
        .max(16)
        .min(inner.width / 2);
    let lbl_w = inner.width.saturating_sub(btn_w + 2);
    frame.render_widget(
        Paragraph::new(truncate(label, lbl_w as usize))
            .style(Style::default().fg(t.text_primary).bg(t.surface_primary)),
        Rect::new(inner.x, y, lbl_w, 1),
    );
    draw_button(
        frame,
        app,
        Rect::new(inner.x + inner.width.saturating_sub(btn_w), y, btn_w, 1),
        value_label,
        action,
        if active {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        },
        active,
        false,
    );
}

fn draw_general(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "General Preferences",
        "Core defaults for FinTrack-Rustpy workspace behaviour",
    );
    let mut y = inner.y + 4;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Active Currency",
        &app.currency.clone(),
        UiAction::SelectSettingsSection(SettingsSection::Currency),
        false,
    );
    y += 2;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Active Theme",
        app.theme.preset.label(),
        UiAction::SelectSettingsSection(SettingsSection::Appearance),
        false,
    );
    y += 2;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Overdue & Due-Soon Reminders",
        if app.reminders_enabled {
            "Enabled"
        } else {
            "Disabled"
        },
        UiAction::ToggleReminders,
        app.reminders_enabled,
    );
    y += 2;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Hover Shortcut Hints",
        if app.show_hover_hints {
            "Enabled"
        } else {
            "Disabled"
        },
        UiAction::ToggleHoverHints,
        app.show_hover_hints,
    );
    y += 2;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Interface Density",
        if app.compact_density {
            "Compact"
        } else {
            "Comfortable"
        },
        UiAction::ToggleDensity,
        app.compact_density,
    );
}

fn draw_currency(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    let active_name = CURRENCIES
        .iter()
        .find(|(c, _)| *c == app.currency)
        .map(|(_, n)| *n)
        .unwrap_or("Custom");
    draw_section_heading(
        frame,
        &t,
        inner,
        "Currency Settings",
        &format!(
            "Current: {} ({})  ·  Symbol: {}  ·  Preview: {}",
            app.currency,
            active_name,
            currency_symbol(&app.currency),
            app.format_amount(200_000)
        ),
    );

    let grid_y = inner.y + 4;
    let gap = SPACE_BUTTON_GAP;
    let btn_w = 12_u16.min(inner.width.saturating_sub(gap * 3) / 4);

    for row in 0..2 {
        let y = grid_y + (row as u16) * 2;
        if y >= inner.y + inner.height {
            break;
        }
        let slice = &CURRENCIES[row * 4..((row + 1) * 4).min(CURRENCIES.len())];
        let total_w = btn_w * slice.len() as u16 + gap * slice.len().saturating_sub(1) as u16;
        let mut x = inner.x + inner.width.saturating_sub(total_w) / 2;
        for (code, _name) in slice {
            let is_selected = app.currency == *code;
            draw_button(
                frame,
                app,
                Rect::new(x, y, btn_w, 1),
                &format!("{code} ({})", currency_symbol(code).trim()),
                UiAction::SelectCurrency((*code).into()),
                if is_selected {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
                is_selected,
                false,
            );
            x += btn_w + gap;
        }
    }

    let opt_y = grid_y + 5;
    let format_preview = if app.currency_use_symbol {
        format!("Symbol ({}2,000.00)", currency_symbol(&app.currency).trim())
    } else {
        format!("Code ({} 2,000.00)", app.currency)
    };
    draw_setting_row(
        frame,
        app,
        opt_y,
        inner,
        "Display Format",
        &format_preview,
        UiAction::ToggleCurrencySymbol,
        app.currency_use_symbol,
    );

    if opt_y + 2 < inner.y + inner.height {
        frame.render_widget(
            Paragraph::new("Decimal Precision: 2 decimal places (exact integer minor units)")
                .style(Style::default().fg(t.text_secondary).bg(t.surface_primary)),
            Rect::new(inner.x, opt_y + 2, inner.width, 1),
        );
    }
    if opt_y + 4 < inner.y + inner.height {
        frame.render_widget(
            Paragraph::new(
                "Note: Changing the currency designation updates display labels only. Stored historical values are never exchange-rate converted.",
            )
            .style(Style::default().fg(t.debt_warning).bg(t.surface_primary))
            .wrap(Wrap { trim: true }),
            Rect::new(
                inner.x,
                opt_y + 4,
                inner.width,
                (inner.y + inner.height).saturating_sub(opt_y + 4),
            ),
        );
    }
}

fn draw_date_time(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Date & Time",
        &format!(
            "Preview: {}  ·  {}",
            app.format_date(app.now.date_naive()),
            app.format_time()
        ),
    );
    let mut y = inner.y + 4;
    for (fmt, desc) in DATE_FORMATS {
        let selected = app.date_format == fmt;
        draw_setting_row(
            frame,
            app,
            y,
            inner,
            desc,
            if selected { "Active" } else { "Select" },
            UiAction::SetDateFormat(fmt.into()),
            selected,
        );
        y += 2;
    }
    y += 1;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Clock Display",
        if app.clock_24h {
            "24-Hour (19:45)"
        } else {
            "12-Hour (07:45 PM)"
        },
        UiAction::ToggleClock24h,
        app.clock_24h,
    );
}

/// Full Appearance / Themes customisation:
/// 5 Theme Presets + 10 Customisable Color Slots + Spacious Live Theme Preview.
fn draw_appearance(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Appearance & Themes",
        &format!("Preset: {}  ·  Select a preset or colour", t.preset.label()),
    );

    let mut y = inner.y + 4;
    let max_y = inner.y + inner.height;

    // 1. Theme Presets — centered button group(s) sized to natural label widths (zero clipping!)
    if y < max_y {
        let presets = ThemePreset::ALL;
        let gap = SPACE_BUTTON_GAP;
        let widths: Vec<u16> = presets
            .iter()
            .map(|p| (p.label().chars().count() as u16 + 4).min(inner.width))
            .collect();
        let all_one_row: u16 = widths.iter().sum::<u16>() + gap * (presets.len() as u16 - 1);
        let rows: Vec<&[ThemePreset]> = if all_one_row <= inner.width {
            vec![&presets[..]]
        } else {
            vec![&presets[..3], &presets[3..]]
        };

        for row_presets in &rows {
            if y >= max_y {
                break;
            }
            let row_widths: Vec<u16> = row_presets
                .iter()
                .map(|p| (p.label().chars().count() as u16 + 4).min(inner.width))
                .collect();
            let row_w: u16 =
                row_widths.iter().sum::<u16>() + gap * (row_presets.len().saturating_sub(1) as u16);
            let mut px = inner.x + inner.width.saturating_sub(row_w) / 2;
            for (preset, &w) in row_presets.iter().zip(row_widths.iter()) {
                let clamped_w = w.min((inner.x + inner.width).saturating_sub(px));
                if clamped_w == 0 {
                    break;
                }
                let active = t.preset == *preset;
                draw_button(
                    frame,
                    app,
                    Rect::new(px, y, clamped_w, 1),
                    preset.label(),
                    UiAction::SelectThemePreset(*preset),
                    if active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    },
                    active,
                    false,
                );
                px += clamped_w + gap;
            }
            y += 1;
        }
        y += 1;
    }

    // 2. Custom Colour Slots (10 slots in a clean 2-column × 5-row grid)
    if y + 5 < max_y {
        frame.render_widget(
            Paragraph::new("CUSTOM COLOURS (click to cycle)").style(
                Style::default()
                    .fg(t.text_muted)
                    .bg(t.surface_primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Rect::new(inner.x, y, inner.width, 1),
        );
        y += 1;

        let col_gap = 2_u16;
        let col_w = inner.width.saturating_sub(col_gap) / 2;
        for row_idx in 0..5 {
            if y >= max_y {
                break;
            }
            for col_idx in 0..2 {
                let slot_idx = row_idx * 2 + col_idx;
                let slot = ThemeColorSlot::ALL[slot_idx];
                let slot_color = app.theme.slot_color(slot);
                let hex = color_to_hex(slot_color);
                let x = inner.x + (col_idx as u16) * (col_w + col_gap);
                let row_rect = Rect::new(x, y, col_w, 1);

                let hovered = app
                    .mouse_position
                    .is_some_and(|(mx, my)| rect_contains(row_rect, mx, my));
                let hb_idx = app.hitboxes.len();
                let kf = app.keyboard_focus == Some(hb_idx);
                app.hitboxes.push(HitBox {
                    area: row_rect,
                    action: UiAction::CycleThemeColor(slot),
                });

                let bg = if hovered {
                    t.surface_hover
                } else if kf {
                    t.surface_active
                } else {
                    t.surface_raised
                };
                let label_w = col_w.saturating_sub(11) as usize;
                let line = Line::from(vec![
                    Span::styled(" ██ ", Style::default().fg(slot_color).bg(bg)),
                    Span::styled(
                        format!(
                            "{:<width$}",
                            truncate(slot.label(), label_w),
                            width = label_w
                        ),
                        Style::default()
                            .fg(if hovered {
                                t.text_bright
                            } else {
                                t.text_primary
                            })
                            .bg(bg),
                    ),
                    Span::styled(
                        format!("{hex} "),
                        Style::default().fg(t.text_secondary).bg(bg),
                    ),
                ]);
                frame.render_widget(
                    Paragraph::new(line).style(Style::default().bg(bg)),
                    row_rect,
                );
            }
            y += 1;
        }
        y += 1;
    }

    // 3. Spacious Live Theme Preview with centered outer-border title & generous breathing room
    let rem_h = max_y.saturating_sub(y);
    if rem_h >= 7 {
        let preview_h = 12_u16.min(rem_h);
        let preview_area = Rect::new(inner.x, y, inner.width, preview_h);
        let preview_block = Block::default()
            .title(Line::from(Span::styled(
                " LIVE THEME PREVIEW ",
                Style::default()
                    .fg(t.accent_primary)
                    .add_modifier(Modifier::BOLD),
            )))
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(t.border))
            .style(Style::default().bg(t.bg_main));
        frame.render_widget(preview_block, preview_area);

        let p_in = inset_rect(preview_area, PAD_PREVIEW_X, 1);
        let mut py = p_in.y;
        // Clear vertical gap below the LIVE THEME PREVIEW top border
        if p_in.height >= 7 {
            py += 1;
        }
        if py < p_in.y + p_in.height {
            let b1 = Span::styled(
                "  Normal Button  ",
                Style::default().fg(t.text_primary).bg(t.surface_raised),
            );
            let b2 = Span::styled(
                "  Hovered Button  ",
                Style::default()
                    .fg(t.text_bright)
                    .bg(t.surface_hover)
                    .add_modifier(Modifier::BOLD),
            );
            let b3 = Span::styled(
                "  Selected  ",
                Style::default()
                    .fg(t.accent_primary)
                    .bg(t.surface_active)
                    .add_modifier(Modifier::BOLD),
            );
            let gap_span = Span::styled("   ", Style::default().bg(t.bg_main));
            // Responsive wrap onto 2 centered rows if terminal width is too narrow for all 3 buttons
            if p_in.width >= 53 {
                let controls_line = Line::from(vec![b1, gap_span.clone(), b2, gap_span, b3]);
                frame.render_widget(
                    Paragraph::new(controls_line)
                        .alignment(Alignment::Center)
                        .style(Style::default().bg(t.bg_main)),
                    Rect::new(p_in.x, py, p_in.width, 1),
                );
                py += 1;
            } else {
                let row1 = Line::from(vec![b1, gap_span, b2]);
                frame.render_widget(
                    Paragraph::new(row1)
                        .alignment(Alignment::Center)
                        .style(Style::default().bg(t.bg_main)),
                    Rect::new(p_in.x, py, p_in.width, 1),
                );
                py += 1;
                if py < p_in.y + p_in.height {
                    frame.render_widget(
                        Paragraph::new(Line::from(b3))
                            .alignment(Alignment::Center)
                            .style(Style::default().bg(t.bg_main)),
                        Rect::new(p_in.x, py, p_in.width, 1),
                    );
                    py += 1;
                }
            }
        }

        // Clear vertical separation between preview buttons and financial examples
        if py + 1 < p_in.y + p_in.height {
            py += 1;
        }
        let prev_nw = app.amount_spec(&[125_000, 42_000], 4).number_width;
        let kv_items = [
            (
                "Incoming",
                app.format_amount_aligned(125_000, prev_nw),
                t.incoming,
                true,
            ),
            (
                "Outgoing",
                app.format_amount_aligned(42_000, prev_nw),
                t.outgoing,
                true,
            ),
            (
                "Warning",
                "Example warning message".to_string(),
                t.debt_warning,
                true,
            ),
        ];
        let avail_h = (p_in.y + p_in.height).saturating_sub(py);
        if avail_h >= 5 {
            // Generous spacing: 1 blank row between each financial example
            for (label, value, color, bold) in kv_items {
                if py >= p_in.y + p_in.height {
                    break;
                }
                let used = draw_key_value_lines(
                    frame,
                    &t,
                    Rect::new(
                        p_in.x,
                        py,
                        p_in.width,
                        (p_in.y + p_in.height).saturating_sub(py),
                    ),
                    t.bg_main,
                    &[(label, value, color, bold)],
                );
                py = py.saturating_add(used + 1);
            }
        } else if avail_h > 0 {
            draw_key_value_lines(
                frame,
                &t,
                Rect::new(p_in.x, py, p_in.width, avail_h),
                t.bg_main,
                &kv_items,
            );
        }
    }
}

fn draw_keyboard_shortcuts(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    let banner_h = if app.shortcut_capture.is_some() { 4 } else { 2 };
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(banner_h),
            Constraint::Min(6),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    if let Some(capture) = &app.shortcut_capture {
        let mut lines = vec![Line::from(vec![
            Span::styled(
                "Listening for shortcut: ",
                Style::default()
                    .fg(t.debt_warning)
                    .bg(t.surface_raised)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                capture.action.label(),
                Style::default()
                    .fg(t.text_bright)
                    .bg(t.surface_raised)
                    .add_modifier(Modifier::BOLD),
            ),
        ])];
        if let Some(binding) = capture.candidate {
            lines.push(Line::from(vec![
                Span::styled(
                    "Current combination: ",
                    Style::default().fg(t.text_secondary).bg(t.surface_raised),
                ),
                Span::styled(
                    binding.display(),
                    Style::default()
                        .fg(if capture.conflict.is_some() {
                            t.debt_warning
                        } else {
                            t.accent_primary
                        })
                        .bg(t.surface_raised)
                        .add_modifier(Modifier::BOLD),
                ),
            ]));
        } else {
            lines.push(Line::from(Span::styled(
                "Press and hold desired key combination (Esc cancels).",
                Style::default().fg(t.text_secondary).bg(t.surface_raised),
            )));
        }
        if let Some(conflict) = &capture.conflict {
            lines.push(Line::from(Span::styled(
                format!("[!] {conflict}"),
                Style::default()
                    .fg(t.debt_warning)
                    .bg(t.surface_raised)
                    .add_modifier(Modifier::BOLD),
            )));
        } else if let Some(err) = &capture.error {
            lines.push(Line::from(Span::styled(
                format!("[!] {err}"),
                Style::default().fg(t.debt_warning).bg(t.surface_raised),
            )));
        } else if capture.candidate.is_some() {
            lines.push(Line::from(Span::styled(
                "Release keys (or press Enter) to confirm  ·  Esc cancels",
                Style::default().fg(t.accent_primary).bg(t.surface_raised),
            )));
        }
        frame.render_widget(
            Paragraph::new(lines)
                .alignment(Alignment::Center)
                .style(Style::default().bg(t.surface_raised))
                .wrap(Wrap { trim: true }),
            Rect::new(
                layout[0].x,
                layout[0].y,
                layout[0].width,
                banner_h.saturating_sub(1),
            ),
        );
    } else {
        frame.render_widget(
            Paragraph::new("Select an action, then click Change Shortcut or press Enter.")
                .style(Style::default().fg(t.text_secondary).bg(t.surface_primary))
                .wrap(Wrap { trim: true }),
            layout[0],
        );
    }

    let rows: Vec<Vec<TableCell>> = BindableAction::ALL
        .iter()
        .map(|&action| {
            let current = app.keybindings.display(action);
            let is_custom = app.keybindings.get(action) != action.default_binding();
            let key_color = if is_custom {
                t.accent_secondary
            } else {
                t.accent_primary
            };
            vec![
                TableCell::new(action.label(), t.text_primary),
                TableCell::new(current, key_color).bold(),
            ]
        })
        .collect();

    let columns = vec![
        TableColumn {
            title: "Action",
            constraint: Constraint::Min(22),
            align: Alignment::Left,
        },
        TableColumn {
            title: "Current Shortcut",
            constraint: Constraint::Length(18),
            align: Alignment::Right,
        },
    ];

    draw_financial_table(
        frame,
        app,
        layout[1],
        None,
        true,
        &columns,
        &rows,
        app.shortcut_selection,
        "No configurable shortcuts",
        UiAction::SelectShortcutRow,
    );

    let btn_y = layout[3].y;
    let b1_w = 19_u16.min(layout[3].width / 3);
    let b2_w = 18_u16.min(layout[3].width / 3);
    let b3_w = 13_u16.min(layout[3].width / 4);
    let total_w = b1_w + SPACE_BUTTON_GAP + b2_w + 3 + b3_w;
    let start_x = layout[3].x + layout[3].width.saturating_sub(total_w) / 2;
    draw_button(
        frame,
        app,
        Rect::new(start_x, btn_y, b1_w, 1),
        "Change Shortcut",
        UiAction::StartRebind,
        ButtonVariant::Primary,
        false,
        false,
    );
    draw_button(
        frame,
        app,
        Rect::new(start_x + b1_w + SPACE_BUTTON_GAP, btn_y, b2_w, 1),
        "Reset Shortcut",
        UiAction::ResetSelectedShortcut,
        ButtonVariant::Secondary,
        false,
        false,
    );
    frame.render_widget(
        Paragraph::new(" │ ").style(Style::default().fg(t.separator).bg(t.surface_primary)),
        Rect::new(start_x + b1_w + SPACE_BUTTON_GAP + b2_w, btn_y, 3, 1),
    );
    draw_button(
        frame,
        app,
        Rect::new(start_x + b1_w + SPACE_BUTTON_GAP + b2_w + 3, btn_y, b3_w, 1),
        "Reset All",
        UiAction::ResetAllShortcuts,
        ButtonVariant::Destructive,
        false,
        false,
    );
}

fn draw_mouse_settings(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Mouse Settings",
        "Pointer hover, click hit-testing, and scroll wheel",
    );
    let mut y = inner.y + 4;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Show Keyboard Shortcut on Hover",
        if app.show_hover_hints {
            "Enabled"
        } else {
            "Disabled"
        },
        UiAction::ToggleHoverHints,
        app.show_hover_hints,
    );
    y += 2;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Scroll Wheel Speed",
        &format!("{} lines / notch", app.scroll_step),
        UiAction::CycleScrollStep,
        false,
    );
    y += 3;
    if y < inner.y + inner.height {
        frame.render_widget(
            Paragraph::new(
                "Mouse capture is enabled automatically for buttons, table rows, dropdowns, and calendar dates.",
            )
            .style(Style::default().fg(t.text_muted).bg(t.surface_primary))
            .wrap(Wrap { trim: true }),
            Rect::new(inner.x, y, inner.width, 3),
        );
    }
}

fn draw_navigation_prefs(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Navigation Preferences",
        "Default sorting and list filters across workspaces",
    );
    let mut y = inner.y + 4;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Transaction Date Ordering",
        if app.sort_descending {
            "Newest First"
        } else {
            "Oldest First"
        },
        UiAction::ToggleSortOrder,
        app.sort_descending,
    );
    y += 2;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Transactions Scope",
        if app.transaction_filter == TransactionFilter::AllHistory {
            "All History"
        } else {
            "Selected Month"
        },
        UiAction::ToggleTransactionHistory,
        app.transaction_filter == TransactionFilter::AllHistory,
    );
    y += 2;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Debtors Default View",
        app.debt_filter.label(),
        UiAction::DebtFilter(if app.debt_filter == DebtFilter::Outstanding {
            DebtFilter::All
        } else {
            DebtFilter::Outstanding
        }),
        app.debt_filter == DebtFilter::Outstanding,
    );
}

fn draw_categories(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Transaction Categories",
        &format!(
            "{} configured categories · Click a chip to remove unused categories",
            app.categories.len()
        ),
    );
    let btn_y = inner.y + 4;
    let add_w = 18_u16.min(inner.width);
    let add_x = inner.x + inner.width.saturating_sub(add_w) / 2;
    draw_button(
        frame,
        app,
        Rect::new(add_x, btn_y, add_w, 1),
        "+ Add Category",
        UiAction::AddCategory,
        ButtonVariant::Primary,
        false,
        false,
    );

    let list_y = btn_y + 2;
    if list_y >= inner.y + inner.height {
        return;
    }
    if app.categories.is_empty() {
        frame.render_widget(
            Paragraph::new("No categories yet. Add categories to organise transactions.")
                .style(Style::default().fg(t.text_muted).bg(t.surface_primary)),
            Rect::new(inner.x, list_y, inner.width, 1),
        );
    } else {
        let categories = app.categories.clone();
        let mut x = inner.x;
        let mut y = list_y;
        let max_x = inner.x + inner.width;
        let max_y = inner.y + inner.height;
        for cat in categories {
            let chip = format!("{cat} ×");
            let w = (chip.chars().count() as u16 + 2).min(inner.width);
            if x + w > max_x {
                x = inner.x;
                y += 2;
            }
            if y >= max_y {
                break;
            }
            draw_button(
                frame,
                app,
                Rect::new(x, y, w, 1),
                &chip,
                UiAction::DeleteCategory(cat),
                ButtonVariant::Secondary,
                false,
                false,
            );
            x += w + 1;
        }
    }
}

fn draw_transaction_prefs(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Transaction Preferences",
        "Entry defaults and financial integrity rules",
    );
    let mut y = inner.y + 4;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Default Sort Direction",
        if app.sort_descending {
            "Newest First"
        } else {
            "Oldest First"
        },
        UiAction::ToggleSortOrder,
        app.sort_descending,
    );
    y += 3;
    if y < inner.y + inner.height {
        let items = [
            (
                "Default Description",
                "N/A".to_string(),
                t.text_primary,
                false,
            ),
            (
                "Date Handling",
                "Grouped by actual transaction date (never overwritten by current month)"
                    .to_string(),
                t.text_primary,
                false,
            ),
            (
                "Debt Audit Rule",
                "Loan and repayment records are protected from accidental cash-entry edits"
                    .to_string(),
                t.text_primary,
                false,
            ),
        ];
        draw_key_value_lines(
            frame,
            &t,
            Rect::new(
                inner.x,
                y,
                inner.width,
                (inner.y + inner.height).saturating_sub(y),
            ),
            t.surface_primary,
            &items,
        );
    }
}

fn draw_reminders(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Reminder Settings",
        "Alerts for overdue and upcoming debtor repayments",
    );
    let mut y = inner.y + 4;
    draw_setting_row(
        frame,
        app,
        y,
        inner,
        "Status Bar Debt Reminders",
        if app.reminders_enabled {
            "Enabled"
        } else {
            "Disabled"
        },
        UiAction::ToggleReminders,
        app.reminders_enabled,
    );
    y += 3;
    if y < inner.y + inner.height {
        frame.render_widget(
            Paragraph::new(
                "When enabled, FinTrack highlights loans that are overdue or due within 7 days in the status bar.",
            )
            .style(Style::default().fg(t.text_secondary).bg(t.surface_primary))
            .wrap(Wrap { trim: true }),
            Rect::new(inner.x, y, inner.width, 3),
        );
    }
}

fn draw_database_info(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Database Information",
        "Local offline SQLite storage and schema health",
    );
    let items = [
        ("Location", app.db_path.clone(), t.text_primary, false),
        (
            "Engine",
            "SQLite (bundled) · WAL journaling · Foreign Keys ON".to_string(),
            t.text_primary,
            false,
        ),
        (
            "Discrepancies",
            app.dashboard.discrepancies.to_string(),
            if app.dashboard.discrepancies == 0 {
                t.accent_primary
            } else {
                t.debt_warning
            },
            true,
        ),
    ];
    let info_y = inner.y + 4;
    let used = draw_key_value_lines(
        frame,
        &t,
        Rect::new(inner.x, info_y, inner.width, 6),
        t.surface_primary,
        &items,
    );
    let btn_y = info_y + used + 2;
    if btn_y < inner.y + inner.height {
        let bw = 23_u16.min(inner.width);
        let bx = inner.x + inner.width.saturating_sub(bw) / 2;
        draw_button(
            frame,
            app,
            Rect::new(bx, btn_y, bw, 1),
            "Run Integrity Check",
            UiAction::IntegrityCheck,
            ButtonVariant::Primary,
            false,
            false,
        );
    }
}

fn draw_backup(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Backup Database",
        "Create a verified timestamped SQLite snapshot",
    );
    let latest = app
        .latest_backup_path
        .as_deref()
        .unwrap_or("No backup created yet");
    let info_y = inner.y + 4;
    let used = draw_key_value_lines(
        frame,
        &t,
        Rect::new(inner.x, info_y, inner.width, 4),
        t.surface_primary,
        &[("Latest Backup", latest.to_string(), t.text_primary, false)],
    );
    let note_y = info_y + used + 1;
    if note_y < inner.y + inner.height {
        frame.render_widget(
            Paragraph::new(
                "Backups never overwrite existing files and are stored alongside your database.",
            )
            .style(Style::default().fg(t.text_muted).bg(t.surface_primary))
            .wrap(Wrap { trim: true }),
            Rect::new(inner.x, note_y, inner.width, 2),
        );
    }
    let btn_y = note_y + 3;
    if btn_y < inner.y + inner.height {
        let bw = 21_u16.min(inner.width);
        let bx = inner.x + inner.width.saturating_sub(bw) / 2;
        draw_button(
            frame,
            app,
            Rect::new(bx, btn_y, bw, 1),
            "Create Backup Now",
            UiAction::Backup,
            ButtonVariant::Primary,
            false,
            false,
        );
    }
}

fn draw_restore(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Restore Database",
        "Restore from the latest verified timestamped backup",
    );
    let has_backup = app.latest_backup_path.is_some();
    let latest = app
        .latest_backup_path
        .as_deref()
        .unwrap_or("No timestamped backup found");
    let info_y = inner.y + 4;
    let used = draw_key_value_lines(
        frame,
        &t,
        Rect::new(inner.x, info_y, inner.width, 4),
        t.surface_primary,
        &[("Source Backup", latest.to_string(), t.text_primary, false)],
    );
    let note_y = info_y + used + 1;
    if note_y < inner.y + inner.height {
        frame.render_widget(
            Paragraph::new(
                "A safety copy (finance.before-restore.sqlite3) is automatically saved before restoring.",
            )
            .style(Style::default().fg(t.debt_warning).bg(t.surface_primary))
            .wrap(Wrap { trim: true }),
            Rect::new(inner.x, note_y, inner.width, 2),
        );
    }
    let btn_y = note_y + 3;
    if btn_y < inner.y + inner.height {
        let bw = 25_u16.min(inner.width);
        let bx = inner.x + inner.width.saturating_sub(bw) / 2;
        draw_button(
            frame,
            app,
            Rect::new(bx, btn_y, bw, 1),
            "Restore Latest Backup",
            UiAction::Restore,
            ButtonVariant::Destructive,
            false,
            !has_backup,
        );
    }
}

fn draw_export(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Export Data",
        "Export transaction history to a standard CSV file",
    );
    let info_y = inner.y + 4;
    frame.render_widget(
        Paragraph::new(vec![Line::from(Span::styled(
            "Exports all recorded transactions (id, date, kind, amount_cents, category, person, description) to a timestamped CSV file in your application data directory.",
            Style::default().fg(t.text_secondary),
        ))])
        .style(Style::default().bg(t.surface_primary))
        .wrap(Wrap { trim: true }),
        Rect::new(inner.x, info_y, inner.width, 4),
    );
    let btn_y = info_y + 5;
    if btn_y < inner.y + inner.height {
        let bw = 27_u16.min(inner.width);
        let bx = inner.x + inner.width.saturating_sub(bw) / 2;
        draw_button(
            frame,
            app,
            Rect::new(bx, btn_y, bw, 1),
            "Export Transactions CSV",
            UiAction::ExportCsv,
            ButtonVariant::Primary,
            false,
            false,
        );
    }
}

fn draw_updates(frame: &mut Frame<'_>, app: &mut App, inner: Rect) {
    let t = app.theme.clone();
    draw_section_heading(
        frame,
        &t,
        inner,
        "Application Updates",
        "Check GitHub Releases and verify packages via SHA-256",
    );

    let max_y = inner.y + inner.height;
    let mut y = inner.y + 4;
    if y >= max_y {
        return;
    }

    let (latest_text, latest_color) = match &app.updater.latest_release {
        Some(rel) => (format!("v{}", rel.version), t.accent_primary),
        None => match &app.updater.phase {
            UpdatePhase::Checking => ("Checking...".to_string(), t.text_secondary),
            UpdatePhase::NoStableRelease => {
                ("No stable release published".to_string(), t.text_secondary)
            }
            UpdatePhase::Error(err) => (err.kind.short_label().to_string(), t.debt_warning),
            _ => ("Not checked yet".to_string(), t.text_muted),
        },
    };

    let (status_text, status_color) = match &app.updater.phase {
        UpdatePhase::Idle => ("Ready to check".to_string(), t.text_secondary),
        UpdatePhase::Checking => ("Checking GitHub Releases...".to_string(), t.accent_primary),
        UpdatePhase::UpToDate => (
            "You are running the latest stable version".to_string(),
            t.incoming,
        ),
        UpdatePhase::NoStableRelease => (
            "No stable GitHub release has been published yet".to_string(),
            t.text_secondary,
        ),
        UpdatePhase::Available => {
            if app
                .updater
                .latest_release
                .as_ref()
                .is_some_and(|r| r.asset.is_some())
            {
                ("Update available".to_string(), t.accent_primary)
            } else {
                (
                    format!(
                        "Update available (manual install for {}/{})",
                        std::env::consts::OS,
                        std::env::consts::ARCH
                    ),
                    t.debt_warning,
                )
            }
        }
        UpdatePhase::ConfirmingInstall => (
            "Confirm update installation below".to_string(),
            t.debt_warning,
        ),
        UpdatePhase::Downloading { phase, .. } => (phase.clone(), t.accent_primary),
        UpdatePhase::Installed { message } => (message.clone(), t.incoming),
        UpdatePhase::Error(err) => (err.display_message(), t.debt_warning),
    };

    let mut items = vec![
        (
            "Current Version",
            format!("v{CURRENT_VERSION}"),
            t.text_primary,
            true,
        ),
        ("Latest Stable", latest_text, latest_color, true),
        ("Update Status", status_text, status_color, true),
    ];

    if let Some(rel) = &app.updater.latest_release {
        if let Some(date) = &rel.published_date {
            items.push((
                "Release",
                format!("{} ({date})", rel.title),
                t.text_secondary,
                false,
            ));
        }
        if let Some(asset) = &rel.asset {
            let verify_label = if rel.has_signature_asset {
                "SHA-256 + .sig"
            } else {
                "SHA-256"
            };
            let size_label = if asset.size > 0 {
                format!(
                    "{} ({}, {verify_label})",
                    asset.name,
                    format_bytes(asset.size)
                )
            } else {
                format!("{} ({verify_label})", asset.name)
            };
            items.push(("Package", size_label, t.text_secondary, false));
        }
    }

    let kv_budget = max_y.saturating_sub(y).saturating_sub(4).max(3);
    let used = draw_key_value_lines(
        frame,
        &t,
        Rect::new(inner.x, y, inner.width, kv_budget),
        t.surface_primary,
        &items,
    );
    y = y.saturating_add(used + 1);

    // Progress bar during active download/verification
    if let UpdatePhase::Downloading {
        downloaded, total, ..
    } = &app.updater.phase
        && y < max_y.saturating_sub(2)
    {
        let bar_w = inner.width.saturating_sub(28).clamp(8, 28) as usize;
        let progress_line = if let Some(tot) = total.filter(|&v| v > 0) {
            let pct = ((*downloaded as f64 / tot as f64) * 100.0).clamp(0.0, 100.0);
            let filled = ((pct / 100.0) * bar_w as f64).round() as usize;
            let bar = format!(
                "[{}{}] {:>3.0}% · {} / {}",
                "█".repeat(filled.min(bar_w)),
                "░".repeat(bar_w.saturating_sub(filled.min(bar_w))),
                pct,
                format_bytes(*downloaded),
                format_bytes(tot)
            );
            bar
        } else {
            format!("Downloaded {} ...", format_bytes(*downloaded))
        };
        frame.render_widget(
            Paragraph::new(truncate(&progress_line, inner.width as usize))
                .style(Style::default().fg(t.accent_primary).bg(t.surface_primary)),
            Rect::new(inner.x, y, inner.width, 1),
        );
        y = y.saturating_add(2);
    }

    // Short release notes summary (when available and room permits)
    let button_zone_h = if matches!(app.updater.phase, UpdatePhase::ConfirmingInstall) {
        3
    } else {
        2
    };
    if let Some(rel) = &app.updater.latest_release
        && y + button_zone_h + 1 < max_y
    {
        frame.render_widget(
            Paragraph::new("RELEASE NOTES").style(
                Style::default()
                    .fg(t.text_muted)
                    .bg(t.surface_primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Rect::new(inner.x, y, inner.width, 1),
        );
        y = y.saturating_add(1);
        let notes_h = max_y.saturating_sub(y + button_zone_h + 1).clamp(1, 3);
        frame.render_widget(
            Paragraph::new(rel.notes_summary.as_str())
                .style(Style::default().fg(t.text_secondary).bg(t.surface_primary))
                .wrap(Wrap { trim: true }),
            Rect::new(inner.x, y, inner.width, notes_h),
        );
        y = y.saturating_add(notes_h + 1);
    }

    // Inline confirmation or standard Check / Download & Install actions (centered)
    let btn_y = y.min(max_y.saturating_sub(1));
    if matches!(app.updater.phase, UpdatePhase::ConfirmingInstall) {
        let ver_tag = app
            .updater
            .latest_release
            .as_ref()
            .map(|r| r.tag_name.as_str())
            .unwrap_or("update");
        if btn_y + 1 < max_y {
            frame.render_widget(
                Paragraph::new(
                    "FinTrack will back up your database, verify SHA-256, and never touch financial data.",
                )
                .style(Style::default().fg(t.text_muted).bg(t.surface_primary)),
                Rect::new(inner.x, btn_y, inner.width, 1),
            );
        }
        let action_y = (btn_y + 1).min(max_y.saturating_sub(1));
        let confirm_lbl = format!("Confirm Install {ver_tag}");
        let w1 = (confirm_lbl.chars().count() as u16 + 4).min(inner.width.saturating_sub(14));
        let w2 = 10_u16;
        let gap = SPACE_BUTTON_GAP;
        let total = w1 + gap + w2;
        let sx = inner.x + inner.width.saturating_sub(total) / 2;
        draw_button(
            frame,
            app,
            Rect::new(sx, action_y, w1, 1),
            &confirm_lbl,
            UiAction::ConfirmInstallUpdate,
            ButtonVariant::Primary,
            false,
            false,
        );
        draw_button(
            frame,
            app,
            Rect::new(sx + w1 + gap, action_y, w2, 1),
            "Cancel",
            UiAction::CancelInstallUpdate,
            ButtonVariant::Secondary,
            false,
            false,
        );
    } else {
        let busy = app.updater.is_busy();
        let can_install = !busy
            && app.updater.has_available_update()
            && app
                .updater
                .latest_release
                .as_ref()
                .is_some_and(|r| r.asset.is_some());
        let check_w = 21_u16.min(inner.width);
        if can_install {
            let install_w = 29_u16.min(inner.width);
            let gap = SPACE_BUTTON_GAP;
            if check_w + gap + install_w <= inner.width {
                let total = check_w + gap + install_w;
                let sx = inner.x + inner.width.saturating_sub(total) / 2;
                draw_button(
                    frame,
                    app,
                    Rect::new(sx, btn_y, check_w, 1),
                    "Check for Updates",
                    UiAction::CheckForUpdates,
                    ButtonVariant::Secondary,
                    false,
                    busy,
                );
                draw_button(
                    frame,
                    app,
                    Rect::new(sx + check_w + gap, btn_y, install_w, 1),
                    "Download and Install Update",
                    UiAction::RequestInstallUpdate,
                    ButtonVariant::Primary,
                    false,
                    false,
                );
            } else {
                let sx1 = inner.x + inner.width.saturating_sub(check_w) / 2;
                draw_button(
                    frame,
                    app,
                    Rect::new(sx1, btn_y, check_w, 1),
                    "Check for Updates",
                    UiAction::CheckForUpdates,
                    ButtonVariant::Secondary,
                    false,
                    busy,
                );
                if btn_y + 1 < max_y {
                    let sx2 = inner.x + inner.width.saturating_sub(install_w) / 2;
                    draw_button(
                        frame,
                        app,
                        Rect::new(sx2, btn_y + 1, install_w, 1),
                        "Download and Install Update",
                        UiAction::RequestInstallUpdate,
                        ButtonVariant::Primary,
                        false,
                        false,
                    );
                }
            }
        } else {
            let sx = inner.x + inner.width.saturating_sub(check_w) / 2;
            draw_button(
                frame,
                app,
                Rect::new(sx, btn_y, check_w, 1),
                "Check for Updates",
                UiAction::CheckForUpdates,
                ButtonVariant::Primary,
                false,
                busy,
            );
        }
    }
}

fn draw_about(frame: &mut Frame<'_>, theme: &Theme, inner: Rect) {
    draw_section_heading(
        frame,
        theme,
        inner,
        "FinTrack-Rustpy",
        "Offline-first personal finance terminal · Rust & SQLite",
    );
    let items = [
        (
            "Application",
            "FinTrack-Rustpy".to_string(),
            theme.text_primary,
            true,
        ),
        (
            "Version",
            format!("v{}", env!("CARGO_PKG_VERSION")),
            theme.accent_primary,
            false,
        ),
        ("License", "MIT".to_string(), theme.text_primary, false),
        (
            "Architecture",
            "100% local SQLite ledger · Integer minor-unit accounting".to_string(),
            theme.text_primary,
            false,
        ),
        (
            "Typography",
            "JetBrains Mono recommended (Cascadia Code, Consolas, DejaVu Sans Mono)".to_string(),
            theme.accent_secondary,
            false,
        ),
    ];
    let info_y = inner.y + 4;
    draw_key_value_lines(
        frame,
        theme,
        Rect::new(
            inner.x,
            info_y,
            inner.width,
            (inner.y + inner.height).saturating_sub(info_y),
        ),
        theme.surface_primary,
        &items,
    );
}
