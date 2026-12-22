/// Terminal-universal single-width icon set verified in Consolas (Regular & Bold),
/// Cascadia Code, JetBrains Mono, and DejaVu Sans Mono — zero missing-glyph boxes.
/// Note: Save, Reset, Clear, and Cancel MUST remain text-only (no icons).
pub const DASHBOARD: &str = "◊";
pub const CONTRIBUTIONS: &str = "↔";
pub const DEBTORS: &str = "○";
pub const REPORTS: &str = "∑";
pub const TOOLS: &str = "▪";
pub const SETTINGS: &str = "☼";
pub const HOME: &str = "⌂";
pub const CALENDAR: &str = "□";
pub const HISTORY: &str = "◦";
pub const ADD: &str = "+";
pub const QUIT: &str = "×";

/// Formats an icon + label with consistent single-space alignment.
pub fn with_icon(icon: &str, label: &str) -> String {
    format!("{icon} {label}")
}
