use chrono::{Datelike, NaiveDate};

use crate::models::{DashboardSummary, MAX_AMOUNT_CENTS, TransactionKind};

pub fn parse_date(value: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| "Use a date in YYYY-MM-DD format.".to_string())
}

/// Parses a signed currency amount (negative, zero, or positive) with up to 2 decimal places
/// into exact integer minor units. Used for opening balances and balance reconciliation.
pub fn parse_signed_cents(input: &str) -> Result<i64, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Enter a valid numeric amount.".into());
    }
    let (negative, rest) = if let Some(after) = trimmed.strip_prefix('-') {
        (true, after.trim())
    } else if let Some(after) = trimmed.strip_prefix('+') {
        (false, after.trim())
    } else {
        (false, trimmed)
    };
    let cleaned = rest.replace(',', "");
    let mut parts = cleaned.split('.');
    let whole = parts.next().unwrap_or_default();
    let fraction = parts.next().unwrap_or("0");
    if parts.next().is_some()
        || whole.is_empty()
        || !whole.chars().all(|c| c.is_ascii_digit())
        || fraction.len() > 2
        || !fraction.chars().all(|c| c.is_ascii_digit())
    {
        return Err("Use a numeric amount with at most two decimal places.".into());
    }
    let whole_val: i64 = whole
        .parse()
        .map_err(|_| "Amount is outside the supported range.".to_string())?;
    let frac_val: i64 = format!("{fraction:0<2}")
        .parse()
        .map_err(|_| "Invalid amount.".to_string())?;
    let mag = whole_val
        .checked_mul(100)
        .and_then(|v| v.checked_add(frac_val))
        .ok_or_else(|| "Amount is outside the supported range.".to_string())?;
    if mag > MAX_AMOUNT_CENTS {
        return Err("Amount exceeds the maximum supported value.".into());
    }
    if negative {
        mag.checked_neg()
            .ok_or_else(|| "Amount is outside the supported range.".to_string())
    } else {
        Ok(mag)
    }
}

pub fn next_month(year: i32, month: u32) -> Result<(i32, u32), String> {
    if !(1..=12).contains(&month) {
        return Err("Invalid month.".into());
    }
    if month == 12 {
        Ok((year + 1, 1))
    } else {
        Ok((year, month + 1))
    }
}

pub fn prev_month(year: i32, month: u32) -> Result<(i32, u32), String> {
    if !(1..=12).contains(&month) {
        return Err("Invalid month.".into());
    }
    if month == 1 {
        Ok((year - 1, 12))
    } else {
        Ok((year, month - 1))
    }
}

pub fn period_label(date: NaiveDate) -> String {
    date.format("%B %Y").to_string()
}

#[allow(dead_code)]
pub fn format_cents(cents: i64, currency: &str) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    format!(
        "{sign}{currency} {}.{:02}",
        cents.unsigned_abs() / 100,
        cents.unsigned_abs() % 100
    )
}

pub fn currency_symbol(code: &str) -> &'static str {
    match code {
        "INR" => "₹",
        "USD" => "$",
        "EUR" => "€",
        "GBP" => "£",
        "JPY" => "¥",
        "CAD" => "C$",
        "AUD" => "A$",
        "AED" => "AED ",
        _ => "$",
    }
}

pub fn format_money(cents: i64, currency: &str, use_symbol: bool) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let whole = cents.unsigned_abs() / 100;
    let frac = cents.unsigned_abs() % 100;
    let grouped = group_thousands(whole);
    if use_symbol {
        format!("{sign}{}{grouped}.{frac:02}", currency_symbol(currency))
    } else {
        format!("{sign}{currency} {grouped}.{frac:02}")
    }
}

fn group_thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (idx, ch) in digits.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

#[allow(dead_code)]
pub fn balance_label(summary: &DashboardSummary, currency: &str) -> String {
    match summary.net_cents.cmp(&0) {
        std::cmp::Ordering::Greater => {
            format!(
                "Selected-period surplus: {}",
                format_cents(summary.net_cents, currency)
            )
        }
        std::cmp::Ordering::Less => {
            format!(
                "Selected-period deficit: {}",
                format_cents(summary.net_cents, currency)
            )
        }
        std::cmp::Ordering::Equal => "Selected-period cash flow is balanced".into(),
    }
}

pub fn month_start(date: NaiveDate) -> NaiveDate {
    date.with_day(1).unwrap_or(date)
}

pub fn kind_from_index(index: usize) -> TransactionKind {
    TransactionKind::ALL[index % TransactionKind::ALL.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{DashboardSummary, Money};

    #[test]
    fn parses_only_iso_dates() {
        assert_eq!(
            parse_date("2026-03-09").unwrap(),
            NaiveDate::from_ymd_opt(2026, 3, 9).unwrap()
        );
        assert!(parse_date("03/09/2026").is_err());
    }

    #[test]
    fn formats_negative_minor_units_without_float_rounding() {
        assert_eq!(format_cents(-12345, "USD"), "-USD 123.45");
        assert_eq!(format_cents(5, "EUR"), "EUR 0.05");
    }

    #[test]
    fn month_picker_normalizes_to_first_day() {
        assert_eq!(
            month_start(NaiveDate::from_ymd_opt(2026, 7, 29).unwrap()),
            NaiveDate::from_ymd_opt(2026, 7, 1).unwrap()
        );
    }

    #[test]
    fn month_period_cash_flow_is_not_called_account_balance() {
        let summary = DashboardSummary {
            net_cents: 500,
            ..DashboardSummary::default()
        };
        assert!(balance_label(&summary, "USD").contains("Selected-period surplus"));
        let _ = kind_from_index(0);
    }

    #[test]
    fn money_parser_rejects_float_precision_and_overflow_inputs() {
        assert_eq!(Money::parse("14.2").unwrap(), Money(1420));
        assert!(Money::parse("-0.01").is_err());
        assert!(Money::parse("1.234").is_err());
        assert!(Money::parse("92233720368547758.08").is_err());
    }
}
