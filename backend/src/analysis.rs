//! Permintaan analisis dari frontend dan hasilnya.

use crate::cell::Cell;
use crate::dataset::{Column, ColumnType, Dataset, compare};
use crate::error::{AppError, Result};
use crate::filter::{Filter, Filters, ValueCount, apply, filters_fit, value_counts};
use crate::graph::{Graph, basis_candidates, relations, similarity};
use crate::measure::{Agg, Measure, MonthPoint, Ranked, by_month, ranking};
use crate::store::Segment;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

#[derive(Deserialize)]
pub struct MeasureInput {
    /// Kosong berarti jumlah baris.
    column: Option<String>,
    agg: Agg,
}

fn invalid(message: &str) -> AppError {
    AppError::Invalid(message.into())
}

fn column<'a>(data: &'a Dataset, name: &str, kind: ColumnType) -> Result<&'a Column> {
    data.column(name)
        .filter(|c| c.kind == kind)
        .ok_or_else(|| AppError::Invalid(format!("Kolom “{name}” tidak ada atau tipenya sudah berubah.")))
}

fn category<'a>(data: &'a Dataset, name: &str) -> Result<&'a Column> {
    column(data, name, ColumnType::Category)
}

impl MeasureInput {
    fn resolve(&self, data: &Dataset) -> Result<Measure> {
        let column = self.column.as_deref().map(|name| column(data, name, ColumnType::Number)).transpose()?;
        Ok(Measure { column: column.map(|c| c.index), agg: self.agg })
    }
}

fn filtered(data: &Dataset, filters: &Filters) -> Result<Vec<usize>> {
    if !filters_fit(data, filters) {
        return Err(invalid("Filter ini tidak cocok dengan kolom di data."));
    }
    Ok(apply(data, filters, None))
}

#[derive(Deserialize)]
pub struct ValuesQuery {
    column: String,
    filters: Filters,
}

impl ValuesQuery {
    pub fn run(&self, data: &Dataset) -> Result<Vec<ValueCount>> {
        let column = category(data, &self.column)?;
        filtered(data, &self.filters)?;
        Ok(value_counts(data, column, &self.filters))
    }
}

#[derive(Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
enum GraphMode {
    Similar { dimension: String, basis: Vec<String> },
    Related { dimensions: Vec<String> },
}

const MAX_NODES: usize = 200;
const MAX_DIMENSIONS: usize = 3;

#[derive(Deserialize)]
pub struct GraphQuery {
    filters: Filters,
    measure: MeasureInput,
    limit: usize,
    #[serde(flatten)]
    mode: GraphMode,
}

impl GraphQuery {
    pub fn run(&self, data: &Dataset) -> Result<Graph> {
        let rows = filtered(data, &self.filters)?;
        let measure = self.measure.resolve(data)?;
        let limit = self.limit.clamp(1, MAX_NODES);
        match &self.mode {
            GraphMode::Similar { dimension, basis } => {
                let chosen: Vec<_> = basis_candidates(data).into_iter().filter(|c| basis.contains(&c.name)).collect();
                Ok(similarity(data, &rows, category(data, dimension)?, &chosen, measure, limit))
            }
            GraphMode::Related { dimensions } => {
                let mut columns: Vec<&Column> = Vec::new();
                for name in dimensions.iter().take(MAX_DIMENSIONS) {
                    let column = category(data, name)?;
                    if !columns.iter().any(|c| c.index == column.index) {
                        columns.push(column);
                    }
                }
                Ok(relations(data, &rows, &columns, measure, limit))
            }
        }
    }
}

#[derive(Deserialize)]
struct Item {
    column: String,
    value: String,
}

#[derive(Deserialize)]
pub struct SummaryQuery {
    filters: Filters,
    measure: MeasureInput,
    /// Titik yang dipilih; kosong berarti semua yang tampil.
    item: Option<Item>,
}

#[derive(Serialize)]
pub struct Breakdown {
    column: String,
    items: Vec<Ranked>,
}

#[derive(Serialize)]
pub struct Summary {
    rows: usize,
    amount: f64,
    /// Bagian dari yang tampil; kosong untuk rata-rata.
    share: Option<f64>,
    trend: Vec<MonthPoint>,
    breakdowns: Vec<Breakdown>,
}

fn share(measure: Measure, amount: f64, whole: f64) -> Option<f64> {
    (measure.is_additive() && whole > 0.0).then_some(amount / whole)
}

impl SummaryQuery {
    pub fn run(&self, data: &Dataset) -> Result<Summary> {
        let mut rows = filtered(data, &self.filters)?;
        let measure = self.measure.resolve(data)?;
        let whole = measure.total(data, &rows);
        let mut own = None;
        if let Some(item) = &self.item {
            let index = category(data, &item.column)?.index;
            rows.retain(|&r| data.rows[r][index].text() == Some(&item.value));
            own = Some(index);
        }
        let amount = measure.total(data, &rows);
        let breakdowns = data
            .dimensions()
            .into_iter()
            .filter(|c| Some(c.index) != own)
            .take(3)
            .map(|c| {
                let mut items = ranking(data, &rows, c, measure);
                items.truncate(5);
                Breakdown { column: c.name.clone(), items }
            })
            .collect();
        Ok(Summary {
            rows: rows.len(),
            amount,
            share: share(measure, amount, whole),
            trend: data.date().map_or_else(Vec::new, |date| by_month(data, &rows, date, measure, None)),
            breakdowns,
        })
    }
}

#[derive(Deserialize)]
pub struct CompareQuery {
    measure: MeasureInput,
    top: Option<String>,
}

#[derive(Serialize)]
pub struct Compared {
    id: u64,
    rows: usize,
    amount: f64,
    share: Option<f64>,
    trend: Vec<MonthPoint>,
    top: Vec<Ranked>,
}

impl CompareQuery {
    /// Segmen yang kolomnya sudah tidak cocok dilewati.
    pub fn run(&self, data: &Dataset, segments: &[Segment]) -> Result<Vec<Compared>> {
        let measure = self.measure.resolve(data)?;
        let top = self.top.as_deref().map(|name| category(data, name)).transpose()?;
        let whole = measure.total(data, &data.all_rows());
        let range = data.date().and_then(|date| {
            let (first, last) = date.bounds.as_ref()?;
            Some((date, first.text()?.get(..7)?, last.text()?.get(..7)?))
        });
        let mut list: Vec<Compared> = segments
            .iter()
            .filter(|segment| filters_fit(data, &segment.filters))
            .map(|segment| {
                let rows = apply(data, &segment.filters, None);
                let amount = measure.total(data, &rows);
                let mut top = top.map_or_else(Vec::new, |c| ranking(data, &rows, c, measure));
                top.truncate(3);
                Compared {
                    id: segment.id,
                    rows: rows.len(),
                    amount,
                    share: share(measure, amount, whole),
                    trend: range.map_or_else(Vec::new, |(date, first, last)| {
                        by_month(data, &rows, date, measure, Some((first, last)))
                    }),
                    top,
                }
            })
            .collect();
        list.sort_by(|a, b| b.amount.total_cmp(&a.amount));
        Ok(list)
    }
}

const MAX_SPLIT: usize = 8;

#[derive(Deserialize)]
pub struct SplitQuery {
    column: String,
    filters: Filters,
    measure: MeasureInput,
}

impl SplitQuery {
    /// Satu segmen untuk tiap nilai terbesar, tanpa mengulang segmen yang sudah ada.
    pub fn run(&self, data: &Dataset, existing: &[Segment]) -> Result<Vec<(String, Filters)>> {
        let rows = filtered(data, &self.filters)?;
        let column = category(data, &self.column)?;
        Ok(ranking(data, &rows, column, self.measure.resolve(data)?)
            .into_iter()
            .take(MAX_SPLIT)
            .map(|Ranked { name, .. }| {
                let mut filters = self.filters.clone();
                filters.insert(column.name.clone(), Filter::In { values: vec![name.clone()] });
                (name, filters)
            })
            .filter(|(_, filters)| existing.iter().all(|s| s.filters != *filters))
            .collect())
    }
}

#[derive(Deserialize)]
struct Sort {
    column: String,
    down: bool,
}

#[derive(Deserialize)]
pub struct RowsQuery {
    filters: Filters,
    #[serde(default)]
    search: String,
    sort: Option<Sort>,
    #[serde(default)]
    page: usize,
}

#[derive(Serialize)]
pub struct RowsPage {
    total: usize,
    rows: Vec<Vec<Cell>>,
}

pub const PAGE_SIZE: usize = 100;

impl RowsQuery {
    fn find(&self, data: &Dataset) -> Result<Vec<usize>> {
        let mut rows = filtered(data, &self.filters)?;
        let search = self.search.trim().to_lowercase();
        if !search.is_empty() {
            rows.retain(|&r| data.rows[r].iter().any(|cell| cell.label().to_lowercase().contains(&search)));
        }
        if let Some(sort) = &self.sort {
            let index = data.column(&sort.column).ok_or_else(|| invalid("Kolom untuk mengurutkan tidak ada."))?.index;
            rows.sort_by(|&a, &b| {
                let (a, b) = (&data.rows[a][index], &data.rows[b][index]);
                match (a.is_empty(), b.is_empty()) {
                    (false, false) if sort.down => compare(b, a),
                    (false, false) => compare(a, b),
                    // Sel kosong selalu di bawah, ke arah mana pun diurutkan.
                    (x, y) => {
                        if x == y {
                            Ordering::Equal
                        } else {
                            x.cmp(&y)
                        }
                    }
                }
            });
        }
        Ok(rows)
    }

    pub fn run(&self, data: &Dataset) -> Result<RowsPage> {
        let found = self.find(data)?;
        let rows = found.iter().skip(self.page.saturating_mul(PAGE_SIZE)).take(PAGE_SIZE);
        Ok(RowsPage { total: found.len(), rows: rows.map(|&r| data.rows[r].clone()).collect() })
    }

    pub fn csv(&self, data: &Dataset) -> Result<Vec<u8>> {
        let failed = |e: csv::Error| AppError::Internal(e.to_string());
        // BOM membuat Excel membaca huruf non-ASCII dengan benar.
        let mut writer = csv::Writer::from_writer("\u{feff}".as_bytes().to_vec());
        writer.write_record(data.columns.iter().map(|c| safe_text(&c.name))).map_err(failed)?;
        for r in self.find(data)? {
            let cells = data.rows[r].iter().map(|cell| match cell {
                Cell::Text(s) => safe_text(s),
                other => other.label(),
            });
            writer.write_record(cells).map_err(failed)?;
        }
        writer.into_inner().map_err(|e| AppError::Internal(e.to_string()))
    }
}

/// Mencegah teks seperti `=HYPERLINK(...)` dijalankan saat CSV dibuka di Excel.
fn safe_text(text: &str) -> String {
    if text.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{text}") } else { text.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::tests::table;
    use serde::de::DeserializeOwned;

    fn data() -> Dataset {
        let raw = table("Tanggal|Kota|Qty\n2025-01-05|Medan|#1\n2025-02-05|Solo|#5\n2025-03-05||#10\n|Medan|#20");
        Dataset::build(&raw, &[])
    }

    fn query<T: DeserializeOwned>(json: &str) -> T {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn tabel_diurutkan_dicari_dan_kosong_di_bawah() {
        let sorted = |down| {
            let q: RowsQuery = query(&format!(r#"{{"filters":{{}},"sort":{{"column":"Kota","down":{down}}}}}"#));
            q.find(&data()).unwrap()
        };
        assert_eq!(sorted(false), [0, 3, 1, 2]);
        assert_eq!(sorted(true), [1, 0, 3, 2]);
        let q: RowsQuery = query(r#"{"filters":{},"search":"MED"}"#);
        assert_eq!(q.run(&data()).unwrap().total, 2);
    }

    #[test]
    fn filter_yang_tidak_cocok_ditolak() {
        let q: RowsQuery = query(r#"{"filters":{"Produk":{"kind":"in","values":["Kopi"]}}}"#);
        assert!(matches!(q.run(&data()), Err(AppError::Invalid(_))));
    }

    #[test]
    fn csv_aman_dari_rumus() {
        let data = Dataset::build(&table("Nama|Nilai\n=1+1|#-5\na,b|"), &[]);
        let bytes = query::<RowsQuery>(r#"{"filters":{}}"#).csv(&data).unwrap();
        assert_eq!(String::from_utf8(bytes).unwrap(), "\u{feff}Nama,Nilai\n'=1+1,-5\n\"a,b\",\n");
    }

    #[test]
    fn segmen_otomatis_terbesar_dulu_dan_tidak_berulang() {
        let q: SplitQuery = query(r#"{"column":"Kota","filters":{},"measure":{"column":"Qty","agg":"sum"}}"#);
        let made = q.run(&data(), &[]).unwrap();
        assert_eq!(made.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), ["Medan", "Solo"]);
        let known = [Segment { id: 1, name: "X".into(), filters: made[0].1.clone() }];
        assert_eq!(q.run(&data(), &known).unwrap().len(), 1);
    }

    #[test]
    fn perbandingan_memakai_rentang_bulan_yang_sama() {
        let q: CompareQuery = query(r#"{"measure":{"column":"Qty","agg":"sum"},"top":"Kota"}"#);
        let filters = query(r#"{"Kota":{"kind":"in","values":["Solo"]}}"#);
        let list = q.run(&data(), &[Segment { id: 7, name: "Solo".into(), filters }]).unwrap();
        assert_eq!((list[0].id, list[0].rows, list[0].amount, list[0].trend.len()), (7, 1, 5.0, 3));
        assert_eq!(list[0].share, Some(5.0 / 36.0));
    }

    #[test]
    fn ringkasan_satu_titik() {
        let q: SummaryQuery =
            query(r#"{"filters":{},"measure":{"column":"Qty","agg":"sum"},"item":{"column":"Kota","value":"Medan"}}"#);
        let summary = q.run(&data()).unwrap();
        assert_eq!((summary.rows, summary.amount, summary.share), (2, 21.0, Some(21.0 / 36.0)));
    }
}
