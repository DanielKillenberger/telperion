//! What an eye sees change when a stand grown another way gives place to the
//! same trees grown in full: both drawn from their sums, pixel by pixel (R5).
use super::{
    grid::Grid,
    look,
    march::{Clumping, Shade, View},
    stand,
    truth::{self, Picture},
    views::Shot,
};
use std::path::Path;

fn luma(p: &Picture, i: usize) -> f64 {
    let of = [0.2126, 0.7152, 0.0722];
    (0..3).map(|c| f64::from(p.light[i][c]) * of[c]).sum()
}

fn pictures(dir: &Path, shots: &[Shot]) -> Result<Vec<Picture>, String> {
    let levels = Grid::levels(&stand::load(dir)?.trees);
    let (sun, paint) = (truth::sun(), stand::paint());
    let kind = Clumping::Uneven;
    let shades: Vec<Shade> = levels.iter().map(|g| Shade::of(g, sun.to, kind)).collect();
    let draw = |shot: &Shot| {
        let off = |g: &Grid| (g.side / shot.pixel_m()).ln().abs();
        let near = (0..levels.len()).min_by(|&a, &b| off(&levels[a]).total_cmp(&off(&levels[b])));
        let i = near.expect("a level");
        look::draw(
            &View::new(&levels[i], shot.eye, sun, &paint, &shades[i], kind),
            shot,
        )
    };
    Ok(shots.iter().map(draw).collect())
}

/// One line a view: the pixel, then what changes in cover and brightness.
pub fn run(full: &Path, others: &[&str]) -> Result<(), String> {
    let shots: Vec<Shot> = (stand::shots(full)?.into_iter())
        .filter(|s| super::wanted(&s.name()))
        .collect();
    let base = pictures(full, &shots)?;
    println!("stand,view,pixel_m,cover,cover_step,cover_pixel_rms,light_step,light_pixel_rms,light_8px_rms");
    for dir in others {
        let name = Path::new(dir)
            .file_name()
            .map_or("", |n| n.to_str().unwrap_or(""));
        for ((shot, a), b) in shots
            .iter()
            .zip(&base)
            .zip(pictures(Path::new(dir), &shots)?)
        {
            let lit: Vec<usize> = (0..a.cover.len())
                .filter(|&i| a.cover[i] > 0.02 || b.cover[i] > 0.02)
                .collect();
            let n = lit.len() as f64;
            let sum = |f: &dyn Fn(usize) -> f64| lit.iter().map(|&i| f(i)).sum::<f64>() / n;
            let cover = |p: &Picture, i: usize| f64::from(p.cover[i]);
            let light = sum(&|i| luma(a, i));
            // Blocks of 8 pixels: the patches an eye takes in at once.
            let wide = a.size.0.div_ceil(8) as usize;
            let mut blocks = vec![0.0; wide * a.size.1.div_ceil(8) as usize];
            let mut held = vec![0.0; blocks.len()];
            for &i in &lit {
                let at = i % a.size.0 as usize / 8 + wide * (i / a.size.0 as usize / 8);
                blocks[at] += luma(&b, i) - luma(a, i);
                held[at] += 1.0;
            }
            let full: Vec<f64> = (blocks.iter().zip(&held))
                .filter(|(_, &h)| h > 48.0)
                .map(|(b, h)| (b / h).powi(2))
                .collect();
            println!(
                "{name},{},{:.2},{:.3},{:+.4},{:.3},{:+.3},{:.3},{:.3}",
                shot.name(),
                shot.pixel_m(),
                sum(&|i| cover(a, i)),
                sum(&|i| cover(&b, i) - cover(a, i)),
                sum(&|i| (cover(&b, i) - cover(a, i)).powi(2)).sqrt(),
                sum(&|i| luma(&b, i)) / light - 1.0,
                sum(&|i| (luma(&b, i) - luma(a, i)).powi(2)).sqrt() / light,
                (full.iter().sum::<f64>() / full.len().max(1) as f64).sqrt() / light,
            );
        }
    }
    Ok(())
}
