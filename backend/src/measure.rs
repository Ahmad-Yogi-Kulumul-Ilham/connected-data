//! Menghitung ukuran: jumlah baris, total, atau rata-rata sebuah kolom angka.

use crate::dataset::{Column, Dataset};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Agg {
    Sum,
    Avg,
}

#[derive(Clone, Copy, Debug)]
pub struct Measure {
    /// Kosong berarti jumlah baris.
    pub column: Option<usize>,
    pub agg: Agg,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Tally {
    pub rows: usize,
    sum: f64,
    /// Baris yang nilainya terisi, untuk rata-rata.
    filled: usize,
}

impl Tally {
    pub fn add(&mut self, data: &Dataset, row: usize, measure: Measure) {
        self.rows += 1;
        if let Some(value) = measure.column.and_then(|c| data.rows[row][c].number()) {
            self.sum += value;
            self.filled += 1;
        }
    }

    pub fn amount(&self, measure: Measure) -> f64 {
        match (measure.column, measure.agg) {
            (None, _) => self.rows as f64,
            (_, Agg::Sum) => self.sum,
            (_, Agg::Avg) if self.filled > 0 => self.sum / self.filled as f64,
            _ => 0.0,
        }
    }
}

impl Measure {
    /// Persentase hanya masuk akal kalau bagian-bagiannya bisa dijumlahkan.
    pub fn is_additive(&self) -> bool {
        self.column.is_none() || self.agg == Agg::Sum
    }

    /// Bobot baris saat membandingkan pola; tanpa penjumlahan, setiap baris bernilai sama.
    pub fn weight(&self, data: &Dataset, row: usize) -> f64 {
        match self.column {
            Some(c) if self.agg == Agg::Sum => data.rows[row][c].number().unwrap_or(0.0).max(0.0),
            _ => 1.0,
        }
    }

    pub fn total(&self, data: &Dataset, rows: &[usize]) -> f64 {
        let mut tally = Tally::default();
        rows.iter().for_each(|&r| tally.add(data, r, *self));
        tally.amount(*self)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Ranked {
    pub name: String,
    pub amount: f64,
}

/// Nilai kolom dari yang terbesar. Sel kosong tidak dihitung.
pub fn ranking(data: &Dataset, rows: &[usize], column: &Column, measure: Measure) -> Vec<Ranked> {
    let mut groups: HashMap<&str, Tally> = HashMap::new();
    for &r in rows {
        if let Some(value) = data.rows[r][column.index].text() {
            groups.entry(value).or_default().add(data, r, measure);
        }
    }
    let mut list: Vec<_> =
        groups.into_iter().map(|(name, t)| Ranked { name: name.to_owned(), amount: t.amount(measure) }).collect();
    list.sort_by(|a, b| b.amount.total_cmp(&a.amount).then_with(|| a.name.cmp(&b.name)));
    list
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MonthPoint {
    pub month: String,
    pub amount: f64,
}

/// Batas ini menjaga dari salah ketik tahun, misalnya 0205.
const MAX_MONTHS: usize = 1200;

fn months_between(first: &str, last: &str) -> Vec<String> {
    let mut parts = first.split('-').map(|p| p.parse::<u32>().unwrap_or(1));
    let (mut year, mut month) = (parts.next().unwrap_or(1), parts.next().unwrap_or(1));
    let mut months = Vec::new();
    while months.len() < MAX_MONTHS {
        let key = format!("{year:04}-{month:02}");
        if key.as_str() > last {
            break;
        }
        months.push(key);
        month += 1;
        if month > 12 {
            (year, month) = (year + 1, 1);
        }
    }
    months
}

/// Bulan tanpa data tetap muncul sebagai 0 supaya garis tren tidak menyesatkan.
/// `range` menyamakan rentang bulan antar segmen yang dibandingkan.
pub fn by_month(
    data: &Dataset,
    rows: &[usize],
    date: &Column,
    measure: Measure,
    range: Option<(&str, &str)>,
) -> Vec<MonthPoint> {
    let mut groups: HashMap<&str, Tally> = HashMap::new();
    for &r in rows {
        if let Some(day) = data.rows[r][date.index].text() {
            groups.entry(&day[..7]).or_default().add(data, r, measure);
        }
    }
    let Some((first, last)) = range.or_else(|| Some((*groups.keys().min()?, *groups.keys().max()?))) else {
        return Vec::new();
    };
    months_between(first, last)
        .into_iter()
        .map(|month| MonthPoint {
            amount: groups.get(month.as_str()).copied().unwrap_or_default().amount(measure),
            month,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::tests::table;

    fn data() -> Dataset {
        Dataset::build(&table("Tanggal|Kota|Qty\n2024-12-05|Medan|#10\n2025-02-01|Medan|#20\n2025-02-09|Solo|"), &[])
    }

    #[test]
    fn total_rata_rata_dan_jumlah_baris() {
        let data = data();
        let amount = |column, agg| Measure { column, agg }.total(&data, &data.all_rows());
        assert_eq!(amount(Some(2), Agg::Sum), 30.0);
        assert_eq!(amount(Some(2), Agg::Avg), 15.0);
        assert_eq!(amount(None, Agg::Sum), 3.0);
    }

    #[test]
    fn peringkat_dari_yang_terbesar() {
        let data = data();
        let list = ranking(&data, &data.all_rows(), &data.columns[1], Measure { column: Some(2), agg: Agg::Sum });
        assert_eq!(list[0], Ranked { name: "Medan".into(), amount: 30.0 });
        assert_eq!(list[1].name, "Solo");
    }

    #[test]
    fn bulan_kosong_terisi_nol() {
        let data = data();
        let measure = Measure { column: Some(2), agg: Agg::Sum };
        let points = by_month(&data, &data.all_rows(), &data.columns[0], measure, None);
        let points: Vec<_> = points.iter().map(|p| (p.month.as_str(), p.amount)).collect();
        assert_eq!(points, [("2024-12", 10.0), ("2025-01", 0.0), ("2025-02", 20.0)]);
        assert!(by_month(&data, &[], &data.columns[0], measure, None).is_empty());
        assert!(months_between("2025-02", "2025-01").is_empty());
    }
}
