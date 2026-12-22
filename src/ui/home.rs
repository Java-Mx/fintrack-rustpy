use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph},
};

use crate::{
    app::{App, HitBox, UiAction, rect_contains},
    keybindings::BindableAction,
    ui::{
        icons,
        logo::{draw_pixel_logo, logo_height},
    },
};

/// Minimalist, completely borderless Homepage:
/// Preserves the exact pixel FINTRACK logo, gradient, subtitle, and version at a refined scale.
/// Menu items (Dashboard, Settings, Quit) have generous, uniform visual presence and clickable width,
/// with ZERO borders, ZERO rectangular outlines, and ZERO background containers — foreground styling only.
pub fn draw(frame: &mut Frame<'_>, app: &mut App, area: Rect) {
    let t = app.theme.clone();
    frame.render_widget(Block::default().style(Style::default().bg(t.bg_main)), area);

    if area.width < 34 || area.height < 14 {
        draw_pixel_logo(frame, &t, Rect::new(area.x, area.y + 1, area.width, 1));
        return;
    }

    let l_h = logo_height(area);
    let subtitle_h: u16 = 2;
    // Balanced, substantial borderless vertical menu: 3 generous rows with 1 blank row between each
    let item_step: u16 = 2;
    let menu_h: u16 = 5;
    let footer_h: u16 = 1;
    let total_h = l_h + 1 + subtitle_h + 3 + menu_h + 2 + footer_h;

    let mut y = area.y + area.height.saturating_sub(total_h) / 2;

    // 1. Exact pixel-logo.svg FINTRACK wordmark (balanced 58×3 square-pixel scale, centered)
    draw_pixel_logo(frame, &t, Rect::new(area.x, y, area.width, l_h));
    y = y.saturating_add(l_h + 1);

    // 2. Subtitle & Version
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                "Personal Finance Manager",
                Style::default()
                    .fg(t.text_primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("  ·  ", Style::default().fg(t.separator)),
            Span::styled(
                format!("v{}", env!("CARGO_PKG_VERSION")),
                Style::default().fg(t.accent_secondary),
            ),
        ]))
        .alignment(Alignment::Center)
        .style(Style::default().bg(t.bg_main)),
        Rect::new(area.x, y, area.width, 1),
    );
    y = y.saturating_add(1);

    frame.render_widget(
        Paragraph::new("Offline-first personal finance terminal")
            .alignment(Alignment::Center)
            .style(Style::default().fg(t.text_secondary).bg(t.bg_main)),
        Rect::new(area.x, y, area.width, 1),
    );
    y = y.saturating_add(4);

    // 3. Dedicated Minimalist Borderless Menu: Dashboard, Settings, Quit
    // Uniform 28-column aligned layout with bold typography and live shortcut hints (zero borders/boxes)
    let items: [(&str, &str, String, bool); 3] = [
        (
            icons::DASHBOARD,
            "Dashboard",
            app.keybindings.display(BindableAction::OpenDashboard),
            false,
        ),
        (
            icons::SETTINGS,
            "Settings",
            app.keybindings.display(BindableAction::OpenSettings),
            false,
        ),
        (
            icons::QUIT,
            "Quit",
            app.keybindings.display(BindableAction::Quit),
            true,
        ),
    ];

    let hit_w = 28_u16.min(area.width.saturating_sub(4));
    let hit_x = area.x + area.width.saturating_sub(hit_w) / 2;

    for (idx, (icon, label, key_hint, is_quit)) in items.iter().enumerate() {
        let item_rect = Rect::new(hit_x, y, hit_w, 1);
        let hitbox_idx = app.hitboxes.len();
        let kf = app.keyboard_focus == Some(hitbox_idx);
        app.hitboxes.push(HitBox {
            area: item_rect,
            action: UiAction::HomeSelect(idx),
        });
        let hovered = app
            .mouse_position
            .is_some_and(|(mx, my)| rect_contains(item_rect, mx, my));
        let selected = app.selection == idx || kf;

        // Foreground-only state styling — NO border, NO rectangular outline, NO background container
        let (fg, key_fg, underline) = if hovered {
            if *is_quit {
                (t.debt_warning, t.debt_warning, true)
            } else {
                (t.text_bright, t.accent_primary, true)
            }
        } else if selected {
            if *is_quit {
                (t.debt_warning, t.debt_warning, false)
            } else {
                (t.accent_primary, t.accent_primary, false)
            }
        } else if *is_quit {
            (t.text_secondary, t.text_muted, false)
        } else {
            (t.text_primary, t.text_muted, false)
        };

        let left_part = format!("{icon}   {label}");
        let key_part = format!("[{key_hint}]");
        let left_len = left_part.chars().count();
        let key_len = key_part.chars().count();
        let spacer = " ".repeat((hit_w as usize).saturating_sub(left_len + key_len + 2));

        let mut label_style = Style::default()
            .fg(fg)
            .bg(t.bg_main)
            .add_modifier(Modifier::BOLD);
        if underline {
            label_style = label_style.add_modifier(Modifier::UNDERLINED);
        }

        let line = Line::from(vec![
            Span::styled(" ", Style::default().bg(t.bg_main)),
            Span::styled(left_part, label_style),
            Span::styled(spacer, Style::default().bg(t.bg_main)),
            Span::styled(
                key_part,
                Style::default()
                    .fg(key_fg)
                    .bg(t.bg_main)
                    .add_modifier(if selected || hovered {
                        Modifier::BOLD
                    } else {
                        Modifier::empty()
                    }),
            ),
            Span::styled(" ", Style::default().bg(t.bg_main)),
        ]);

        frame.render_widget(
            Paragraph::new(line).style(Style::default().bg(t.bg_main)),
            item_rect,
        );
        y = y.saturating_add(item_step);
    }

    // 4. Minimal Keyboard Hint
    let hint_y = y.saturating_add(1);
    if hint_y < area.y + area.height {
        let hint = Line::from(vec![
            Span::styled("↑ / ↓", Style::default().fg(t.text_primary)),
            Span::styled(" Navigate    ", Style::default().fg(t.text_muted)),
            Span::styled("Enter", Style::default().fg(t.text_primary)),
            Span::styled(" Select", Style::default().fg(t.text_muted)),
        ]);
        frame.render_widget(
            Paragraph::new(hint)
                .alignment(Alignment::Center)
                .style(Style::default().bg(t.bg_main)),
            Rect::new(area.x, hint_y, area.width, 1),
        );
    }
}
