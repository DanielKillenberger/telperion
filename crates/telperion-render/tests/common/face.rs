//! A synthetic face as a trunk carving map (`TrunkCarving`): R relief, G
//! burn, B the oval. Drawn from a handful of analytic strokes so a test needs
//! no photograph and the proof shows an unmistakable face.
use telperion_render::CARVING_SIDE;

fn smooth(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn blob(u: f64, v: f64, cu: f64, cv: f64, r: f64) -> f64 {
    (-((u - cu).powi(2) + (v - cv).powi(2)) / (r * r)).exp()
}

/// Distance from `(u, v)` to the segment `a`–`b`.
fn segment(u: f64, v: f64, a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((u - a.0) * dx + (v - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (u - a.0 - t * dx).hypot(v - a.1 - t * dy)
}

fn stroke(d: f64, width: f64) -> f64 {
    1.0 - smooth(0.4 * width, width, d)
}

/// One texel's relief, burn and mask at `(u, v)`, `u` rightward, `v` down.
fn texel(u: f64, v: f64) -> [f64; 3] {
    let (x, y) = (u - 0.5, v - 0.5);
    let oval = ((x / 0.42).powi(2) + (y / 0.48).powi(2)).sqrt();
    let mask = 1.0 - smooth(0.92, 1.0, oval);
    let head = ((x / 0.30).powi(2) + ((y + 0.02) / 0.40).powi(2)).sqrt();
    let dome = (1.0 - head * head).max(0.0).sqrt();
    let mut relief = 0.15 + 0.55 * dome * (1.0 - smooth(0.96, 1.0, head));
    let mut burn = 0.0f64;
    for side in [-1.0, 1.0] {
        let eye = (0.5 + side * 0.115, 0.44);
        relief -= 0.32 * blob(u, v, eye.0, eye.1, 0.06);
        relief += 0.18 * blob(u, v, eye.0, eye.1, 0.028);
        burn = burn.max(blob(u, v, eye.0, eye.1, 0.02));
        let eyelid = ((u - eye.0) / 0.055).powi(2) + ((v - eye.1 + 0.005) / 0.028).powi(2);
        burn = burn.max(0.8 * stroke((eyelid.sqrt() - 1.0).abs() * 0.04, 0.006));
        let brow = segment(u, v, (0.5 + side * 0.06, 0.37), (0.5 + side * 0.18, 0.355));
        relief += 0.12 * stroke(brow, 0.03);
        burn = burn.max(0.9 * stroke(brow, 0.012));
        burn = burn.max(0.55 * blob(u, v, 0.5 + side * 0.03, 0.605, 0.013));
        burn = burn.max(0.35 * blob(u, v, 0.5 + side * 0.17, 0.62, 0.05));
    }
    let bridge = segment(u, v, (0.5, 0.43), (0.5, 0.58));
    relief += 0.28 * stroke(bridge, 0.045) + 0.22 * blob(u, v, 0.5, 0.585, 0.045);
    burn = burn.max(0.45 * stroke(segment(u, v, (0.52, 0.45), (0.535, 0.59)), 0.008));
    let smile = (v - (0.705 - 2.4 * (u - 0.5).powi(2))).abs();
    let mouth = if (u - 0.5).abs() < 0.11 { smile } else { 1.0 };
    relief -= 0.3 * stroke(mouth, 0.02);
    burn = burn.max(stroke(mouth, 0.009));
    burn = burn.max(0.85 * stroke((head - 1.0).abs() * 0.3, 0.008));
    if head < 1.0 && y < -0.2 {
        let strand = ((u * 70.0 + 6.0 * v).sin() * 0.5 + 0.5).powi(6);
        burn = burn.max(0.75 * strand * smooth(-0.2, -0.28, y));
        relief += 0.08 * strand;
    }
    [relief.clamp(0.0, 1.0), burn.clamp(0.0, 1.0), mask]
}

/// The whole map, `CARVING_SIDE`² RGBA8.
pub fn face_map() -> Vec<u8> {
    let side = CARVING_SIDE as usize;
    let mut rgba = Vec::with_capacity(side * side * 4);
    for row in 0..side {
        for col in 0..side {
            let t = texel(
                (col as f64 + 0.5) / side as f64,
                (row as f64 + 0.5) / side as f64,
            );
            rgba.extend(t.map(|c| (c * 255.0).round() as u8));
            rgba.push(255);
        }
    }
    rgba
}
