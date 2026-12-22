use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use crate::ui::theme::Theme;

/// Exact 29×3 pixel bitmap extracted from the supplied `pixel-logo.svg` reference.
/// Each row has 29 columns: F(3) gap(1) I(1) gap(1) N(3) gap(1) T(3) gap(1)
/// R(3) gap(1) A(3) gap(1) C(3) gap(1) K(3) = 29 pixels wide × 3 pixels tall.
pub const LOGO_WIDTH: usize = 29;
pub const LOGO_HEIGHT: usize = 3;

pub const PIXEL_LOGO: [[u8; LOGO_WIDTH]; LOGO_HEIGHT] = [
    [
        1, 1, 1, 0, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0, 1, 0, 1,
    ],
    [
        1, 0, 0, 0, 1, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 0, 1, 0, 0, 0, 1, 1, 0,
    ],
    [
        1, 0, 0, 0, 1, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 1, 1, 0, 1, 0, 1,
    ],
];

/// Returns the rendered height in terminal rows for the current area without distorting proportions.
pub fn logo_height(area: Rect) -> u16 {
    if area.width >= 62 && area.height >= 16 {
        3 // 1.0x exact square pixels via full blocks: 58 cols × 3 rows (refined, balanced scale)
    } else if area.width >= 32 && area.height >= 12 {
        2 // 0.5x exact square pixels via half-blocks: 29 cols × 2 rows
    } else {
        1 // Ultra-narrow fallback
    }
}

/// Renders the exact `pixel-logo.svg` FINTRACK wordmark centered horizontally
/// using the active theme's gradient stops.
pub fn draw_pixel_logo(frame: &mut Frame<'_>, theme: &Theme, area: Rect) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    if area.width >= 62 && area.height >= 3 {
        draw_fullblock_1x(frame, theme, area);
    } else if area.width >= 32 && area.height >= 2 {
        draw_halfblock_compact(frame, theme, area);
    } else {
        let denom = 7.0_f32;
        let spans: Vec<Span<'static>> = "FINTRACK"
            .chars()
            .enumerate()
            .map(|(i, ch)| {
                Span::styled(
                    ch.to_string(),
                    Style::default()
                        .fg(theme.gradient_color(i as f32 / denom))
                        .bg(theme.bg_main)
                        .add_modifier(Modifier::BOLD),
                )
            })
            .collect();
        frame.render_widget(
            Paragraph::new(Line::from(spans))
                .alignment(Alignment::Center)
                .style(Style::default().bg(theme.bg_main)),
            Rect::new(area.x, area.y, area.width, 1),
        );
    }
}

/// 1.0× exact square-pixel rendering: each SVG pixel = 2 cols × 1 row (58×3).
fn draw_fullblock_1x(frame: &mut Frame<'_>, theme: &Theme, area: Rect) {
    let denom = (LOGO_WIDTH - 1) as f32;
    for (row_idx, row) in PIXEL_LOGO.iter().enumerate() {
        let y = area.y + row_idx as u16;
        if y >= area.y + area.height {
            break;
        }
        let spans: Vec<Span<'static>> = row
            .iter()
            .enumerate()
            .map(|(col_idx, &on)| {
                if on == 1 {
                    let color = theme.gradient_color(col_idx as f32 / denom);
                    Span::styled("██", Style::default().fg(color).bg(theme.bg_main))
                } else {
                    Span::styled("  ", Style::default().bg(theme.bg_main))
                }
            })
            .collect();
        frame.render_widget(
            Paragraph::new(Line::from(spans))
                .alignment(Alignment::Center)
                .style(Style::default().bg(theme.bg_main)),
            Rect::new(area.x, y, area.width, 1),
        );
    }
}

/// 0.5× compact square-pixel rendering using Unicode half-blocks (`█`, `▀`, `▄`):
/// Each SVG pixel = 1 col wide × 1 half-row tall = 29 cols × 2 rows.
fn draw_halfblock_compact(frame: &mut Frame<'_>, theme: &Theme, area: Rect) {
    let pairs: [(Option<usize>, Option<usize>); 2] = [(Some(0), Some(1)), (Some(2), None)];

    let denom = (LOGO_WIDTH - 1) as f32;
    for (term_row, (top_src, bot_src)) in pairs.into_iter().enumerate() {
        let y = area.y + term_row as u16;
        if y >= area.y + area.height {
            break;
        }
        let spans: Vec<Span<'static>> = (0..LOGO_WIDTH)
            .map(|col_idx| {
                let top_on = top_src.is_some_and(|r| PIXEL_LOGO[r][col_idx] == 1);
                let bot_on = bot_src.is_some_and(|r| PIXEL_LOGO[r][col_idx] == 1);
                let color: Color = theme.gradient_color(col_idx as f32 / denom);
                let (glyph, style) = match (top_on, bot_on) {
                    (true, true) => ("█", Style::default().fg(color).bg(theme.bg_main)),
                    (true, false) => ("▀", Style::default().fg(color).bg(theme.bg_main)),
                    (false, true) => ("▄", Style::default().fg(color).bg(theme.bg_main)),
                    (false, false) => (" ", Style::default().bg(theme.bg_main)),
                };
                Span::styled(glyph, style)
            })
            .collect();
        frame.render_widget(
            Paragraph::new(Line::from(spans))
                .alignment(Alignment::Center)
                .style(Style::default().bg(theme.bg_main)),
            Rect::new(area.x, y, area.width, 1),
        );
    }
}
