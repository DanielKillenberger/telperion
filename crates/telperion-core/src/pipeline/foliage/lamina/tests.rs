//! A leaf is as much leaf whatever mesh draws it, and so is its tree.
use super::*;
use crate::{
    pipeline::{
        self,
        foliage::{build_element, Element},
        Request,
    },
    presets::{Preset, CATALOGUE},
    Family,
};

fn meshed(p: ElementParams, axial_segments: u32, cross_segments: u32) -> ElementParams {
    ElementParams {
        axial_segments,
        cross_segments,
        ..p
    }
}

/// What the mesh of a blade draws inside its cut margin, and its stalk's
/// outline: taken triangle by triangle, apart from `Lamina::area`.
fn drawn(e: &Element) -> (f64, f64) {
    const PLACES: u32 = 24;
    let a = e.anatomy.as_ref().unwrap();
    let leaf = margin::outline(e.section_roundness, a.outline);
    let whole = margin::cuts(&leaf)[3] == 0.;
    let on = e.coords.as_chunks::<2>().0;
    let at = |i: u32| (f64::from(i) + 1. / 3.) / f64::from(PLACES);
    let mut blade = 0.;
    for t in e.indices[a.indices.clone()].as_chunks::<3>().0 {
        let [p, q, r] = t.map(|i| e.positions[i as usize]);
        let on = t.map(|i| on[i as usize]);
        let places = (0..PLACES).flat_map(|i| (0..PLACES - i).map(move |j| (at(i), at(j))));
        let inside = places.clone().filter(|(u, v)| {
            let [s, side] = margin::between(&on, [1. - u - v, *u, *v]).map(|v| v as f32);
            whole || margin::margin(s, side, margin::ray_frame(s, side), &leaf)[1] >= 0.
        });
        let share = inside.count() as f64 / places.count() as f64;
        blade += 0.5 * (q - p).cross(r - p).length() * share;
    }
    let peg = &e.positions[a.vertices.end..];
    (blade, 2. * peg[0].x * peg[4].y)
}

/// Every flat leaf the presets have covers the area it is counted for, on
/// their own few sections as on many.
#[test]
fn a_leaf_covers_the_area_it_is_counted_for() {
    for &(_, name, _, _) in CATALOGUE {
        let p = Preset::from_id(name).unwrap().parameters().element;
        if p.section_roundness > 0. {
            continue;
        }
        for p in [p, meshed(p, p.axial_segments, 16), meshed(p, 40, 16)] {
            let e = build_element(p).unwrap();
            let (blade, stalk) = drawn(&e);
            let off = (blade + stalk) / e.leaf_area() - 1.;
            // Two columns cut a cupped blade short, the cherry's by 2.05 %.
            let most = if p.cross_segments == 2 { 0.022 } else { 0.012 };
            assert!(off.abs() < most, "{name}: {off:+.4} off");
        }
    }
}

/// A needle counts as the outline it shows on a scanner: its width at every
/// station, taken here from the outline alone.
#[test]
fn a_needle_counts_as_its_outline() {
    for preset in [Preset::NorwaySpruce, Preset::ScotsPine] {
        let p = preset.parameters().element;
        let e = build_element(p).unwrap();
        const STATIONS: u32 = 100_000;
        let at = |i: u32| (f64::from(i) + 0.5) / f64::from(STATIONS);
        let width = |i| 2. * outline::half_width(&p, at(i), 0.);
        let blade = (0..STATIONS).map(width).sum::<f64>() / f64::from(STATIONS) * p.length;
        let off = (blade + drawn(&e).1) / e.leaf_area() - 1.;
        assert!(off.abs() < 0.003, "{preset:?}: {off:+.4} off");
    }
}

fn leaves(f: &Family) -> usize {
    let request = Request {
        leaves: true,
        ..Request::default()
    };
    let built = pipeline::build(f, request).unwrap();
    built.outputs.leaves.map_or(0, |l| l.retained)
}

/// How finely a leaf is drawn does not change how many a tree carries: over
/// the range of both mesh rows a tree of each kind of leaf keeps its count.
#[test]
fn a_tree_carries_as_many_leaves_whatever_their_mesh() {
    for (preset, most) in [
        (Preset::NorwaySpruce, 0.),
        // Two needles of a pine's bundle stand on stalks that count with them.
        (Preset::ScotsPine, 0.01),
        (Preset::JapaneseMaple, 0.),
        (Preset::YoshinoCherry, 0.),
        (Preset::EuropeanBeech, 0.),
        (Preset::DatePalm, 0.),
    ] {
        let mut f = preset.parameters();
        f.age = f.age.min(15.);
        let own = f.element;
        let few = if own.lobe_count > 0 {
            2 * own.lobe_count + 1
        } else {
            2
        };
        let count = leaves(&f) as f64;
        assert!(count > 0., "{preset:?}");
        for (axial, cross) in [(few, 2), (few + 1, 4), (9, 6), (20, 2), (20, 16), (64, 2)] {
            f.element = meshed(own, axial.max(few), cross);
            let off = leaves(&f) as f64 / count - 1.;
            assert!(
                off.abs() <= most,
                "{preset:?} at {axial} by {cross}: {off:+.4}"
            );
        }
    }
}
