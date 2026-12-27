//! Membentuk graf kemiripan dan graf hubungan.

use crate::dataset::{Column, ColumnType, Dataset};
use crate::measure::{Measure, Tally};
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Node {
    pub id: String,
    pub column: String,
    pub value: String,
    pub rows: usize,
    pub amount: f64,
    /// Rata-rata tanggal dalam hari sejak 1970; kosong kalau tidak ada tanggal.
    pub day: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Reason {
    pub column: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Edge {
    pub source: String,
    pub target: String,
    /// 0 sampai 1.
    pub strength: f64,
    /// Ciri yang paling membuat keduanya mirip; kosong di graf hubungan.
    pub reasons: Vec<Reason>,
}

#[derive(Debug, Serialize)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    /// Nilai yang tidak digambar karena melebihi batas jumlah titik.
    pub hidden: usize,
}

struct Pair {
    a: usize,
    b: usize,
    strength: f64,
}

const PER_NODE: usize = 3;
const MIN_STRENGTH: f64 = 0.1;
const MAX_REASONS: usize = 3;

fn epoch_day(iso: &str) -> Option<f64> {
    let date: NaiveDate = iso.parse().ok()?;
    Some((date - NaiveDate::default()).num_days() as f64)
}

fn collect_nodes(data: &Dataset, rows: &[usize], column: &Column, measure: Measure) -> Vec<Node> {
    let date = data.date();
    let mut groups: HashMap<&str, (Tally, f64, usize)> = HashMap::new();
    for &r in rows {
        let Some(value) = data.rows[r][column.index].text() else { continue };
        let (tally, days, dated) = groups.entry(value).or_default();
        tally.add(data, r, measure);
        if let Some(day) = date.and_then(|d| data.rows[r][d.index].text()).and_then(epoch_day) {
            *days += day;
            *dated += 1;
        }
    }
    let mut nodes: Vec<Node> = groups
        .into_iter()
        .map(|(value, (tally, days, dated))| Node {
            id: format!("{}\u{1f}{value}", column.name),
            column: column.name.clone(),
            value: value.to_owned(),
            rows: tally.rows,
            amount: tally.amount(measure),
            day: (dated > 0).then_some(days / dated as f64),
        })
        .collect();
    nodes.sort_by(|a, b| b.amount.total_cmp(&a.amount).then_with(|| a.value.cmp(&b.value)));
    nodes
}

/// Ambil beberapa hubungan terkuat dari tiap titik supaya graf tidak jadi benang kusut.
fn strongest(mut pairs: Vec<Pair>, nodes: usize) -> Vec<Pair> {
    pairs.sort_by(|x, y| y.strength.total_cmp(&x.strength).then_with(|| (x.a, x.b).cmp(&(y.a, y.b))));
    let mut used = vec![0; nodes];
    pairs.retain(|pair| {
        let keep = used[pair.a] < PER_NODE || used[pair.b] < PER_NODE;
        used[pair.a] += 1;
        used[pair.b] += 1;
        keep
    });
    pairs
}

/// Sebaran satu kolom pembanding untuk tiap titik.
struct Feature<'a> {
    column: &'a Column,
    keys: Vec<&'a str>,
    /// Selisih dari pola umum, dinormalkan. Kosong kalau tidak beda dari pola umum.
    vectors: Vec<Option<Vec<f64>>>,
}

fn feature<'a>(
    data: &'a Dataset,
    rows: &[usize],
    item: &Column,
    column: &'a Column,
    measure: Measure,
    position: &HashMap<&str, usize>,
    centered: bool,
) -> Feature<'a> {
    let mut keys: Vec<&str> = Vec::new();
    let mut key_at: HashMap<&str, usize> = HashMap::new();
    let mut common: Vec<f64> = Vec::new();
    let mut shares: Vec<HashMap<usize, f64>> = vec![HashMap::new(); position.len()];
    for &r in rows {
        let (Some(value), Some(cell)) = (data.rows[r][item.index].text(), data.rows[r][column.index].text()) else {
            continue;
        };
        let weight = measure.weight(data, r);
        if weight == 0.0 {
            continue;
        }
        // Tanggal dibandingkan per bulan.
        let key = if column.kind == ColumnType::Date { &cell[..7] } else { cell };
        let k = *key_at.entry(key).or_insert_with(|| {
            keys.push(key);
            common.push(0.0);
            keys.len() - 1
        });
        common[k] += weight;
        if let Some(&i) = position.get(value) {
            *shares[i].entry(k).or_default() += weight;
        }
    }
    let whole: f64 = common.iter().sum();
    let vectors = shares
        .iter()
        .map(|share| {
            let sum: f64 = share.values().sum();
            if sum == 0.0 {
                return None;
            }
            let mut vector: Vec<f64> = common.iter().map(|c| if centered { -c / whole } else { 0.0 }).collect();
            share.iter().for_each(|(&k, weight)| vector[k] += weight / sum);
            let norm = vector.iter().map(|v| v * v).sum::<f64>().sqrt();
            (norm > 1e-9).then(|| vector.into_iter().map(|v| v / norm).collect())
        })
        .collect();
    Feature { column, keys, vectors }
}

fn reasons(features: &[Feature], a: usize, b: usize) -> Vec<Reason> {
    let mut found: Vec<(f64, Reason)> = Vec::new();
    for feature in features {
        let (Some(x), Some(y)) = (&feature.vectors[a], &feature.vectors[b]) else { continue };
        for (k, (x, y)) in x.iter().zip(y).enumerate().filter(|(_, (x, y))| **x > 0.0 && **y > 0.0) {
            let reason = Reason { column: feature.column.name.clone(), value: feature.keys[k].to_owned() };
            found.push((x * y, reason));
        }
    }
    found.sort_by(|x, y| y.0.total_cmp(&x.0).then_with(|| x.1.value.cmp(&y.1.value)));
    found.into_iter().take(MAX_REASONS).map(|(_, reason)| reason).collect()
}

/// Seperti Connected Papers: dua titik dekat kalau polanya mirip, bukan karena muncul bersama.
/// Pola tiap titik dibandingkan dengan pola umum seluruh data, jadi "sama-sama laku di Jakarta"
/// tidak dihitung kalau semua memang laku di sana.
pub fn similarity(
    data: &Dataset,
    rows: &[usize],
    item: &Column,
    basis: &[&Column],
    measure: Measure,
    limit: usize,
) -> Graph {
    let mut nodes = collect_nodes(data, rows, item, measure);
    let total = nodes.len();
    nodes.truncate(limit);
    let position: HashMap<&str, usize> = nodes.iter().enumerate().map(|(i, n)| (n.value.as_str(), i)).collect();
    // Dengan 2-3 titik saja, selisih dari pola umum selalu berlawanan arah.
    let centered = total > 3;
    let features: Vec<Feature> = basis
        .iter()
        .filter(|c| c.index != item.index)
        .map(|c| feature(data, rows, item, c, measure, &position, centered))
        .collect();

    let mut pairs = Vec::new();
    for a in 0..nodes.len() {
        for b in a + 1..nodes.len() {
            let sum: f64 = features
                .iter()
                .filter_map(|f| {
                    Some(f.vectors[a].as_ref()?.iter().zip(f.vectors[b].as_ref()?).map(|(x, y)| x * y).sum::<f64>())
                })
                .sum();
            let strength = (sum / features.len().max(1) as f64).min(1.0);
            if strength >= MIN_STRENGTH {
                pairs.push(Pair { a, b, strength });
            }
        }
    }
    let edges = strongest(pairs, nodes.len())
        .into_iter()
        .map(|Pair { a, b, strength }| Edge {
            source: nodes[a].id.clone(),
            target: nodes[b].id.clone(),
            strength,
            reasons: reasons(&features, a, b),
        })
        .collect();
    Graph { edges, hidden: total - nodes.len(), nodes }
}

/// Menghubungkan nilai dari kolom berbeda yang muncul di baris yang sama.
pub fn relations(data: &Dataset, rows: &[usize], columns: &[&Column], measure: Measure, limit: usize) -> Graph {
    let per_column = limit.div_ceil(columns.len().max(1));
    let mut nodes: Vec<Node> = Vec::new();
    let mut hidden = 0;
    for column in columns {
        let mut found = collect_nodes(data, rows, column, measure);
        hidden += found.len().saturating_sub(per_column);
        found.truncate(per_column);
        nodes.extend(found);
    }
    let position: HashMap<(&str, &str), usize> =
        nodes.iter().enumerate().map(|(i, n)| ((n.column.as_str(), n.value.as_str()), i)).collect();
    let mut totals = vec![0.0; nodes.len()];
    let mut together: HashMap<(usize, usize), f64> = HashMap::new();
    for &r in rows {
        let weight = measure.weight(data, r);
        if weight == 0.0 {
            continue;
        }
        let present: Vec<usize> = columns
            .iter()
            .filter_map(|c| position.get(&(c.name.as_str(), data.rows[r][c.index].text()?)).copied())
            .collect();
        for (i, &a) in present.iter().enumerate() {
            totals[a] += weight;
            for &b in &present[i + 1..] {
                *together.entry((a, b)).or_default() += weight;
            }
        }
    }
    let pairs = together
        .into_iter()
        .map(|((a, b), weight)| Pair { a, b, strength: (weight / (totals[a] * totals[b]).sqrt()).min(1.0) })
        .collect();
    let edges = strongest(pairs, nodes.len())
        .into_iter()
        .map(|Pair { a, b, strength }| Edge {
            source: nodes[a].id.clone(),
            target: nodes[b].id.clone(),
            strength,
            reasons: Vec::new(),
        })
        .collect();
    Graph { nodes, edges, hidden }
}

/// Kolom dengan terlalu banyak nilai jarang membentuk pola dan membuat hitungan berat.
const MAX_BASIS_VALUES: usize = 500;

/// Kolom yang layak dipakai membandingkan kemiripan.
pub fn basis_candidates(data: &Dataset) -> Vec<&Column> {
    let mut seen = HashSet::new();
    data.dimensions()
        .into_iter()
        .filter(|c| c.distinct <= MAX_BASIS_VALUES)
        .chain(data.date())
        .filter(|c| seen.insert(c.index))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dataset::tests::table;
    use crate::measure::Agg;

    const QTY: Measure = Measure { column: Some(3), agg: Agg::Sum };

    /// Kopi & Teh laku di Medan, Sabun & Sampo laku di Solo.
    fn data() -> Dataset {
        let raw = table(
            "Produk|Kota|Tanggal|Qty
             Kopi|Medan|2025-01-01|#90
             Kopi|Solo|2025-01-01|#10
             Teh|Medan|2025-01-01|#80
             Teh|Solo|2025-01-01|#20
             Sabun|Medan|2025-03-01|#10
             Sabun|Solo|2025-03-01|#90
             Sampo|Medan|2025-03-01|#5
             Sampo|Solo|2025-03-01|#95",
        );
        Dataset::build(&raw, &[])
    }

    fn by_city(data: &Dataset, rows: &[usize], measure: Measure, limit: usize) -> Graph {
        similarity(data, rows, &data.columns[0], &[&data.columns[1]], measure, limit)
    }

    fn value(id: &str) -> &str {
        id.split('\u{1f}').nth(1).unwrap()
    }

    #[test]
    fn hanya_pola_yang_sama_yang_terhubung() {
        let data = data();
        let graph = by_city(&data, &data.all_rows(), QTY, 10);
        let mut pairs: Vec<_> = graph
            .edges
            .iter()
            .map(|e| {
                let mut pair = [value(&e.source), value(&e.target)];
                pair.sort();
                pair
            })
            .collect();
        pairs.sort();
        assert_eq!(pairs, [["Kopi", "Teh"], ["Sabun", "Sampo"]]);
    }

    #[test]
    fn alasan_kemiripan_disertakan() {
        let data = data();
        let graph = by_city(&data, &data.all_rows(), QTY, 10);
        let edge = graph.edges.iter().find(|e| value(&e.source) == "Kopi" || value(&e.target) == "Kopi").unwrap();
        assert_eq!(edge.reasons, [Reason { column: "Kota".into(), value: "Medan".into() }]);
    }

    #[test]
    fn bobot_mengikuti_ukuran() {
        let data = data();
        assert!(by_city(&data, &data.all_rows(), Measure { column: None, agg: Agg::Sum }, 10).edges.is_empty());
    }

    #[test]
    fn titik_dibatasi_dan_sisanya_dilaporkan() {
        let data = data();
        let graph = by_city(&data, &data.all_rows(), QTY, 3);
        assert_eq!((graph.nodes.len(), graph.hidden), (3, 1));
    }

    #[test]
    fn dua_titik_dan_tanpa_pembanding() {
        let data = data();
        assert_eq!(by_city(&data, &[0, 1, 2, 3], QTY, 10).edges.len(), 1);
        assert!(similarity(&data, &data.all_rows(), &data.columns[0], &[], QTY, 10).edges.is_empty());
    }

    #[test]
    fn rata_rata_tanggal() {
        let data = data();
        let graph = by_city(&data, &data.all_rows(), QTY, 10);
        let coffee = graph.nodes.iter().find(|n| n.value == "Kopi").unwrap();
        assert_eq!(coffee.day, Some(20089.0));
    }

    #[test]
    fn hubungan_hanya_antar_kolom_berbeda() {
        let data = data();
        let graph = relations(&data, &data.all_rows(), &[&data.columns[0], &data.columns[1]], QTY, 20);
        assert_eq!(graph.nodes.len(), 6);
        assert!(!graph.edges.is_empty());
        for edge in &graph.edges {
            assert_ne!(edge.source.split('\u{1f}').next(), edge.target.split('\u{1f}').next());
            assert!(edge.strength > 0.0 && edge.strength <= 1.0);
        }
    }
}
