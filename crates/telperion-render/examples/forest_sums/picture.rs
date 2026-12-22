//! Pictures side by side on one neutral background, truth on the left.
use super::truth::Picture;
use std::path::Path;
use telperion_render::{write_png, FrameStats, Still};

const GAP: u32 = 8;
const BEHIND: f32 = 0.35;
/// The smallest a window is shown: small ones are enlarged by whole pixels.
const LEAST: u32 = 360;

fn encode(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let s = if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0 + 0.5) as u8
}

/// Light over a grey background, lifted so that foliage reads at mid grey.
pub fn pair(path: &Path, pictures: &[Picture]) -> Result<(), String> {
    const LIFT: f32 = 1.6;
    let (w, h) = pictures[0].size;
    let zoom = LEAST.div_ceil(w).max(1);
    let n = pictures.len() as u32;
    let (width, height) = (n * w * zoom + (n - 1) * GAP, h * zoom);
    let mut rgba = vec![255u8; (width * height * 4) as usize];
    for (i, p) in pictures.iter().enumerate() {
        let left = i as u32 * (w * zoom + GAP);
        for y in 0..height {
            for x in 0..w * zoom {
                let from = (x / zoom + y / zoom * w) as usize;
                let to = ((left + x + y * width) * 4) as usize;
                for c in 0..3 {
                    let v = p.light[from][c] * LIFT + (1.0 - p.cover[from]) * BEHIND;
                    rgba[to + c] = encode(v);
                }
            }
        }
    }
    let still = Still {
        width,
        height,
        rgba,
        stats: FrameStats::default(),
    };
    write_png(path, &still).map_err(|e| e.to_string())
}
