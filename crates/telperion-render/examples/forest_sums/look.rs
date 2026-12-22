//! The sums' pictures against the truth: every view, every cell size, with
//! and without the clumping term.
use super::{
    grid::{self, Grid},
    march::{Clumping, Shade, View},
    picture,
    stand::{self, Stand},
    truth::{self, Picture},
    views::Shot,
};
use std::{fs, path::Path, time::Instant};

/// How far a picture of the sums is from the truth over the stand's box.
#[derive(Clone, Copy, Debug)]
pub struct Score {
    pub truth: f64,
    pub cover: f64,
    /// Root mean square cover error of a pixel.
    pub spread: f64,
    /// Relative error of the mean light, and of each channel.
    pub light: f64,
    pub channels: [f64; 3],
}

const LUMA: [f64; 3] = [0.2126, 0.7152, 0.0722];

fn score(shot: &Shot, stand: &Stand, truth: &Picture, sums: &Picture) -> Score {
    let (mut n, mut a, mut b, mut square) = (0.0, 0.0, 0.0, 0.0);
    let (mut la, mut lb) = ([0.0f64; 3], [0.0f64; 3]);
    for i in 0..truth.cover.len() {
        let (x, y) = (i as u32 % truth.size.0, i as u32 / truth.size.0);
        if !shot.meets(
            shot.ray(f64::from(x) + 0.5, f64::from(y) + 0.5),
            stand.bounds,
        ) {
            continue;
        }
        let (t, s) = (f64::from(truth.cover[i]), f64::from(sums.cover[i]));
        n += 1.0;
        a += t;
        b += s;
        square += (t - s).powi(2);
        for c in 0..3 {
            la[c] += f64::from(truth.light[i][c]);
            lb[c] += f64::from(sums.light[i][c]);
        }
    }
    let luma = |v: [f64; 3]| (0..3).map(|c| v[c] * LUMA[c]).sum::<f64>();
    Score {
        truth: a / n,
        cover: (b - a) / n,
        spread: (square / n).sqrt(),
        light: luma(lb) / luma(la) - 1.0,
        channels: [0, 1, 2].map(|c| lb[c] / la[c] - 1.0),
    }
}

pub fn draw(view: &View, shot: &Shot) -> Picture {
    let size = shot.size();
    let rays = if shot.distance < 700.0 { 2 } else { 4 };
    let share = 1.0 / (rays * rays) as f32;
    let row = |y: u32| {
        let mut out = vec![(0.0f32, [0.0f32; 3]); size.0 as usize];
        for (x, pixel) in out.iter_mut().enumerate() {
            for i in 0..rays * rays {
                let part = |v: usize| (v as f64 + 0.5) / rays as f64;
                let d = shot.ray(x as f64 + part(i % rays), f64::from(y) + part(i / rays));
                let (cover, light) = view.ray(d);
                pixel.0 += cover as f32 * share;
                (0..3).for_each(|c| pixel.1[c] += light[c] as f32 * share);
            }
        }
        out
    };
    let half = size.1 / 2;
    let rows = |r: std::ops::Range<u32>| r.flat_map(row).collect::<Vec<_>>();
    let (mut top, bottom) = std::thread::scope(|s| {
        let below = s.spawn(|| rows(half..size.1));
        (rows(0..half), below.join().expect("a marching thread"))
    });
    top.extend(bottom);
    let (cover, light) = top.into_iter().unzip();
    Picture { size, cover, light }
}

/// One line a view and cell size; pictures of the cell nearest a pixel.
pub fn run(dir: &Path) -> Result<(), String> {
    let stand = stand::load(dir)?;
    let start = Instant::now();
    let levels = Grid::levels(&stand.trees);
    let added = start.elapsed().as_secs_f64() * 1e3;
    let worst = grid::check(&stand.trees, &levels)?;
    println!(
        "{} trees added into {} levels in {added:.0} ms, totals within {worst:.1e}",
        stand.trees.len(),
        levels.len()
    );
    for g in &levels {
        let (cells, index) = g.bytes();
        println!(
            "cell {} m: {} filled, {:.1} MB + {:.1} MB index",
            g.side,
            g.cells.len(),
            cells as f64 / 1048576.0,
            index as f64 / 1048576.0
        );
    }
    let total = grid::totals(levels[0].cells.iter());
    println!(
        "leaf m2 {:?} wood {:?} flower {:.1}",
        &total[..4],
        &total[4..8],
        total[8]
    );
    let (sun, paint) = (truth::sun(), stand::paint());
    let kinds = [Clumping::None, Clumping::Uneven];
    let shades: Vec<Vec<Shade>> = (levels.iter())
        .map(|g| kinds.map(|k| Shade::of(g, sun.to, k)).to_vec())
        .collect();
    let mut table = String::from("view,against,pixel_m,cell_m,clumping,truth_cover,cover_error,pixel_rms,light_error,red,green,blue\n");
    for shot in stand::shots(dir)? {
        if !super::wanted(&shot.name()) {
            continue;
        }
        let truths: Vec<(&str, Picture)> = (["truth", "traced"].into_iter())
            .filter_map(|by| {
                let path = dir.join(format!("{}.{by}", shot.name()));
                stand::load_picture(&path).ok().map(|p| (by, p))
            })
            .collect();
        if truths.is_empty() {
            continue;
        }
        let nearest = (levels.iter().enumerate())
            .min_by(|a, b| {
                let off = |g: &Grid| (g.side / shot.pixel_m()).ln().abs();
                off(a.1).total_cmp(&off(b.1))
            })
            .map_or(0, |(i, _)| i);
        let mut shown: Vec<Picture> = truths.iter().map(|t| t.1.clone()).collect();
        for (i, level) in levels.iter().enumerate() {
            for (j, kind) in kinds.iter().enumerate() {
                let view = View::new(level, shot.eye, sun, &paint, &shades[i][j], *kind);
                let sums = draw(&view, &shot);
                for (by, truth) in &truths {
                    let s = score(&shot, &stand, truth, &sums);
                    table += &format!(
                        "{},{by},{:.2},{},{kind:?},{:.3},{:+.3},{:.3},{:+.3},{:+.3},{:+.3},{:+.3}\n",
                        shot.name(),
                        shot.pixel_m(),
                        level.side,
                        s.truth,
                        s.cover,
                        s.spread,
                        s.light,
                        s.channels[0],
                        s.channels[1],
                        s.channels[2],
                    );
                }
                if i == nearest && *kind == Clumping::Uneven {
                    shown.push(sums);
                }
            }
        }
        picture::pair(&dir.join(format!("{}.png", shot.name())), &shown)?;
    }
    println!("{table}");
    fs::write(dir.join("look.csv"), table).map_err(|e| e.to_string())
}
