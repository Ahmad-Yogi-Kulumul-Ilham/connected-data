//! Membandingkan dua periode, misalnya bulan ini dengan bulan lalu.

use crate::analysis::{MeasureInput, category, filtered, invalid};
use crate::dataset::Dataset;
use crate::error::Result;
use crate::filter::Filters;
use crate::measure::Tally;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Tanggal awal dan akhir ikut dihitung.
#[derive(Deserialize)]
struct Period {
    from: NaiveDate,
    to: NaiveDate,
}

#[derive(Deserialize)]
pub struct PeriodQuery {
    /// Filter tanggal diabaikan karena tanggalnya ditentukan oleh kedua periode.
    filters: Filters,
    measure: MeasureInput,
    dimension: Option<String>,
    current: Period,
    previous: Period,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Change {
    name: String,
    current: f64,
    previous: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct PeriodTotal {
    rows: usize,
    amount: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PeriodReport {
    current: PeriodTotal,
    previous: PeriodTotal,
    /// Dari perubahan terbesar, naik maupun turun.
    changes: Vec<Change>,
    /// Jumlah nilai sebelum dipotong.
    total_changes: usize,
}

const MAX_CHANGES: usize = 100;

impl PeriodQuery {
    pub fn run(&self, data: &Dataset) -> Result<PeriodReport> {
        let date = data.date().ok_or_else(|| invalid("Data ini tidak punya kolom tanggal."))?;
        if self.current.from > self.current.to || self.previous.from > self.previous.to {
            return Err(invalid("Tanggal awal periode harus sebelum tanggal akhirnya."));
        }
        let measure = self.measure.resolve(data)?;
        let dimension = self.dimension.as_deref().map(|name| category(data, name)).transpose()?;
        let mut filters = self.filters.clone();
        filters.remove(&date.name);
        let rows = filtered(data, &filters)?;

        // Indeks 0 untuk periode sekarang, 1 untuk periode sebelumnya.
        let ranges = [&self.current, &self.previous].map(|p| (p.from.to_string(), p.to.to_string()));
        let mut totals = [Tally::default(); 2];
        let mut groups: HashMap<&str, [Tally; 2]> = HashMap::new();
        for r in rows {
            let Some(day) = data.rows[r][date.index].text() else { continue };
            for (i, (from, to)) in ranges.iter().enumerate() {
                if day < from.as_str() || day > to.as_str() {
                    continue;
                }
                totals[i].add(data, r, measure);
                if let Some(column) = dimension {
                    let value = data.rows[r][column.index].text().unwrap_or("");
                    groups.entry(value).or_default()[i].add(data, r, measure);
                }
            }
        }

        let mut changes: Vec<Change> = groups
            .into_iter()
            .map(|(name, [current, previous])| Change {
                name: name.to_owned(),
                current: current.amount(measure),
                previous: previous.amount(measure),
            })
            .collect();
        let size = |c: &Change| (c.current - c.previous).abs();
        changes.sort_by(|a, b| size(b).total_cmp(&size(a)).then_with(|| a.name.cmp(&b.name)));
        let total_changes = changes.len();
        changes.truncate(MAX_CHANGES);
        let [current, previous] = totals.map(|t| PeriodTotal { rows: t.rows, amount: t.amount(measure) });
        Ok(PeriodReport { current, previous, changes, total_changes })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::tests::table;
    use crate::error::AppError;

    fn data() -> Dataset {
        let raw = table(
            "Tanggal|Kota|Qty
             2025-01-31|Medan|#10
             2025-01-31|Solo|#4
             2025-02-01|Medan|#3
             2025-02-28|Bogor|#5
             2025-02-28||#1
             2025-03-01|Medan|#99
             |Medan|#50",
        );
        Dataset::build(&raw, &[])
    }

    fn run(json: &str) -> Result<PeriodReport> {
        let base = r#""measure":{"column":"Qty","agg":"sum"},"dimension":"Kota""#;
        serde_json::from_str::<PeriodQuery>(&format!("{{{base},{json}}}")).unwrap().run(&data())
    }

    const MONTHS: &str = r#""current":{"from":"2025-02-01","to":"2025-02-28"},
                            "previous":{"from":"2025-01-01","to":"2025-01-31"}"#;

    #[test]
    fn perubahan_terbesar_dulu_dan_jumlahnya_cocok() {
        let report = run(&format!(r#""filters":{{}},{MONTHS}"#)).unwrap();
        assert_eq!(report.current, PeriodTotal { rows: 3, amount: 9.0 });
        assert_eq!(report.previous, PeriodTotal { rows: 2, amount: 14.0 });
        let changes: Vec<_> = report.changes.iter().map(|c| (c.name.as_str(), c.current, c.previous)).collect();
        assert_eq!(changes, [("Medan", 3.0, 10.0), ("Bogor", 5.0, 0.0), ("Solo", 0.0, 4.0), ("", 1.0, 0.0)]);
        assert_eq!(changes.iter().map(|c| c.1).sum::<f64>(), report.current.amount);
    }

    #[test]
    fn filter_tanggal_diabaikan_dan_filter_lain_dipakai() {
        let filters = r#""filters":{"Tanggal":{"kind":"range","min":"2025-03-01","max":null},
                                    "Kota":{"kind":"in","values":["Medan"]}}"#;
        let report = run(&format!("{filters},{MONTHS}")).unwrap();
        assert_eq!((report.current.amount, report.previous.amount, report.total_changes), (3.0, 10.0, 1));
    }

    #[test]
    fn periode_terbalik_ditolak() {
        let wrong = r#""filters":{},"current":{"from":"2025-02-28","to":"2025-02-01"},
                       "previous":{"from":"2025-01-01","to":"2025-01-31"}"#;
        assert!(matches!(run(wrong), Err(AppError::Invalid(_))));
    }
}
