//! Menentukan tipe kolom dan merapikan isi tabel.

use crate::cell::{Cell, RawTable};
use crate::dates::{DateOrder, detect_date_order, parse_date};
use crate::numbers::{detect_decimal_mark, parse_number};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColumnType {
    Category,
    Date,
    Number,
    Text,
}

impl ColumnType {
    pub fn as_str(self) -> &'static str {
        match self {
            ColumnType::Category => "category",
            ColumnType::Date => "date",
            ColumnType::Number => "number",
            ColumnType::Text => "text",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::Category, Self::Date, Self::Number, Self::Text].into_iter().find(|t| t.as_str() == s)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Column {
    pub name: String,
    pub index: usize,
    #[serde(rename = "type")]
    pub kind: ColumnType,
    pub distinct: usize,
    /// Sel yang terisi tapi tidak bisa dibaca sebagai tipe kolom ini.
    pub invalid: usize,
    /// Nilai terkecil dan terbesar, hanya untuk tanggal dan angka.
    pub bounds: Option<(Cell, Cell)>,
}

#[derive(Debug)]
pub struct Dataset {
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Cell>>,
}

/// Minimal segini bagian kolom harus terbaca supaya dianggap tanggal atau angka.
const MAJORITY: f64 = 0.9;
const BLANKS: [&str; 7] = ["", "-", "–", "n/a", "#n/a", "null", "nan"];

static ID_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|[\s_.-])(id|no|nomor|nomer|kode|code|nik|npwp|sku|telp|telepon|hp|phone|invoice|faktur|resi)($|[\s_.-])")
        .expect("regex valid")
});
static PRODUCT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)produk|product|barang|item|menu|merek|brand").expect("regex valid"));
static LOCATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)lokasi|location|kota|city|provinsi|cabang|branch|wilayah|region|area|toko|store|negara|country")
        .expect("regex valid")
});

pub fn is_location(column: &Column) -> bool {
    LOCATION.is_match(&column.name)
}

fn is_blank(cell: &Cell) -> bool {
    match cell {
        Cell::Empty => true,
        Cell::Number(_) => false,
        Cell::Text(s) => BLANKS.contains(&s.trim().to_lowercase().as_str()),
    }
}

struct Converter {
    order: DateOrder,
    mark: Option<char>,
}

impl Converter {
    fn new(values: &[&Cell]) -> Self {
        let texts = || values.iter().filter_map(|c| c.text());
        Converter { order: detect_date_order(texts()), mark: detect_decimal_mark(texts()) }
    }

    fn convert(&self, cell: &Cell, kind: ColumnType) -> Cell {
        match (kind, cell) {
            (ColumnType::Date, Cell::Text(s)) => parse_date(s, self.order).map_or(Cell::Empty, Cell::Text),
            (ColumnType::Date, _) => Cell::Empty,
            (ColumnType::Number, Cell::Text(s)) => parse_number(s, self.mark).map_or(Cell::Empty, Cell::Number),
            (ColumnType::Number, _) => cell.clone(),
            _ => Cell::Text(cell.label()),
        }
    }

    fn mostly(&self, values: &[&Cell], kind: ColumnType) -> bool {
        let readable = values.iter().filter(|c| !self.convert(c, kind).is_empty()).count();
        readable as f64 >= values.len() as f64 * MAJORITY
    }
}

fn infer_type(name: &str, values: &[&Cell], converter: &Converter) -> ColumnType {
    if values.is_empty() {
        return ColumnType::Text;
    }
    if converter.mostly(values, ColumnType::Date) {
        return ColumnType::Date;
    }
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let leading_zero =
        |c: &&Cell| c.text().map(str::trim).is_some_and(|s| s.len() > 1 && s.starts_with('0') && digits(s));
    let is_id = ID_NAME.is_match(name) || values.iter().any(leading_zero);
    let lower = name.to_lowercase();
    let labels: Vec<String> = values.iter().map(|c| c.label()).collect();
    let is_year =
        (lower.contains("tahun") || lower.contains("year")) && labels.iter().all(|s| s.len() == 4 && digits(s));
    if !is_id && !is_year && converter.mostly(values, ColumnType::Number) {
        return ColumnType::Number;
    }
    let total = values.len();
    let distinct = labels.iter().collect::<HashSet<_>>().len();
    let long = labels.iter().map(|s| s.chars().count()).sum::<usize>() > 60 * total;
    if long || (is_id && distinct == total && total > 1) {
        return ColumnType::Text;
    }
    if distinct <= 30 || distinct * 2 <= total { ColumnType::Category } else { ColumnType::Text }
}

fn bounds(rows: &[Vec<Cell>], index: usize) -> Option<(Cell, Cell)> {
    let mut found: Option<(&Cell, &Cell)> = None;
    for cell in rows.iter().map(|r| &r[index]).filter(|c| !c.is_empty()) {
        found = Some(match found {
            None => (cell, cell),
            Some((min, max)) => (
                if compare(cell, min).is_lt() { cell } else { min },
                if compare(cell, max).is_gt() { cell } else { max },
            ),
        });
    }
    found.map(|(min, max)| (min.clone(), max.clone()))
}

/// Urutan dua sel yang setipe.
pub fn compare(a: &Cell, b: &Cell) -> std::cmp::Ordering {
    match (a, b) {
        (Cell::Number(x), Cell::Number(y)) => x.total_cmp(y),
        (Cell::Text(x), Cell::Text(y)) => x.cmp(y),
        _ => std::cmp::Ordering::Equal,
    }
}

impl Dataset {
    /// `overrides` berisi tipe pilihan pengguna untuk tiap kolom, sesuai urutan kolom.
    pub fn build(raw: &RawTable, overrides: &[Option<ColumnType>]) -> Self {
        let mut rows = vec![vec![Cell::Empty; raw.headers.len()]; raw.rows.len()];
        let mut columns = Vec::with_capacity(raw.headers.len());
        for (index, name) in raw.headers.iter().enumerate() {
            let cells = || raw.rows.iter().map(|row| row.get(index).filter(|c| !is_blank(c)));
            let values: Vec<&Cell> = cells().flatten().collect();
            let converter = Converter::new(&values);
            let kind = overrides.get(index).copied().flatten().unwrap_or_else(|| infer_type(name, &values, &converter));
            let mut invalid = 0;
            for (row, cell) in rows.iter_mut().zip(cells()) {
                let Some(cell) = cell else { continue };
                row[index] = converter.convert(cell, kind);
                invalid += usize::from(row[index].is_empty());
            }
            let distinct =
                rows.iter().filter(|r| !r[index].is_empty()).map(|r| r[index].label()).collect::<HashSet<_>>().len();
            let bounds = matches!(kind, ColumnType::Date | ColumnType::Number).then(|| bounds(&rows, index)).flatten();
            columns.push(Column { name: name.clone(), index, kind, distinct, invalid, bounds });
        }
        Dataset { columns, rows }
    }

    pub fn column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.name == name)
    }

    pub fn date(&self) -> Option<&Column> {
        self.columns.iter().find(|c| c.kind == ColumnType::Date)
    }

    /// Kolom kategori, dari yang paling mungkin dicari: produk, lokasi, lalu sisanya.
    pub fn dimensions(&self) -> Vec<&Column> {
        let rank = |c: &Column| match () {
            _ if PRODUCT.is_match(&c.name) => 0,
            _ if is_location(c) => 1,
            _ => 2,
        };
        let mut found: Vec<&Column> =
            self.columns.iter().filter(|c| c.kind == ColumnType::Category && c.distinct > 0).collect();
        found.sort_by_key(|c| (rank(c), c.index));
        found
    }

    pub fn all_rows(&self) -> Vec<usize> {
        (0..self.rows.len()).collect()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Tabel dari teks: baris pertama header, sel dipisah `|`, angka ditulis dengan awalan `#`.
    pub fn table(text: &str) -> RawTable {
        let mut lines = text.trim().lines().map(|l| l.trim().split('|'));
        let headers = lines.next().unwrap().map(str::to_owned).collect();
        let cell = |s: &str| match s.strip_prefix('#') {
            Some(n) => Cell::Number(n.parse().unwrap()),
            None if s.is_empty() => Cell::Empty,
            None => Cell::from(s),
        };
        RawTable { headers, rows: lines.map(|l| l.map(cell).collect()).collect() }
    }

    fn raw() -> RawTable {
        table(
            "Tanggal|Kota|Produk|No Invoice|Penjualan|Tahun
             01/02/2025| Bandung |Kopi|001|1.500.000|#2025
             15/02/2025|Bandung|Teh|002|750.000|#2025
             20/02/2025|Medan|Kopi|003|-|#2025",
        )
    }

    #[test]
    fn menebak_tipe_kolom() {
        use ColumnType::*;
        let kinds: Vec<_> = Dataset::build(&raw(), &[]).columns.iter().map(|c| c.kind).collect();
        assert_eq!(kinds, [Date, Category, Category, Text, Number, Category]);
    }

    #[test]
    fn merapikan_nilai() {
        let data = Dataset::build(&raw(), &[]);
        assert_eq!(data.rows[0][0], Cell::from("2025-02-01"));
        assert_eq!(data.rows[0][1], Cell::from("Bandung"));
        assert_eq!(data.rows[0][4], Cell::Number(1500000.0));
        assert_eq!(data.rows[0][5], Cell::from("2025"));
        assert_eq!(data.rows[2][4], Cell::Empty);
        assert_eq!((data.columns[1].distinct, data.columns[4].invalid), (2, 0));
        assert_eq!(data.columns[0].bounds, Some((Cell::from("2025-02-01"), Cell::from("2025-02-20"))));
    }

    #[test]
    fn menghitung_sel_yang_tidak_terbaca() {
        let rows = (0..20).map(|i| vec![Cell::Text(if i == 0 { "rusak".into() } else { i.to_string() })]).collect();
        let data = Dataset::build(&RawTable { headers: vec!["Qty".into()], rows }, &[]);
        assert_eq!((data.columns[0].kind, data.columns[0].invalid), (ColumnType::Number, 1));
    }

    #[test]
    fn mengikuti_tipe_pilihan_pengguna() {
        let data = Dataset::build(&raw(), &[None, None, None, None, Some(ColumnType::Category)]);
        assert_eq!(data.rows[0][4], Cell::from("1.500.000"));
    }

    #[test]
    fn produk_lalu_lokasi() {
        let data = Dataset::build(&raw(), &[]);
        let names: Vec<_> = data.dimensions().iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Produk", "Kota", "Tahun"]);
    }
}
