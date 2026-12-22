use std::sync::OnceLock;

use ratatui::{
    layout::Alignment,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders},
};

use crate::db::{Database, DbError};

/// Color capability detected for the current terminal environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSupport {
    TrueColor,
    Ansi256,
    Basic16,
}

static COLOR_SUPPORT: OnceLock<ColorSupport> = OnceLock::new();

pub fn color_support() -> ColorSupport {
    *COLOR_SUPPORT.get_or_init(|| {
        if let Ok(colorterm) = std::env::var("COLORTERM") {
            let lower = colorterm.to_ascii_lowercase();
            if lower.contains("truecolor") || lower.contains("24bit") {
                return ColorSupport::TrueColor;
            }
        }
        if std::env::var_os("WT_SESSION").is_some()
            || std::env::var_os("TERM_PROGRAM").is_some()
            || cfg!(windows)
        {
            return ColorSupport::TrueColor;
        }
        if let Ok(term) = std::env::var("TERM") {
            if term.contains("256color") || term.contains("direct") {
                return ColorSupport::Ansi256;
            }
            if term == "dumb" {
                return ColorSupport::Basic16;
            }
        }
        ColorSupport::TrueColor
    })
}

/// Shared spacing tokens used uniformly across every screen, panel, table, dialog, and footer.
/// Header and footer share the exact same compact `NAV_STRIP_HEIGHT` (2 rows: 1 control row + 1 hairline).
pub const NAV_STRIP_HEIGHT: u16 = 2;
pub const SPACE_UTILITY_GAP: u16 = 1;
pub const SPACE_SECTION_GAP: u16 = 1;
pub const SPACE_PANEL_GAP: u16 = 2;
pub const SPACE_COMPACT: u16 = 1;
pub const SPACE_STANDARD: u16 = 2;
pub const SPACE_BUTTON_GAP: u16 = 2;
pub const PAD_PANEL_X: u16 = 2;
pub const PAD_PANEL_Y: u16 = 1;
pub const PAD_DIALOG_X: u16 = 3;
pub const PAD_DIALOG_Y: u16 = 1;
pub const PAD_PREVIEW_X: u16 = 3;

/// Built-in theme presets (Midnight Blue is the default).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePreset {
    MidnightBlue,
    MidnightPurple,
    Monochrome,
    Graphite,
    DeepOcean,
}

impl ThemePreset {
    pub const ALL: [Self; 5] = [
        Self::MidnightBlue,
        Self::MidnightPurple,
        Self::Monochrome,
        Self::Graphite,
        Self::DeepOcean,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::MidnightBlue => "midnight_blue",
            Self::MidnightPurple => "midnight_purple",
            Self::Monochrome => "monochrome",
            Self::Graphite => "graphite",
            Self::DeepOcean => "deep_ocean",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::MidnightBlue => "Midnight Blue",
            Self::MidnightPurple => "Midnight Purple",
            Self::Monochrome => "Monochrome",
            Self::Graphite => "Graphite",
            Self::DeepOcean => "Deep Ocean",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "midnight_purple" => Self::MidnightPurple,
            "monochrome" => Self::Monochrome,
            "graphite" => Self::Graphite,
            "deep_ocean" => Self::DeepOcean,
            _ => Self::MidnightBlue,
        }
    }
}

/// Individual customisable theme colour slots exposed in Settings -> Appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeColorSlot {
    BgMain,
    AccentPrimary,
    AccentSecondary,
    Incoming,
    Outgoing,
    DebtWarning,
    Border,
    TextPrimary,
    TextSecondary,
    SurfaceActive,
}

impl ThemeColorSlot {
    pub const ALL: [Self; 10] = [
        Self::BgMain,
        Self::AccentPrimary,
        Self::AccentSecondary,
        Self::Incoming,
        Self::Outgoing,
        Self::DebtWarning,
        Self::Border,
        Self::TextPrimary,
        Self::TextSecondary,
        Self::SurfaceActive,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::BgMain => "theme_bg_main",
            Self::AccentPrimary => "theme_accent_primary",
            Self::AccentSecondary => "theme_accent_secondary",
            Self::Incoming => "theme_incoming",
            Self::Outgoing => "theme_outgoing",
            Self::DebtWarning => "theme_debt_warning",
            Self::Border => "theme_border",
            Self::TextPrimary => "theme_text_primary",
            Self::TextSecondary => "theme_text_secondary",
            Self::SurfaceActive => "theme_surface_active",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::BgMain => "Background",
            Self::AccentPrimary => "Primary Accent",
            Self::AccentSecondary => "Secondary Accent",
            Self::Incoming => "Incoming Colour",
            Self::Outgoing => "Outgoing Colour",
            Self::DebtWarning => "Debt / Warning",
            Self::Border => "Border Colour",
            Self::TextPrimary => "Normal Text",
            Self::TextSecondary => "Muted Text",
            Self::SurfaceActive => "Selected Bg",
        }
    }

    fn swatches(self) -> &'static [(u8, u8, u8)] {
        match self {
            Self::BgMain => &[
                (8, 10, 15),  // Midnight #080A0F
                (10, 8, 18),  // Velvet #0A0812
                (9, 9, 11),   // Obsidian #09090B
                (18, 20, 23), // Graphite #121417
                (6, 16, 25),  // Deep Ocean #061019
            ],
            Self::AccentPrimary | Self::Incoming => &[
                (88, 166, 255),  // Sky Blue #58A6FF
                (56, 189, 248),  // Ocean Blue #38BDF8
                (108, 182, 255), // Soft Blue #6CB6FF
                (163, 113, 247), // Vivid Purple #A371F7
                (230, 237, 243), // Crisp White #E6EDF3
            ],
            Self::AccentSecondary | Self::Outgoing => &[
                (188, 140, 255), // Lavender Purple #BC8CFF
                (163, 113, 247), // Royal Purple #A371F7
                (129, 140, 248), // Indigo #818CF8
                (179, 146, 240), // Soft Violet #B392F0
                (161, 161, 170), // Neutral Silver #A1A1AA
            ],
            Self::DebtWarning => &[
                (227, 179, 65),  // Amber Gold #E3B341
                (245, 158, 11),  // Warm Amber #F59E0B
                (250, 204, 21),  // Bright Yellow #FACC15
                (212, 175, 55),  // Metallic Gold #D4AF37
                (212, 212, 216), // Neutral Light #D4D4D8
            ],
            Self::Border => &[
                (37, 43, 59), // Slate Border #252B3B
                (48, 42, 70), // Plum Border #302A46
                (44, 44, 50), // Neutral Border #2C2C32
                (54, 60, 70), // Graphite Border #363C46
                (27, 51, 72), // Ocean Border #1B3348
            ],
            Self::TextPrimary => &[
                (230, 237, 243), // Cool White #E6EDF3
                (244, 244, 245), // Pure Light #F4F4F5
                (224, 231, 255), // Ice Tint #E0E7FF
                (218, 224, 230), // Soft Grey #DAE0E6
            ],
            Self::TextSecondary => &[
                (139, 148, 158), // Steel Grey #8B949E
                (148, 163, 184), // Cool Slate #94A3B8
                (161, 161, 170), // Zinc Muted #A1A1AA
                (124, 134, 150), // Quiet Slate #7C8696
            ],
            Self::SurfaceActive => &[
                (30, 36, 54), // Midnight Active #1E2436
                (40, 32, 64), // Purple Active #282040
                (39, 39, 44), // Mono Active #27272C
                (42, 47, 56), // Graphite Active #2A2F38
                (21, 46, 68), // Ocean Active #152E44
            ],
        }
    }
}

/// Complete dynamic theme configuration consumed by every UI component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    pub preset: ThemePreset,
    pub bg_main: Color,
    pub surface_primary: Color,
    pub surface_raised: Color,
    pub surface_hover: Color,
    pub surface_pressed: Color,
    pub surface_active: Color,
    pub surface_tooltip: Color,
    pub border: Color,
    pub separator: Color,
    pub border_focus: Color,
    pub text_primary: Color,
    pub text_bright: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent_primary: Color,
    pub accent_secondary: Color,
    pub incoming: Color,
    pub outgoing: Color,
    pub debt_warning: Color,
    pub gradient_start: Color,
    pub gradient_mid: Color,
    pub gradient_end: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self::from_preset(ThemePreset::MidnightBlue)
    }
}

impl Theme {
    pub fn from_preset(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::MidnightBlue => Self {
                preset,
                bg_main: Color::Rgb(8, 10, 15),
                surface_primary: Color::Rgb(15, 18, 28),
                surface_raised: Color::Rgb(20, 24, 36),
                surface_hover: Color::Rgb(36, 42, 58),
                surface_pressed: Color::Rgb(48, 56, 76),
                surface_active: Color::Rgb(30, 36, 54),
                surface_tooltip: Color::Rgb(24, 29, 44),
                border: Color::Rgb(37, 43, 59),
                separator: Color::Rgb(58, 66, 86),
                border_focus: Color::Rgb(88, 166, 255),
                text_primary: Color::Rgb(230, 237, 243),
                text_bright: Color::Rgb(255, 255, 255),
                text_secondary: Color::Rgb(139, 148, 158),
                text_muted: Color::Rgb(86, 94, 106),
                accent_primary: Color::Rgb(88, 166, 255),
                accent_secondary: Color::Rgb(188, 140, 255),
                incoming: Color::Rgb(88, 166, 255),
                outgoing: Color::Rgb(188, 140, 255),
                debt_warning: Color::Rgb(227, 179, 65),
                gradient_start: Color::Rgb(56, 139, 253),
                gradient_mid: Color::Rgb(88, 166, 255),
                gradient_end: Color::Rgb(163, 113, 247),
            },
            ThemePreset::MidnightPurple => Self {
                preset,
                bg_main: Color::Rgb(10, 8, 18),
                surface_primary: Color::Rgb(18, 15, 30),
                surface_raised: Color::Rgb(25, 21, 40),
                surface_hover: Color::Rgb(42, 36, 62),
                surface_pressed: Color::Rgb(56, 48, 80),
                surface_active: Color::Rgb(38, 30, 62),
                surface_tooltip: Color::Rgb(29, 24, 48),
                border: Color::Rgb(48, 42, 70),
                separator: Color::Rgb(70, 62, 98),
                border_focus: Color::Rgb(163, 113, 247),
                text_primary: Color::Rgb(236, 232, 248),
                text_bright: Color::Rgb(255, 255, 255),
                text_secondary: Color::Rgb(150, 142, 174),
                text_muted: Color::Rgb(96, 88, 118),
                accent_primary: Color::Rgb(163, 113, 247),
                accent_secondary: Color::Rgb(88, 166, 255),
                incoming: Color::Rgb(88, 166, 255),
                outgoing: Color::Rgb(188, 140, 255),
                debt_warning: Color::Rgb(227, 179, 65),
                gradient_start: Color::Rgb(126, 87, 245),
                gradient_mid: Color::Rgb(163, 113, 247),
                gradient_end: Color::Rgb(88, 166, 255),
            },
            ThemePreset::Monochrome => Self {
                preset,
                bg_main: Color::Rgb(9, 9, 11),
                surface_primary: Color::Rgb(18, 18, 21),
                surface_raised: Color::Rgb(26, 26, 30),
                surface_hover: Color::Rgb(46, 46, 52),
                surface_pressed: Color::Rgb(60, 60, 68),
                surface_active: Color::Rgb(39, 39, 44),
                surface_tooltip: Color::Rgb(32, 32, 36),
                border: Color::Rgb(44, 44, 50),
                separator: Color::Rgb(68, 68, 76),
                border_focus: Color::Rgb(228, 228, 231),
                text_primary: Color::Rgb(244, 244, 245),
                text_bright: Color::Rgb(255, 255, 255),
                text_secondary: Color::Rgb(161, 161, 170),
                text_muted: Color::Rgb(102, 102, 112),
                accent_primary: Color::Rgb(228, 228, 231),
                accent_secondary: Color::Rgb(161, 161, 170),
                incoming: Color::Rgb(228, 228, 231),
                outgoing: Color::Rgb(161, 161, 170),
                debt_warning: Color::Rgb(227, 179, 65),
                gradient_start: Color::Rgb(161, 161, 170),
                gradient_mid: Color::Rgb(228, 228, 231),
                gradient_end: Color::Rgb(255, 255, 255),
            },
            ThemePreset::Graphite => Self {
                preset,
                bg_main: Color::Rgb(18, 20, 23),
                surface_primary: Color::Rgb(25, 28, 33),
                surface_raised: Color::Rgb(32, 36, 42),
                surface_hover: Color::Rgb(48, 54, 64),
                surface_pressed: Color::Rgb(60, 67, 79),
                surface_active: Color::Rgb(42, 47, 56),
                surface_tooltip: Color::Rgb(36, 41, 48),
                border: Color::Rgb(54, 60, 70),
                separator: Color::Rgb(76, 84, 96),
                border_focus: Color::Rgb(108, 182, 255),
                text_primary: Color::Rgb(230, 234, 240),
                text_bright: Color::Rgb(255, 255, 255),
                text_secondary: Color::Rgb(148, 156, 168),
                text_muted: Color::Rgb(98, 106, 118),
                accent_primary: Color::Rgb(108, 182, 255),
                accent_secondary: Color::Rgb(179, 146, 240),
                incoming: Color::Rgb(108, 182, 255),
                outgoing: Color::Rgb(179, 146, 240),
                debt_warning: Color::Rgb(227, 179, 65),
                gradient_start: Color::Rgb(84, 158, 245),
                gradient_mid: Color::Rgb(108, 182, 255),
                gradient_end: Color::Rgb(179, 146, 240),
            },
            ThemePreset::DeepOcean => Self {
                preset,
                bg_main: Color::Rgb(6, 16, 25),
                surface_primary: Color::Rgb(11, 24, 38),
                surface_raised: Color::Rgb(17, 34, 52),
                surface_hover: Color::Rgb(28, 52, 76),
                surface_pressed: Color::Rgb(38, 66, 94),
                surface_active: Color::Rgb(21, 46, 68),
                surface_tooltip: Color::Rgb(19, 39, 59),
                border: Color::Rgb(27, 51, 72),
                separator: Color::Rgb(45, 76, 104),
                border_focus: Color::Rgb(56, 189, 248),
                text_primary: Color::Rgb(226, 238, 248),
                text_bright: Color::Rgb(255, 255, 255),
                text_secondary: Color::Rgb(136, 164, 188),
                text_muted: Color::Rgb(82, 108, 132),
                accent_primary: Color::Rgb(56, 189, 248),
                accent_secondary: Color::Rgb(129, 140, 248),
                incoming: Color::Rgb(56, 189, 248),
                outgoing: Color::Rgb(129, 140, 248),
                debt_warning: Color::Rgb(245, 158, 11),
                gradient_start: Color::Rgb(14, 165, 233),
                gradient_mid: Color::Rgb(56, 189, 248),
                gradient_end: Color::Rgb(129, 140, 248),
            },
        }
    }

    pub fn load(database: &Database) -> Self {
        let preset = database
            .setting("theme_preset")
            .map(|k| ThemePreset::from_key(&k))
            .unwrap_or(ThemePreset::MidnightBlue);
        let mut theme = Self::from_preset(preset);
        for slot in ThemeColorSlot::ALL {
            if let Ok(hex) = database.setting(slot.key())
                && !hex.is_empty()
                && let Some(color) = parse_hex_color(&hex)
            {
                theme.set_slot_color(slot, color);
            }
        }
        theme
    }

    pub fn save(&self, database: &mut Database) -> Result<(), DbError> {
        database.set_setting("theme_preset", self.preset.key())?;
        let base = Self::from_preset(self.preset);
        for slot in ThemeColorSlot::ALL {
            let cur = self.slot_color(slot);
            if cur == base.slot_color(slot) {
                database.set_setting(slot.key(), "")?;
            } else {
                database.set_setting(slot.key(), &color_to_hex(cur))?;
            }
        }
        Ok(())
    }

    pub fn slot_color(&self, slot: ThemeColorSlot) -> Color {
        match slot {
            ThemeColorSlot::BgMain => self.bg_main,
            ThemeColorSlot::AccentPrimary => self.accent_primary,
            ThemeColorSlot::AccentSecondary => self.accent_secondary,
            ThemeColorSlot::Incoming => self.incoming,
            ThemeColorSlot::Outgoing => self.outgoing,
            ThemeColorSlot::DebtWarning => self.debt_warning,
            ThemeColorSlot::Border => self.border,
            ThemeColorSlot::TextPrimary => self.text_primary,
            ThemeColorSlot::TextSecondary => self.text_secondary,
            ThemeColorSlot::SurfaceActive => self.surface_active,
        }
    }

    pub fn set_slot_color(&mut self, slot: ThemeColorSlot, color: Color) {
        match slot {
            ThemeColorSlot::BgMain => {
                self.bg_main = color;
                self.surface_primary = lighten_rgb(color, 7);
                self.surface_raised = lighten_rgb(color, 13);
                self.surface_hover = lighten_rgb(color, 28);
                self.surface_pressed = lighten_rgb(color, 40);
                self.surface_tooltip = lighten_rgb(color, 18);
            }
            ThemeColorSlot::AccentPrimary => {
                self.accent_primary = color;
                self.border_focus = color;
                self.gradient_mid = color;
                self.gradient_start = blend_rgb(color, Color::Rgb(40, 100, 230), 0.25);
            }
            ThemeColorSlot::AccentSecondary => {
                self.accent_secondary = color;
                self.gradient_end = color;
            }
            ThemeColorSlot::Incoming => self.incoming = color,
            ThemeColorSlot::Outgoing => self.outgoing = color,
            ThemeColorSlot::DebtWarning => self.debt_warning = color,
            ThemeColorSlot::Border => {
                self.border = color;
                self.separator = lighten_rgb(color, 20);
            }
            ThemeColorSlot::TextPrimary => self.text_primary = color,
            ThemeColorSlot::TextSecondary => {
                self.text_secondary = color;
                self.text_muted = dim_color_factor(color, 0.65);
            }
            ThemeColorSlot::SurfaceActive => self.surface_active = color,
        }
    }

    pub fn cycle_slot(&mut self, slot: ThemeColorSlot) {
        let swatches = slot.swatches();
        let current = self.slot_color(slot);
        let next_idx = swatches
            .iter()
            .position(|&(r, g, b)| Color::Rgb(r, g, b) == current)
            .map(|i| (i + 1) % swatches.len())
            .unwrap_or(0);
        let (r, g, b) = swatches[next_idx];
        self.set_slot_color(slot, Color::Rgb(r, g, b));
    }

    pub fn gradient_color(&self, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        match color_support() {
            ColorSupport::TrueColor => {
                if t <= 0.5 {
                    blend_rgb(self.gradient_start, self.gradient_mid, t * 2.0)
                } else {
                    blend_rgb(self.gradient_mid, self.gradient_end, (t - 0.5) * 2.0)
                }
            }
            ColorSupport::Ansi256 => {
                const STOPS: [u8; 6] = [33, 39, 75, 111, 141, 135];
                let idx = ((t * (STOPS.len() - 1) as f32).round() as usize).min(STOPS.len() - 1);
                Color::Indexed(STOPS[idx])
            }
            ColorSupport::Basic16 => {
                if t < 0.5 {
                    Color::Blue
                } else {
                    Color::Magenta
                }
            }
        }
    }

    pub fn panel_block<'a>(&self, title: impl Into<Line<'a>>, centered: bool) -> Block<'a> {
        let block = Block::default()
            .title(title)
            .title_style(
                Style::default()
                    .fg(self.text_primary)
                    .add_modifier(Modifier::BOLD),
            )
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(self.border))
            .style(Style::default().bg(self.surface_primary));
        if centered {
            block.title_alignment(Alignment::Center)
        } else {
            block
        }
    }

    pub fn plain_panel_block(&self, focused: bool) -> Block<'static> {
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(if focused { self.separator } else { self.border }))
            .style(Style::default().bg(self.surface_primary))
    }

    pub fn dialog_block<'a>(&self, title: impl Into<Line<'a>>, border_color: Color) -> Block<'a> {
        Block::default()
            .title(title)
            .title_alignment(Alignment::Center)
            .title_style(
                Style::default()
                    .fg(self.text_primary)
                    .add_modifier(Modifier::BOLD),
            )
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_color))
            .style(Style::default().bg(self.surface_primary))
    }

    pub fn card_block(&self) -> Block<'static> {
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(self.border))
            .style(Style::default().bg(self.surface_raised))
    }

    /// Unified status message formatting (`[√]`, `[!]`, `[×]`) using theme accents.
    pub fn format_status_line(&self, status: &str) -> Line<'static> {
        if let Some(rest) = status.strip_prefix("Success:") {
            Line::from(vec![
                Span::styled(
                    "[√] ",
                    Style::default()
                        .fg(self.accent_primary)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    rest.trim().to_uppercase(),
                    Style::default()
                        .fg(self.accent_primary)
                        .add_modifier(Modifier::BOLD),
                ),
            ])
        } else if let Some(rest) = status.strip_prefix("Error:") {
            Line::from(vec![
                Span::styled(
                    "[×] ",
                    Style::default()
                        .fg(self.debt_warning)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    rest.trim().to_string(),
                    Style::default()
                        .fg(self.debt_warning)
                        .add_modifier(Modifier::BOLD),
                ),
            ])
        } else if let Some(rest) = status.strip_prefix("Warning:") {
            Line::from(vec![
                Span::styled(
                    "[!] ",
                    Style::default()
                        .fg(self.debt_warning)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    rest.trim().to_string(),
                    Style::default().fg(self.debt_warning),
                ),
            ])
        } else {
            Line::from(Span::styled(
                status.to_string(),
                Style::default().fg(self.text_secondary),
            ))
        }
    }
}

pub fn blend_rgb(from: Color, to: Color, t: f32) -> Color {
    let (Color::Rgb(fr, fg, fb), Color::Rgb(tr, tg, tb)) = (from, to) else {
        return from;
    };
    let lerp = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color::Rgb(lerp(fr, tr), lerp(fg, tg), lerp(fb, tb))
}

fn lighten_rgb(color: Color, delta: u8) -> Color {
    match color {
        Color::Rgb(r, g, b) => Color::Rgb(
            r.saturating_add(delta),
            g.saturating_add(delta),
            b.saturating_add(delta.saturating_add(delta / 2)),
        ),
        other => other,
    }
}

fn dim_color_factor(color: Color, factor: f32) -> Color {
    match color {
        Color::Rgb(r, g, b) => Color::Rgb(
            ((r as f32) * factor) as u8,
            ((g as f32) * factor) as u8,
            ((b as f32) * factor) as u8,
        ),
        other => other,
    }
}

/// Dim a color smoothly for modal overlay backdrops.
pub fn dim_color(color: Color) -> Color {
    dim_color_factor(color, 0.35)
}

pub fn color_to_hex(color: Color) -> String {
    match color {
        Color::Rgb(r, g, b) => format!("#{r:02X}{g:02X}{b:02X}"),
        _ => "#000000".to_string(),
    }
}

pub fn parse_hex_color(hex: &str) -> Option<Color> {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
    let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
    let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
    Some(Color::Rgb(r, g, b))
}
