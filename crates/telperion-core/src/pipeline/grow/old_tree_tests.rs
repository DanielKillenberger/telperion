//! Longitudinal checks on the same annual session, in grower metres (+Z up).
use super::super::{GrowthSession, ModelConstants};
use crate::presets::Preset;

fn session(p: Preset, seed: u64) -> GrowthSession {
    GrowthSession::begin(
        p.parameters().traits.to_traits(),
        ModelConstants::default(),
        seed,
    )
}

fn measure(g: &GrowthSession) -> (f64, f64, f64, usize, usize, usize, f64) {
    let a = g.arena();
    let pose = g.try_sag().unwrap();
    let n = a.segs.len();
    let mut leafy = vec![false; n];
    let mut length = vec![0.; n];
    let mut end: Vec<_> = (0..n).collect();
    let mut h = 0f64;
    let mut low = f64::INFINITY;
    let mut crown = 0f64;
    let mut pitches = Vec::new();
    let mut pooled = 0;
    for (i, s) in a.segs.iter().enumerate().rev() {
        if !s.alive() {
            continue;
        }
        h = h.max(pose.tips[i][2]);
        low = low.min(pose.tips[i][2]);
        leafy[i] |= a.seg_leaf_area(i) > 0.;
        if i == 0 {
            continue;
        }
        let p = s.parent as usize;
        leafy[p] |= leafy[i];
        length[i] += s.length;
        if a.segs[p].order == s.order {
            end[p] = end[i];
            length[p] = length[i];
        } else if s.order == 1 && leafy[i] && length[i] >= 1. {
            let [x, y, z] = pose.bases[i];
            let [u, v, w] = pose.tips[end[i]];
            crown = crown.max(z);
            pitches.push((w - z).atan2((u - x).hypot(v - y)).to_degrees());
            pooled += usize::from(w <= 0.251);
        }
    }
    assert!(
        leafy[0] && low > 0.,
        "age {}: live foliage {}, minimum tip {low}",
        g.committed(),
        leafy[0]
    );
    pitches.sort_by(f64::total_cmp);
    let steep = pitches.iter().filter(|&&a| a < -60.).count();
    let median = pitches.get(pitches.len() / 2).copied().unwrap_or_default();
    (h, crown, median, steep, pitches.len(), pooled, low)
}

fn spruce(seed: u64) {
    let mut g = session(Preset::NorwaySpruce, seed);
    for y in [80, 250] {
        g.grow_to(y);
        let (h, crown, pitch, steep, count, pooled, low) = measure(&g);
        eprintln!("spruce {seed}@{y} H {h:.3} crown {crown:.3} pitch {pitch:.2} steep {steep}/{count} pooled {pooled} min {low:.4}");
        assert!(crown >= 0.85 * h && pitch > -45. && steep * 2 < count && pooled == 0);
    }
}
#[test]
fn spruce_studio() {
    spruce(1)
}
#[test]
fn spruce_default() {
    spruce(42)
}

#[test]
fn palm_stands() {
    let mut g = session(Preset::DatePalm, 42);
    for y in [80, 160, 200, 250] {
        g.grow_to(y);
        let (h, ..) = measure(&g);
        let p = g.try_sag().unwrap();
        let top = p.tips.last().unwrap();
        eprintln!("palm {y}: H {h:.3} tip {top:?}");
        assert!(top[2] > top[0].hypot(top[1]) && h > 25.);
    }
}

#[test]
fn broadleaf_crowns() {
    for (preset, base) in [
        (Preset::SilverBirch, 22.87),
        (Preset::OregonWhiteOak, 15.75),
        (Preset::EuropeanBeech, 16.80),
    ] {
        let mut g = session(preset, 42);
        g.grow_to(80);
        let metrics = measure(&g);
        eprintln!("{preset:?} 80: {metrics:.3?}");
        assert!((metrics.0 / base - 1.).abs() < 0.2 && metrics.4 > 0);
        if matches!(preset, Preset::EuropeanBeech) {
            g.grow_to(250);
            let metrics = measure(&g);
            eprintln!("{preset:?} 250: {metrics:.3?}");
            assert!(metrics.0 > base && metrics.4 > 0);
        }
    }
}
