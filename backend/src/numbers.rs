//! Membaca angka berformat Indonesia (`1.234,5`) maupun Inggris (`1,234.5`).

struct Stripped {
    body: String,
    negative: bool,
    percent: bool,
}

const CURRENCIES: [&str; 6] = ["rp.", "rp", "idr", "usd", "$", "€"];

fn strip_minus(s: &str) -> Option<&str> {
    s.strip_prefix('-').or_else(|| s.strip_prefix('−'))
}

/// Buang mata uang, persen, dan tanda negatif; sisakan angka dan pemisahnya.
fn strip(text: &str) -> Option<Stripped> {
    let mut s = text.trim();
    let mut negative = false;
    if let Some(inner) = s.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        negative = true;
        s = inner.trim();
    }
    let percent = s.ends_with('%');
    if percent {
        s = s[..s.len() - 1].trim();
    }
    if let Some(rest) = strip_minus(s) {
        negative = true;
        s = rest.trim();
    }
    for currency in CURRENCIES {
        if s.get(..currency.len()).is_some_and(|head| head.eq_ignore_ascii_case(currency)) {
            s = s[currency.len()..].trim_start();
            break;
        }
    }
    if let Some(rest) = strip_minus(s) {
        negative = true;
        s = rest;
    }
    let compact: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let body = compact.strip_suffix(",-").unwrap_or(&compact).to_owned();
    let valid = body.starts_with(|c: char| c.is_ascii_digit())
        && body.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',');
    valid.then_some(Stripped { body, negative, percent })
}

/// Tebak pemisah desimal dari satu angka; `None` kalau ambigu, misalnya `1.234`.
fn mark_of(body: &str) -> Option<char> {
    let mark = match (body.rfind('.'), body.rfind(',')) {
        (Some(dot), Some(comma)) => return Some(if dot > comma { '.' } else { ',' }),
        (None, None) => return None,
        (Some(_), None) => '.',
        (None, Some(_)) => ',',
    };
    let parts: Vec<&str> = body.split(mark).collect();
    if parts.len() > 2 {
        return Some(if mark == '.' { ',' } else { '.' });
    }
    let thousands = parts[1].len() == 3 && parts[0].len() <= 3 && parts[0] != "0";
    (!thousands).then_some(mark)
}

/// Format ditentukan per kolom, karena satu sel saja sering ambigu.
pub fn detect_decimal_mark<'a>(values: impl Iterator<Item = &'a str>) -> Option<char> {
    let (mut dot, mut comma) = (0, 0);
    for value in values {
        match strip(value).and_then(|s| mark_of(&s.body)) {
            Some('.') => dot += 1,
            Some(_) => comma += 1,
            None => {}
        }
    }
    match (dot, comma) {
        (0, 0) => None,
        _ => Some(if dot > comma { '.' } else { ',' }),
    }
}

fn is_grouped(whole: &str) -> bool {
    let mut parts = whole.split(['.', ',']);
    let first = parts.next().map_or(0, str::len);
    (1..=3).contains(&first) && parts.all(|p| p.len() == 3)
}

/// `mark` kosong berarti semua pemisah dianggap pemisah ribuan.
pub fn parse_number(text: &str, mark: Option<char>) -> Option<f64> {
    let Stripped { body, negative, percent } = strip(text)?;
    let (whole, fraction) = match mark.and_then(|m| body.rfind(m)) {
        Some(at) => (&body[..at], &body[at + 1..]),
        None => (&body[..], ""),
    };
    let separators = ['.', ','];
    if mark.is_some_and(|m| whole.contains(m)) || fraction.contains(separators) {
        return None;
    }
    if whole.contains(separators) && !is_grouped(whole) {
        return None;
    }
    let digits: String = whole.chars().filter(char::is_ascii_digit).collect();
    let fraction = if fraction.is_empty() { "0" } else { fraction };
    let n: f64 = format!("{digits}.{fraction}").parse().ok()?;
    let signed = if negative { -n } else { n };
    Some(if percent { signed / 100.0 } else { signed })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_all(values: &[&str]) -> Vec<Option<f64>> {
        let mark = detect_decimal_mark(values.iter().copied());
        values.iter().map(|v| parse_number(v, mark)).collect()
    }

    fn some(values: &[f64]) -> Vec<Option<f64>> {
        values.iter().copied().map(Some).collect()
    }

    #[test]
    fn format_indonesia_dan_inggris() {
        assert_eq!(parse_all(&["1.234.567", "1.234,5", "900"]), some(&[1234567.0, 1234.5, 900.0]));
        assert_eq!(parse_all(&["1,234,567", "1,234.5", "900"]), some(&[1234567.0, 1234.5, 900.0]));
    }

    #[test]
    fn nilai_ambigu_memakai_konteks_kolom() {
        assert_eq!(parse_all(&["12.500", "7.000"]), some(&[12500.0, 7000.0]));
        assert_eq!(parse_all(&["1.234", "2.5"]), some(&[1.234, 2.5]));
        assert_eq!(parse_all(&["0.125", "1.250"]), some(&[0.125, 1.25]));
    }

    #[test]
    fn mata_uang_persen_dan_negatif() {
        assert_eq!(parse_all(&["Rp 1.500.000", "-Rp2.000", "(500)", "12%"]), some(&[1500000.0, -2000.0, -500.0, 0.12]));
        assert_eq!(parse_all(&["Rp 15.000,-"]), some(&[15000.0]));
    }

    #[test]
    fn menolak_teks() {
        assert_eq!(parse_all(&["A12", "1.2.3", "12 pcs", "", "é"]), vec![None; 5]);
    }
}
