//! Trees drawn at random from the whole tree space, or from around the shipped
//! trees, each by its number alone, so anyone can count the same ones again:
//!
//! `POINTS=0..3000 cargo test --profile ci -p telperion-core --test random_points
//! -- --ignored --nocapture`, with `NEAR=1` for those around the shipped trees.
//!
//! It runs by hand: 3,000 take about 6 minutes on four threads. Near the
//! shipped trees, 299 and 930 as drawn at 5047b72f2 took over 15 minutes each.
//!
//! A row added, or a shipped value that widens a range, draws other trees; so a
//! tree that once failed is kept as rows of its own (`every_point_grows`).
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use telperion_core::{
    catalogue::{entries, Entry, Kind},
    params,
    pipeline::{self, Request},
    presets::{by_identity, Family},
};

/// The draw's one seed; a tree's number is mixed into it.
const SEED: u64 = 0x2712_2026;

/// SplitMix64, as a share of one.
struct Draw(u64);
impl Draw {
    fn share(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

type Row = (Entry, [f64; 2]);

/// A row's range: whole, but no further than four times the largest shipped
/// value; or the shipped values' own and half their spread beyond.
fn range(row: Entry, shipped: &[Family], near: bool) -> [f64; 2] {
    let bounds = row.info().bounds;
    let own = || shipped.iter().filter_map(|f| row.get(f).number());
    let (low, high) = (own().reduce(f64::min), own().reduce(f64::max));
    if let (true, Some(low), Some(high)) = (near, low, high) {
        let more = 0.5 * (high - low);
        return [(low - more).max(bounds.low), (high + more).min(bounds.high)];
    }
    let most = 4.0 * own().fold(0.0, |m: f64, v| m.max(v.abs()));
    [
        bounds.low.max(-most).min(bounds.high),
        bounds.high.min(most).max(bounds.low),
    ]
}

/// The rows by the group they stand in, which are drawn together.
fn groups(near: bool) -> Vec<Vec<Row>> {
    let group = |row: &Entry| match row.path().rfind('/').unwrap() {
        0 => row.path(),
        end => &row.path()[..end],
    };
    let shipped: Vec<Family> = params::CATALOGUE
        .iter()
        .map(|entry| by_identity(entry.1).unwrap())
        .collect();
    let mut groups: Vec<Vec<Row>> = Vec::new();
    for row in entries().filter(|r| !r.path().ends_with("/seed") && r.path() != "/age") {
        let ranged = (row, range(row, &shipped, near));
        match groups.iter_mut().find(|g| group(&g[0].0) == group(&row)) {
            Some(rows) => rows.push(ranged),
            None => groups.push(vec![ranged]),
        }
    }
    groups
}

fn put(family: &mut Family, (row, [low, high]): &Row, draw: &mut Draw) {
    let value = low + (high - low) * draw.share();
    let whole = !matches!(row.get(family).kind(), Kind::Real | Kind::OptionalReal);
    row.set(family)
        .put(if whole { value.round() } else { value });
}

/// Tree `number`. A group whose values contradict each other is drawn again;
/// one that still does after 40 draws is drawn row by row, and a row that no
/// draw of twelve makes agree keeps the ordinary tree's value.
fn point(number: u64, groups: &[Vec<Row>]) -> Family {
    let mut draw = Draw(number.wrapping_mul(0xD134_2543_DE82_EF95) ^ SEED);
    let mut family = Family::default();
    family.skeleton.seed = number as u32 + 1;
    family.age = 1.0 + (40.0 * draw.share()).floor();
    let agrees = |family: &mut Family, rows: &[&Row], draws: usize, draw: &mut Draw| {
        let before = family.clone();
        let agreed = (0..draws).any(|_| {
            *family = before.clone();
            rows.iter().for_each(|row| put(family, row, draw));
            family.validate().is_ok()
        });
        if !agreed {
            *family = before;
        }
        agreed
    };
    for rows in groups {
        let mut rows: Vec<&Row> = rows.iter().collect();
        if agrees(&mut family, &rows, 40, &mut draw) {
            continue;
        }
        for k in (1..rows.len()).rev() {
            rows.swap(k, (draw.share() * (k + 1) as f64) as usize);
        }
        for row in rows {
            agrees(&mut family, &[row], 12, &mut draw);
        }
    }
    family
}

#[test]
#[ignore = "a count of thousands of trees, minutes on four threads"]
fn every_random_point_grows() {
    let asked = std::env::var("POINTS").unwrap_or("0..3000".into());
    let (from, to) = asked.split_once("..").expect("POINTS=from..to");
    let (from, to): (u64, u64) = (from.parse().unwrap(), to.parse().unwrap());
    let groups = groups(std::env::var("NEAR").is_ok());
    let (next, refused) = (AtomicU64::new(from), AtomicU64::new(0));
    std::thread::scope(|threads| {
        for _ in 0..4 {
            threads.spawn(|| loop {
                let number = next.fetch_add(1, Relaxed);
                if number >= to {
                    break;
                }
                if let Err(why) = pipeline::build(&point(number, &groups), Request::mesh()) {
                    refused.fetch_add(1, Relaxed);
                    println!("point {number}: {why}");
                }
            });
        }
    });
    let refused = refused.into_inner();
    println!("{refused} of {} points refused", to.saturating_sub(from));
    assert_eq!(refused, 0);
}
