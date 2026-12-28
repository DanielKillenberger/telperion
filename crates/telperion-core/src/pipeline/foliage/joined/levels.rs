//! A joined leaf's detail levels. The near ones draw every segment through
//! fewer of its sections, always through the fork, so the joined part stays
//! closed at each. The far ones draw neighbouring segments as one flat
//! sector that covers what they cover.
use super::{Fan, Grid};
use crate::{
    math::Vec3,
    pipeline::foliage::{levels::distance_to_triangle, Element, Level},
};
use std::{collections::HashMap, ops::Range};

/// The sectors the two coarsest levels draw a leaf as.
const SECTORS: [usize; 2] = [5, 16];

/// A run of segments and the triangles one level draws them with.
struct Part {
    segments: Range<usize>,
    triangles: Vec<[u32; 3]>,
}

/// Fills in `e`'s triangles and its levels, coarsest first. A level is kept
/// where it has at least twice the triangles of the one before.
pub(super) fn build(e: &mut Element, fan: &Fan, grid: &Grid) {
    let (all, middle, few) = rows(fan);
    let columns: Vec<_> = (0..fan.rows[0].across.len()).collect();
    let ends = [0, columns.len() / 2, columns.len() - 1];
    let fine = segments(e, grid, &all, &columns);
    let near = [&few, &middle].map(|rows| segments(e, grid, rows, &ends));
    let mut drawn = Vec::new();
    // A sector is flat, so it stands for a leaf that lies open, not for the
    // pleats of one that is nearly shut.
    let mut least = match open(e, fan, &fine) {
        true => 2,
        false => usize::MAX,
    };
    for count in SECTORS.into_iter().chain([fan.joined]) {
        if (least..=fan.joined).contains(&count) {
            drawn.push(sectors(e, fan, grid, &fine, count));
            least = 2 * count;
        }
    }
    drawn.extend(near);
    let size = |parts: &[Part]| parts.iter().map(|p| p.triangles.len()).sum::<usize>();
    let mut kept: Vec<Vec<Part>> = Vec::new();
    for level in drawn {
        let least = kept.last().map_or(1, |k| 2 * size(k));
        if size(&level) >= least && 2 * size(&level) <= size(&fine) {
            kept.push(level);
        }
    }
    let mut finer = 0.;
    let mut deviations: Vec<f64> = kept
        .iter()
        .rev()
        .map(|parts| {
            finer = deviation(e, grid, parts).max(finer * 1.001).max(1e-9);
            finer
        })
        .collect();
    deviations.reverse();
    e.indices = fine
        .into_iter()
        .flat_map(|p| p.triangles)
        .flatten()
        .collect();
    for (parts, deviation) in kept.into_iter().zip(deviations) {
        let start = e.level_indices.len() as u32;
        let triangles = parts.into_iter().flat_map(|p| p.triangles);
        e.level_indices.extend(triangles.flatten());
        e.levels.push(Level {
            indices: start..e.level_indices.len() as u32,
            deviation,
        });
    }
    let start = e.level_indices.len() as u32;
    e.level_indices.extend_from_slice(&e.indices);
    e.levels.push(Level {
        indices: start..e.level_indices.len() as u32,
        deviation: 0.,
    });
}

/// The finest level's triangles alone.
pub(super) fn fine(e: &Element, fan: &Fan, grid: &Grid) -> Vec<u32> {
    let rows: Vec<_> = (0..fan.rows.len()).collect();
    let columns: Vec<_> = (0..fan.rows[0].across.len()).collect();
    let parts = segments(e, grid, &rows, &columns).into_iter();
    parts.flat_map(|p| p.triangles).flatten().collect()
}

/// Whether the leaf's joined part covers at least a quarter of its own area
/// as each segment's face is seen.
fn open(e: &Element, fan: &Fan, fine: &[Part]) -> bool {
    let each = fine[..fan.joined].iter().zip(&fan.segments);
    let areas = each.flat_map(|(part, s)| {
        let within = |v: &u32| f64::from(e.coords[2 * *v as usize]) < fan.join + 1e-6;
        let part = part.triangles.iter().filter(move |t| t.iter().all(within));
        let normals = part.map(|t| normal(e, t));
        normals.map(|n| (n.dot(s.face).abs(), n.length()))
    });
    let (seen, own) = areas.fold((0., 0.), |(s, o), (a, b)| (s + a, o + b));
    seen >= 0.25 * own
}

/// The rows each near level draws: every one, about half of them, and the
/// base, the fork, the widest past it and the tip.
fn rows(fan: &Fan) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
    let tip = fan.rows.len() - 1;
    let wide = |r: &usize| {
        let across = &fan.rows[*r].across;
        (across[across.len() - 1].0.x - across[0].0.x).abs()
    };
    let widest = (fan.fork + 1..tip).max_by(|a, b| wide(a).total_cmp(&wide(b)));
    let must = |r: &usize| [0, fan.fork, tip].contains(r) || Some(*r) == widest;
    let all: Vec<_> = (0..=tip).collect();
    let few: Vec<_> = all.iter().copied().filter(must).collect();
    let middle = all.iter().copied().filter(|r| must(r) || r % 3 == 0);
    (all.clone(), middle.collect(), few)
}

/// Every segment's own triangles through `rows` and `columns`, those the
/// base and the tip close to a line left out.
fn segments(e: &Element, grid: &Grid, rows: &[usize], columns: &[usize]) -> Vec<Part> {
    let blade = |(i, at): (usize, &Vec<Vec<u32>>)| {
        let mut triangles = Vec::new();
        for r in rows.windows(2) {
            for c in columns.windows(2) {
                let [a, b] = [at[r[0]][c[0]], at[r[0]][c[1]]];
                let [d, f] = [at[r[1]][c[0]], at[r[1]][c[1]]];
                push(e, &mut triangles, [a, b, f]);
                push(e, &mut triangles, [a, f, d]);
            }
        }
        Part {
            segments: i..i + 1,
            triangles,
        }
    };
    grid.iter().enumerate().map(blade).collect()
}

fn push(e: &Element, out: &mut Vec<[u32; 3]>, t: [u32; 3]) {
    if normal(e, &t).length_squared() > 0. {
        out.push(t);
    }
}

/// A triangle's normal, twice its area long.
fn normal(e: &Element, t: &[u32; 3]) -> Vec3 {
    let [a, b, c] = t.map(|i| e.positions[i as usize]);
    (b - a).cross(c - a)
}

/// The leaf as `count` flat sectors. Each runs from the base through its
/// outer seams at the fork and past it to where its segments' tips stand on
/// average, as wide there as covers what the segments cover. The level's
/// vertices are its own, so a renderer hands one level over to the next whole
/// and no finger folds back to its fork on the way.
fn sectors(e: &mut Element, fan: &Fan, grid: &Grid, fine: &[Part], count: usize) -> Vec<Part> {
    let (n, fork, right) = (fan.joined, fan.fork, fan.rows[0].across.len() - 1);
    let tip = fan.rows.len() - 1;
    let mut copies = HashMap::new();
    let mut own = |e: &mut Element, v: u32| {
        *copies.entry(v).or_insert_with(|| {
            e.positions.push(e.positions[v as usize]);
            let at = 2 * v as usize;
            e.coords.extend_from_within(at..at + 2);
            e.positions.len() as u32 - 1
        })
    };
    (0..count)
        .map(|k| {
            let run = k * n / count..(k + 1) * n / count;
            let (first, last) = (run.start, run.end - 1);
            let [a, b] = [grid[first][0][0], grid[last][0][right]].map(|v| own(e, v));
            let [l, r] = [grid[first][fork][0], grid[last][fork][right]].map(|v| own(e, v));
            let at = |i: u32| e.positions[i as usize];
            let mean = |f: &dyn Fn(usize) -> Vec3| {
                run.clone().map(f).fold(Vec3::ZERO, |s, v| s + v) / run.len() as f64
            };
            let face = mean(&|i| fan.segments[i].face).normalized();
            let area = |t: &[u32; 3]| 0.5 * normal(e, t).dot(face).abs();
            let covered: f64 = fine[run.clone()]
                .iter()
                .flat_map(|p| &p.triangles)
                .map(area)
                .sum();
            let left = (covered - area(&[a, b, r]) - area(&[a, r, l])).max(0.);
            let middle = (at(l) + at(r)) * 0.5;
            let out = mean(&|i| at(grid[i][tip][0])) - middle;
            let across = at(r) - at(l);
            let (wide, height) = (across.length(), out.cross(across).dot(face).abs());
            // The outer edge's width as a share of the fork's; where even a
            // point covers too much, the sector stops short of the tips.
            let share = 2. * left / height - 1.;
            let (share, reach) = match share < 0. {
                true => (0., 1. + share),
                false => (share, 1.),
            };
            let mut triangles = Vec::new();
            let start = e.positions.len() as u32;
            if height > 1e-6 * wide * out.length() {
                for side in [-0.5, 0.5] {
                    let v = middle + out * reach + across * (side * share);
                    let v = Vec3::new(v.x as f32 as f64, v.y as f32 as f64, v.z as f32 as f64);
                    e.positions.push(v);
                    e.coords.extend([1., 0.]);
                }
                push(e, &mut triangles, [l, r, start + 1]);
                push(e, &mut triangles, [l, start + 1, start]);
            }
            push(e, &mut triangles, [a, b, r]);
            push(e, &mut triangles, [a, r, l]);
            Part {
                segments: run,
                triangles,
            }
        })
        .collect()
}

/// The farthest any vertex of a run of segments stands from the triangles
/// that draw the run, and a dropped spine's from the base it stood on.
fn deviation(e: &Element, grid: &Grid, parts: &[Part]) -> f64 {
    let at = |i: u32| e.positions[i as usize];
    let far = |p: &Part| {
        let vertices = grid[p.segments.clone()].iter().flatten().flatten();
        let off = |v: &u32| {
            let near = |t: &[u32; 3]| {
                let [a, b, c] = t.map(at);
                distance_to_triangle(at(*v), a, b, c)
            };
            p.triangles.iter().map(near).fold(f64::INFINITY, f64::min)
        };
        vertices.map(off).fold(0., f64::max)
    };
    let drawn = parts.last().map_or(0, |p| p.segments.end);
    let spines = grid[drawn..].iter().map(|s| {
        let base = at(s[0][0]);
        s.iter()
            .flatten()
            .map(|v| at(*v).distance(base))
            .fold(0., f64::max)
    });
    parts.iter().map(far).chain(spines).fold(0., f64::max)
}
