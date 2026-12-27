//! Membaca berbagai penulisan tanggal menjadi `YYYY-MM-DD`.

use chrono::NaiveDate;
use regex::Regex;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DateOrder {
    DayFirst,
    MonthFirst,
}

const MONTHS: [&[&str]; 12] = [
    &["januari", "january"],
    &["februari", "february", "pebruari"],
    &["maret", "march"],
    &["april"],
    &["mei", "may"],
    &["juni", "june"],
    &["juli", "july"],
    &["agustus", "august", "agt", "ags"],
    &["september"],
    &["oktober", "october"],
    &["november", "nopember"],
    &["desember", "december"],
];

macro_rules! pattern {
    ($name:ident, $regex:literal) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($regex).expect("regex valid"));
    };
}

pattern!(YEAR_FIRST, r"^([0-9]{4})[-/.]([0-9]{1,2})[-/.]([0-9]{1,2})(?:[\sT].*)?$");
pattern!(NUMERIC, r"^([0-9]{1,2})[-/.]([0-9]{1,2})[-/.]([0-9]{4}|[0-9]{2})(?:[\sT,].*)?$");
pattern!(YEAR_MONTH, r"^([0-9]{4})[-/]([0-9]{1,2})$");
pattern!(DAY_NAME, r"(?i)^(?:[a-z']+,\s*)?([0-9]{1,2})[\s-]+([a-z]+)\.?[\s,-]+([0-9]{4}|[0-9]{2})(?:\s.*)?$");
pattern!(NAME_DAY, r"(?i)^([a-z]+)\.?\s+([0-9]{1,2}),?\s+([0-9]{4})$");
pattern!(NAME_YEAR, r"(?i)^([a-z]+)\.?[\s-]+([0-9]{4})$");

fn month_of(word: &str) -> Option<u32> {
    let word = word.to_lowercase();
    if word.len() < 3 {
        return None;
    }
    let at = MONTHS.iter().position(|names| names.iter().any(|name| name.starts_with(&word)))?;
    Some(at as u32 + 1)
}

fn iso(year: &str, month: u32, day: u32) -> Option<String> {
    let y: i32 = year.parse().ok()?;
    let y = if year.len() == 2 { 2000 + y } else { y };
    NaiveDate::from_ymd_opt(y, month, day).map(|d| d.format("%Y-%m-%d").to_string())
}

/// `03/04/2025` ambigu, jadi urutannya dilihat dari seluruh kolom. Default: hari dulu.
pub fn detect_date_order<'a>(values: impl Iterator<Item = &'a str>) -> DateOrder {
    let (mut day_first, mut month_first) = (0, 0);
    for value in values {
        let Some(m) = NUMERIC.captures(value.trim()) else { continue };
        let number = |i: usize| m[i].parse::<u32>().unwrap_or(0);
        if number(1) > 12 {
            day_first += 1;
        } else if number(2) > 12 {
            month_first += 1;
        }
    }
    if month_first > day_first { DateOrder::MonthFirst } else { DateOrder::DayFirst }
}

pub fn parse_date(text: &str, order: DateOrder) -> Option<String> {
    let s = text.trim();
    // Semua format punya minimal satu angka; ini melewati regex untuk teks biasa.
    if !s.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    if let Some(m) = YEAR_FIRST.captures(s) {
        return iso(&m[1], m[2].parse().ok()?, m[3].parse().ok()?);
    }
    if let Some(m) = NUMERIC.captures(s) {
        let (a, b) = (m[1].parse().ok()?, m[2].parse().ok()?);
        return match order {
            DateOrder::DayFirst => iso(&m[3], b, a),
            DateOrder::MonthFirst => iso(&m[3], a, b),
        };
    }
    if let Some(m) = YEAR_MONTH.captures(s) {
        return iso(&m[1], m[2].parse().ok()?, 1);
    }
    if let Some(m) = DAY_NAME.captures(s) {
        return iso(&m[3], month_of(&m[2])?, m[1].parse().ok()?);
    }
    if let Some(m) = NAME_DAY.captures(s) {
        return iso(&m[3], month_of(&m[1])?, m[2].parse().ok()?);
    }
    let m = NAME_YEAR.captures(s)?;
    iso(&m[2], month_of(&m[1])?, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_yang_umum() {
        for (input, expected) in [
            ("2025-01-31", "2025-01-31"),
            ("2025-01-31 13:45:00", "2025-01-31"),
            ("31/01/2025", "2025-01-31"),
            ("5-3-25", "2025-03-05"),
            ("17 Agustus 2025", "2025-08-17"),
            ("Senin, 6 Okt 2025", "2025-10-06"),
            ("Dec 24, 2025", "2025-12-24"),
            ("Mei 2025", "2025-05-01"),
            ("2025-07", "2025-07-01"),
        ] {
            assert_eq!(parse_date(input, DateOrder::DayFirst).as_deref(), Some(expected), "{input}");
        }
    }

    #[test]
    fn urutan_dilihat_dari_seluruh_kolom() {
        assert_eq!(detect_date_order(["03/04/2025", "25/04/2025"].into_iter()), DateOrder::DayFirst);
        assert_eq!(detect_date_order(["03/04/2025", "04/25/2025"].into_iter()), DateOrder::MonthFirst);
        assert_eq!(detect_date_order(["03/04/2025"].into_iter()), DateOrder::DayFirst);
        assert_eq!(parse_date("03/04/2025", DateOrder::MonthFirst).as_deref(), Some("2025-03-04"));
    }

    #[test]
    fn menolak_yang_bukan_tanggal() {
        for s in ["31/02/2025", "Marlboro 2000", "1.234.567", "A-12", "2025", ""] {
            assert_eq!(parse_date(s, DateOrder::DayFirst), None, "{s}");
        }
    }
}
