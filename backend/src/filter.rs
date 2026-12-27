//! Menyaring baris. Hasilnya nomor baris, jadi isi tabel tidak perlu disalin.

use crate::cell::Cell;
use crate::dataset::{Column, ColumnType, Dataset, compare};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Filter {
    /// String kosong berarti sel kosong.
    In { values: Vec<String> },
    Range {
        #[serde(default)]
        min: Cell,
        #[serde(default)]
        max: Cell,
    },
}

/// Per nama kolom, supaya tetap berlaku saat file yang sama diperbarui.
pub type Filters = BTreeMap<String, Filter>;

fn fits(filter: &Filter, column: &Column) -> bool {
    match filter {
        Filter::In { .. } => matches!(column.kind, ColumnType::Category | ColumnType::Text),
        Filter::Range { min, max } => [min, max].into_iter().all(|bound| match bound {
            Cell::Empty => matches!(column.kind, ColumnType::Date | ColumnType::Number),
            Cell::Text(_) => column.kind == ColumnType::Date,
            Cell::Number(_) => column.kind == ColumnType::Number,
        }),
    }
}

/// Filter cocok kalau semua kolomnya ada dan jenis nilainya sesuai.
pub fn filters_fit(data: &Dataset, filters: &Filters) -> bool {
    filters.iter().all(|(name, filter)| data.column(name).is_some_and(|c| fits(filter, c)))
}

/// Pakai `filters_fit` dulu; kolom yang tidak dikenal tidak meloloskan baris apa pun.
pub fn apply(data: &Dataset, filters: &Filters, except: Option<&str>) -> Vec<usize> {
    let mut rows = data.all_rows();
    for (name, filter) in filters.iter().filter(|(name, _)| Some(name.as_str()) != except) {
        let Some(column) = data.column(name) else { return Vec::new() };
        let cell = |r: &usize| &data.rows[*r][column.index];
        match filter {
            Filter::In { values } => {
                let allowed: HashSet<&str> = values.iter().map(String::as_str).collect();
                rows.retain(|r| allowed.contains(cell(r).text().unwrap_or("")));
            }
            Filter::Range { min, max } => rows.retain(|r| {
                let cell = cell(r);
                !cell.is_empty()
                    && (min.is_empty() || compare(cell, min) != Ordering::Less)
                    && (max.is_empty() || compare(cell, max) != Ordering::Greater)
            }),
        }
    }
    rows
}

#[derive(Debug, PartialEq, Serialize)]
pub struct ValueCount {
    pub value: String,
    pub count: usize,
}

/// Semua nilai di kolom, dengan jumlah baris yang lolos filter lain. Nilai nol tetap ikut.
pub fn value_counts(data: &Dataset, column: &Column, filters: &Filters) -> Vec<ValueCount> {
    let value = |row: &[Cell]| row[column.index].text().unwrap_or("").to_owned();
    let mut counts: HashMap<String, usize> = data.rows.iter().map(|row| (value(row), 0)).collect();
    for r in apply(data, filters, Some(&column.name)) {
        *counts.entry(value(&data.rows[r])).or_default() += 1;
    }
    let mut list: Vec<_> = counts.into_iter().map(|(value, count)| ValueCount { value, count }).collect();
    list.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.value.cmp(&b.value)));
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::tests::table;

    fn data() -> Dataset {
        let raw = table("Tanggal|Kota|Qty\n2025-01-05|Medan|#1\n2025-02-05|Solo|#5\n2025-03-05||#10\n|Medan|#20");
        Dataset::build(&raw, &[])
    }

    fn filters(json: &str) -> Filters {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn menggabungkan_filter() {
        let f =
            filters(r#"{"Kota":{"kind":"in","values":["Medan","Solo"]},"Qty":{"kind":"range","min":2,"max":null}}"#);
        assert_eq!(apply(&data(), &f, None), [1, 3]);
    }

    #[test]
    fn batas_tanggal_ikut_dan_tanggal_kosong_tersaring() {
        let f = filters(r#"{"Tanggal":{"kind":"range","min":"2025-01-05","max":"2025-02-05"}}"#);
        assert_eq!(apply(&data(), &f, None), [0, 1]);
    }

    #[test]
    fn nilai_kosong_bisa_dipilih() {
        assert_eq!(apply(&data(), &filters(r#"{"Kota":{"kind":"in","values":[""]}}"#), None), [2]);
    }

    #[test]
    fn hitungan_pilihan_mengabaikan_kolom_sendiri() {
        let (data, f) = (data(), filters(r#"{"Kota":{"kind":"in","values":["Solo"]},"Qty":{"kind":"range","max":5}}"#));
        let counts: Vec<_> =
            value_counts(&data, &data.columns[1], &f).into_iter().map(|v| (v.value, v.count)).collect();
        assert_eq!(counts, [("Medan".into(), 1), ("Solo".into(), 1), (String::new(), 0)]);
    }

    #[test]
    fn mendeteksi_filter_yang_tidak_cocok() {
        let data = data();
        assert!(filters_fit(&data, &filters(r#"{"Kota":{"kind":"in","values":["Medan"]}}"#)));
        assert!(!filters_fit(&data, &filters(r#"{"Produk":{"kind":"in","values":["Kopi"]}}"#)));
        assert!(!filters_fit(&data, &filters(r#"{"Qty":{"kind":"range","min":"2025-01-01","max":null}}"#)));
    }
}
