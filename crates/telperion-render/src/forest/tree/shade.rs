//! The gathered twigs in a tree's coarse wood, which its shadow and the
//! water's reflection of it are drawn from: no leaf stands for them there.
use std::f64::consts::TAU;

use telperion_core::{math::Vec3, steps::TwigStick, surface::Curve, tree::SawPlane};

use crate::forest::arena::{bark_radius, pack_low, WoodVertex};

/// `FELL_HINGED` in `forest_fell.wgsl`: a felled tree's gathered twigs all
/// turn with its crown, those below the cut too.
const HINGED: u32 = 0x8000_0000;

/// Appends `twigs` to the coarse wood of a tree. `run_to_limb` holds the limb
/// of each run of `curve`. A gathered twig is wider than its own: where a blade
/// cut that, none of it stands past the face.
pub(super) fn shade(
    twigs: &[TwigStick],
    curve: &Curve,
    run_to_limb: &[u32],
    vertices: &mut Vec<WoodVertex>,
    indices: &mut Vec<u32>,
) {
    for twig in twigs {
        let limb = run_to_limb.get(twig.run as usize).copied().unwrap_or(0);
        let first = vertices.len() as u32;
        let face = curve.faces.binary_search_by_key(&twig.run, |f| f.at);
        let face = face.ok().map(|k| &curve.faces[k]).filter(|f| f.is_flat());
        let saw = face.map(|f| f.plane);
        vertices.extend(corners(twig, limb, saw));
        for [a, b] in [[0, 1], [1, 2], [2, 0]] {
            indices.extend([a, b, a + 3, b, b + 3, a + 3].map(|i| first + i));
        }
    }
}

/// Three flat sides, as wide on average over a turn as the twig is drawn.
fn corners(twig: &TwigStick, limb: u32, saw: Option<SawPlane>) -> impl Iterator<Item = WoodVertex> {
    let [foot, tip] = twig.ends;
    let along = (tip - foot).normalized();
    let up = match along.y.abs() > 0.9 {
        true => Vec3::new(1.0, 0.0, 0.0),
        false => Vec3::new(0.0, 1.0, 0.0),
    };
    let across = up.cross(along).normalized();
    let beside = along.cross(across);
    let out = twig.half * TAU / 27.0_f64.sqrt();
    let sky = (twig.sky * 255.0).round() as u32;
    let word = HINGED | sky << 16 | limb & 0xFFFF;
    let radius = bark_radius(twig.radius as f32, twig.dead);
    let ends = [(foot, 0.0), (tip, foot.distance(tip))];
    ends.into_iter().flat_map(move |(end, run)| {
        (0..3).map(move |side| {
            let angle = TAU * f64::from(side) / 3.0;
            let n = across * angle.cos() + beside * angle.sin();
            let p = end + n * out;
            let p = saw.map_or(p, |s| p - s.normal * (p.dot(s.normal) - s.offset).max(0.0));
            let bits = |v: f64| (v as f32).to_bits();
            let [ny, nz] = [pack_low(n.y as f32, 127), pack_low(n.z as f32, 0)];
            let [x, y, z] = [p.x, p.y, p.z].map(bits);
            let chart = [run, angle].map(bits);
            [
                x,
                y,
                z,
                bits(n.x),
                ny,
                nz,
                chart[0],
                chart[1],
                radius,
                0,
                word,
            ]
        })
    })
}

#[cfg(test)]
mod tests {
    use telperion_core::{
        math::Vec3,
        mesh::{self, GrowthSession},
        presets::Preset,
        steps::TwigStick,
        tree::CutTool,
        Solid,
    };

    use super::{shade, HINGED};
    use crate::{forest::tree::packed::PackedTree, material_atlas::anatomy};

    /// The corners of the coarse wood of a birch, and those of its twigs.
    fn corners(age: f64, full_wood: bool) -> [usize; 2] {
        let mut family = Preset::SilverBirch.parameters();
        family.age = age;
        let mesh = mesh::drawn(&family).unwrap();
        let blade = anatomy(&mesh.foliage.element).unwrap();
        let wood = PackedTree::of(&mesh, blade, full_wood)
            .unwrap()
            .wood_vertices;
        let twigs = wood.iter().filter(|v| v[10] & HINGED != 0).count();
        // 126 would say that it lies flush with a sawn end (`chart.wgsl`), and a
        // carving would leave it where it is.
        assert!(wood.iter().all(|v| v[4] & 127 == 127));
        [wood.len(), twigs]
    }

    #[test]
    fn gathered_twigs_turn_with_a_felled_crown_and_shade_no_sapling_twice() {
        let [wood, twigs] = corners(15.0, false);
        assert!(twigs > 0 && twigs < wood);
        // No run of it is stout enough for the coarse wood, which holds all.
        assert_eq!(corners(5.0, true)[1], 0);
        assert!(corners(5.0, false)[1] > 0);
    }

    #[test]
    fn a_gathered_twig_shades_nothing_past_the_saw_that_cut_its_own() {
        const HIGH: f64 = 2.2;
        let above = Solid::from_world([0.0; 3], 0.0, &[([0.0, HIGH, 0.0], [0.0, -1.0, 0.0])]);
        let mut tree = GrowthSession::begin(Preset::OregonWhiteOak.parameters()).unwrap();
        tree.grow_to(25.0).unwrap();
        tree.cut_with(&above, &CutTool::CHAINSAW).unwrap();
        let curve = tree.drawn(25.0).unwrap().curve;
        let top = |run: u32| {
            let twig = TwigStick {
                ends: [2.1, HIGH].map(|y| Vec3::new(0.0, y, y)),
                half: 0.02,
                radius: 0.01,
                sky: 1.0,
                run,
                dead: false,
            };
            let mut vertices = Vec::new();
            shade(&[twig], &curve, &[], &mut vertices, &mut Vec::new());
            let heights = vertices.iter().map(|v| f64::from(f32::from_bits(v[1])));
            heights.fold(0.0, f64::max)
        };
        let whole = curve.runs.iter().position(|r| !r.cut).unwrap();
        assert!(top(whole as u32) > HIGH + 0.01, "wider than its own");
        assert!((top(curve.faces[0].at) - HIGH).abs() < 1e-5);
    }
}
