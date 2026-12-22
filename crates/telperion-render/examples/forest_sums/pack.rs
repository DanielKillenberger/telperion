//! The sums as another renderer reads them: every number a cell needs in 24
//! to 56 bytes, and small blocks of cells that say which of them are filled.
use super::{
    levels::{self, Sum, Sums, BY_TREE, LEVELS},
    summary::SCALES_M,
};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// Cells along a block's edge.
const BLOCK: i32 = 4;
const NONE: u32 = u32::MAX;
const MOST_WORDS: usize = 8 + SCALES_M.len();
/// The finest level written: 25 cm. No picture asks for finer cells since they
/// are two pixels wide, and those of 6 and 12 cm take more room than the
/// leaves: they are counted, not kept.
const WRITTEN: usize = 2;

/// One record: a cell, or one tree's part of it.
struct Row {
    at: [i32; 3],
    tree: u16,
    words: [u32; MOST_WORDS],
}

/// A level's records as they are gathered, tree by tree.
#[derive(Default)]
struct Rows(Vec<Row>);

#[derive(Default)]
pub struct Packed {
    levels: [Rows; LEVELS],
    /// All trees at the coarsest level that keeps them apart.
    whole: Sums,
    totals: Vec<[f64; 26]>,
    /// Records of the levels that are not written.
    counted: [usize; WRITTEN],
}

fn words(level: usize) -> usize {
    level + if level < BY_TREE { 6 } else { 8 }
}

fn unorm(v: f32) -> u32 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u32
}

fn snorm(v: f32) -> u32 {
    ((v.clamp(-1.0, 1.0) * 127.0).round() as i32 as u32) & 255
}

/// Eight bits over 26 octaves from 2^`low`: 4 % at worst. 0 stays 0.
fn octaves(v: f64, low: f64) -> u32 {
    if v <= 0.0 {
        return 0;
    }
    1 + ((v.log2() - low) / 26.0 * 254.0).round().clamp(0.0, 254.0) as u32
}

fn half(v: f32) -> u32 {
    if v <= 0.0 {
        return 0;
    }
    let (bits, bias) = (v.to_bits() + (1 << 12), 112 << 23);
    match bits > bias + (1 << 23) {
        true => ((bits - bias) >> 13).min(0x7bff),
        false => (v * 16_777_216.0).round() as u32,
    }
}

fn four(v: [u32; 4]) -> u32 {
    v[0] | v[1] << 8 | v[2] << 16 | v[3] << 24
}

/// A record's words: areas, how the sheets face as shares of their area, the
/// size of single sheets, whose they are, and how uneven they lie.
fn packed(c: &Sum, level: usize, tree: u16) -> [u32; MOST_WORDS] {
    let (leaf, wood) = (c.leaves(), c.woods());
    let mut out = [0; MOST_WORDS];
    out[0] = half(leaf) | half(wood) << 16;
    let sheets = [
        (leaf, &c.leaf_facing, &c.leaf_side),
        (wood, &c.wood_facing, &c.wood_side),
    ];
    for (i, (area, m, n)) in sheets.into_iter().enumerate() {
        let of = |v: f32| if area > 0.0 { v / area } else { 0.0 };
        out[1 + 2 * i] = four([
            unorm(of(m[0])),
            unorm(of(m[1])),
            snorm(of(m[3]) * 2.0),
            snorm(of(m[4]) * 2.0),
        ]);
        let [x, y, z] = n.map(|v| snorm(of(v)));
        out[2 + 2 * i] = four([snorm(of(m[5]) * 2.0), x, y, z]);
    }
    let unit = |shot: f32, area: f32| octaves(f64::from(shot) / f64::from(area.max(1e-12)), -24.0);
    out[5] = unit(c.leaf_shot, leaf) | unit(c.wood_shot, wood) << 8 | u32::from(tree) << 16;
    let mut next = 6;
    if level >= BY_TREE {
        out[6] = four(c.leaf.map(|v| unorm(v / leaf.max(1e-12))));
        out[7] = four(c.wood.map(|v| unorm(v / wood.max(1e-12))));
        next = 8;
    }
    // The bark's colour fills the bytes that the unevenness leaves: how much
    // is young and how much old where one tree is alone, else its mean colour,
    // as a root, which is how an eye tells dark ones apart.
    let of_wood = |v: f32| v / wood.max(1e-12);
    let bark = match level >= BY_TREE {
        true => c.bark.map(|v| unorm(of_wood(v).sqrt())),
        false => [unorm(of_wood(c.ages[0])), unorm(of_wood(c.ages[1])), 0],
    };
    for (i, (scale, uneven)) in SCALES_M.iter().zip(&c.uneven).take(level).enumerate() {
        let count = (levels::side(level) / scale).powi(3);
        let over = |k: usize, area: f32| {
            octaves(
                f64::from(uneven[k]) * count / f64::from(area.max(1e-12)).powi(2),
                -8.0,
            )
        };
        out[next] = four([
            over(0, leaf + wood),
            over(1, leaf),
            over(2, wood),
            bark.get(i).copied().unwrap_or(0),
        ]);
        next += 1;
    }
    out
}

impl Rows {
    fn push(&mut self, cells: &Sums, level: usize, tree: u16) {
        self.0.extend(cells.iter().map(|(&at, c)| Row {
            at,
            tree,
            words: packed(c, level, tree),
        }));
    }

    /// The level's file: a block number for every place in the box, the
    /// blocks (first cell and 64 bits), where each cell's records begin, and
    /// the records.
    fn write(mut self, path: &Path, level: usize, low: [i32; 3]) -> Result<Value, String> {
        let low = low.map(|v| v << (LEVELS - 1 - level));
        let block = |at: &[i32; 3], a: usize| (at[a] - low[a]) / BLOCK;
        let mut dims = [0i32; 3];
        for row in &self.0 {
            (0..3).for_each(|a| dims[a] = dims[a].max(block(&row.at, a) + 1));
        }
        let place = |at: &[i32; 3]| {
            let b: [i32; 3] = std::array::from_fn(|a| block(at, a));
            let bit = (0..3).fold(0, |s, a| s | ((at[a] - low[a]) % BLOCK) << (2 * a));
            (b[0] + dims[0] * (b[1] + dims[1] * b[2]), bit)
        };
        self.0.sort_unstable_by_key(|r| (place(&r.at), r.tree));
        let mut index = vec![NONE; dims.iter().product::<i32>() as usize];
        let mut blocks: Vec<[u32; 3]> = Vec::new();
        let mut first: Vec<u32> = Vec::new();
        let mut was = None;
        for (i, row) in self.0.iter().enumerate() {
            let (slot, bit) = place(&row.at);
            if was == Some((slot, bit)) {
                continue;
            }
            was = Some((slot, bit));
            if index[slot as usize] == NONE {
                index[slot as usize] = blocks.len() as u32;
                blocks.push([first.len() as u32, 0, 0]);
            }
            let own = blocks.last_mut().expect("a block was just made");
            own[1 + bit as usize / 32] |= 1 << (bit % 32);
            first.push(i as u32);
        }
        let cells = first.len();
        first.push(self.0.len() as u32);
        let (stride, records) = (words(level), self.0.len());
        let mut all = index;
        let mut at = vec![0, all.len()];
        all.extend(blocks.iter().flatten());
        at.push(all.len());
        all.append(&mut first);
        at.push(all.len());
        self.0.iter().for_each(|r| all.extend(&r.words[..stride]));
        fs::write(path, bytemuck::cast_slice(&all)).map_err(|e| e.to_string())?;
        println!(
            "{} m: {cells} cells, {records} records of {} bytes, {} blocks, {:.1} MB",
            levels::side(level),
            stride * 4,
            blocks.len(),
            all.len() as f64 * 4.0 / 1048576.0,
        );
        Ok(json!({
            "side": levels::side(level), "words": stride, "scales": level, "byTree": level < BY_TREE,
            "blocks": dims, "index": at[0], "filled": at[1], "first": at[2], "records": at[3],
            "size": all.len(), "cells": cells, "parts": records,
        }))
    }
}

impl Packed {
    /// Adds a tree, given in cells of the finest level.
    pub fn add(&mut self, tree: u16, finest: Sums) {
        self.totals.push(levels::total(&finest));
        let mut cells = finest;
        for level in 0..BY_TREE {
            if level > 0 {
                cells = levels::raise(&cells, level);
            }
            match level < WRITTEN {
                true => self.counted[level] += cells.len(),
                false => self.levels[level].push(&cells, level, tree),
            }
        }
        for (key, cell) in cells {
            self.whole.entry(key).or_default().add(&cell);
        }
    }

    /// Writes `sums-<level>.words` for every level, and says how they lie.
    pub fn write(self, dir: &Path) -> Result<Value, String> {
        let mut rows = self.levels;
        let mut cells = self.whole;
        let want: Vec<f64> = (0..26)
            .map(|i| self.totals.iter().map(|t| t[i]).sum())
            .collect();
        for (level, own) in rows.iter_mut().enumerate().skip(BY_TREE) {
            cells = levels::raise(&cells, level);
            own.push(&cells, level, 0);
        }
        let most = want.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        let off = levels::total(&cells).into_iter().zip(&want);
        let off = off.fold(0.0f64, |a, (g, w)| a.max((g - w).abs() / most));
        println!("the coarsest level is {off:.1e} from the trees' own total at the worst");
        let end = |pick: fn(i32, i32) -> i32, a: usize| {
            cells.keys().map(|k| k[a]).reduce(pick).ok_or("no cells")
        };
        let low = [end(i32::min, 0)?, end(i32::min, 1)?, end(i32::min, 2)?];
        let high = [end(i32::max, 0)?, end(i32::max, 1)?, end(i32::max, 2)?];
        let coarsest = levels::side(LEVELS - 1);
        for (level, n) in self.counted.iter().enumerate() {
            let mb = (n * words(level) * 4) as f64 / 1048576.0;
            println!(
                "{} m: {n} records, {mb:.1} MB, not written",
                levels::side(level)
            );
        }
        let made = (rows.into_iter().enumerate().skip(WRITTEN))
            .map(|(level, own)| own.write(&dir.join(format!("sums-{level}.words")), level, low))
            .collect::<Result<Vec<_>, _>>()?;
        let size: [f64; 3] = std::array::from_fn(|a| f64::from(high[a] - low[a] + 1) * coarsest);
        Ok(json!({
            "origin": low.map(|v| f64::from(v) * coarsest),
            "size": size,
            "levels": made,
        }))
    }
}
