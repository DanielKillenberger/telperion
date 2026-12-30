//! Joined leaflets whose margins are cut or run out into a drip tip.
use super::fan::Finger;
use super::*;
use crate::pipeline::foliage::compound;
use crate::pipeline::foliage::margin::{cuts, margin, outline, ray_frame};

/// A leaflet 0.1 m long with `set`'s margin.
fn blade(set: impl Fn(&mut ElementParams)) -> ElementParams {
    let mut leaf = ElementParams {
        length: 0.1,
        width: 0.07,
        widest_at: 0.35,
        axial_segments: 40,
        cross_segments: 16,
        ..ElementParams::default()
    };
    set(&mut leaf);
    leaf
}

/// Up to a tenth joined, leaflets keep teeth, lobes, rays and tips by degree.
/// None of these cuts anything of the closed part away between two ribs, at
/// any level and however few sections the blade has.
#[test]
fn a_cut_margin_leaves_the_joined_part_whole() {
    let kinds = [
        ("tip", blade(|l| l.acumination = 0.2)),
        (
            "pointed base",
            blade(|l| (l.acumination, l.base_fullness) = (0.2, 2.)),
        ),
        (
            "teeth",
            blade(|l| (l.serration_depth, l.serration_count) = (0.6, 14.)),
        ),
        (
            "rays",
            blade(|l| (l.palmate, l.main_veins, l.lobe_depth) = (1., 5., 0.5)),
        ),
        ("lobes", blade(|l| (l.lobe_depth, l.lobe_count) = (0.6, 4))),
        (
            "deep lobes",
            blade(|l| {
                (l.widest_at, l.base_fullness) = (0.05, 0.2);
                (l.lobe_depth, l.lobe_count, l.lobe_bluntness) = (1., 25, 0.);
            }),
        ),
        (
            "most lobes",
            blade(|l| {
                (l.widest_at, l.base_fullness) = (0.08, 0.25);
                (l.lobe_depth, l.lobe_count, l.lobe_bluntness) = (1., 64, 0.);
            }),
        ),
        (
            "most round lobes and teeth",
            blade(|l| {
                (l.widest_at, l.base_fullness) = (0.08, 0.25);
                (l.lobe_depth, l.lobe_count, l.lobe_bluntness) = (1., 64, 1.);
                (l.serration_depth, l.serration_count) = (1., 96.);
            }),
        ),
    ];
    for ((name, leaf), sections) in kinds.into_iter().flat_map(|k| [(k, 5), (k, 40)]) {
        let leaf = ElementParams {
            axial_segments: sections,
            ..leaf
        };
        for join in [0.01, 0.02, 0.03, 0.05, 0.07, 0.09] {
            let p = CanopyParams {
                leaflet_count: 5.,
                leaflet_fan_arc: 200.,
                leaflet_fan_spread: 1.,
                rachis_length: 0.001,
                leaflet_join: join,
                ..CanopyParams::default()
            };
            let e = compound(build_element(leaf).unwrap(), &leaf, &p, 5).unwrap();
            for (k, level) in e.levels.iter().enumerate() {
                let drawn =
                    &e.level_indices[level.indices.start as usize..level.indices.end as usize];
                let hole = cut_away(&e, drawn, join);
                assert!(
                    hole < 1e-3,
                    "{name}, {sections} sections, joined {join}, level {k}: {hole:.4} cut away"
                );
            }
        }
    }
}

/// The share of what `drawn` shows of `e` up to the `join` that its margin
/// cuts away, asked all over each triangle and along its edges.
fn cut_away(e: &Element, drawn: &[u32], join: f64) -> f64 {
    const PLACES: u32 = 16;
    let anatomy = e.anatomy.as_ref().unwrap();
    let leaf = outline(e.section_roundness, anatomy.outline);
    assert!(cuts(&leaf)[3] > 0., "the margin is not cut");
    let places = (0..=PLACES).flat_map(|i| (0..=PLACES - i).map(move |j| (i, j)));
    let (mut all, mut hole) = (0., 0.);
    for t in drawn.as_chunks::<3>().0 {
        let on = t.map(|i| [0, 1].map(|k| e.coords[2 * i as usize + k]));
        let closed = |i: usize| f64::from(on[i][0]) < join + 1e-6;
        // The stalk is no part of the sheet.
        if t.iter().any(|&i| i as usize >= anatomy.vertices.end) || !(0..3).all(closed) {
            continue;
        }
        let area = e.surface_of(t);
        for (i, j) in places.clone() {
            let near = [i, j, PLACES - i - j].map(|n| n as f32 / PLACES as f32);
            let [s, side] = [0, 1].map(|k| (0..3).map(|i| near[i] * on[i][k]).sum::<f32>());
            all += area;
            if margin(s, side, &ray_frame(s, side, &leaf), &leaf)[1] < -1e-5 {
                hole += area;
            }
        }
    }
    assert!(all > 0.);
    hole / all
}

/// Past the fork a leaflet comes free of the seam. However narrow it runs out,
/// both its margins stay on their own sides of its rib.
#[test]
fn a_narrow_tip_is_never_drawn_past_its_rib() {
    let segment = |turn: f64| {
        let (sin, cos) = turn.to_radians().sin_cos();
        Segment {
            at: Vec3::ZERO,
            axis: Vec3::new(sin, cos, 0.),
            side: Vec3::new(cos, -sin, 0.),
            face: Vec3::Z,
            share: 1.,
            spine: false,
        }
    };
    for (tip, cup) in [0., 0.1, 0.3]
        .map(|tip| [0., 0.5, 1.].map(|cup| (tip, cup)))
        .concat()
    {
        let base = build_element(blade(|l| (l.acumination, l.cup) = (tip, cup))).unwrap();
        for apart in [5., 15., 50.] {
            // The basal leaflets stand outermost, the end one in the middle.
            let segments = [-2., 2., -1., 1., 0.].map(|k| segment(k * apart));
            for join in [0.1, 0.3, 0.4, 0.5, 0.7] {
                let p = CanopyParams {
                    leaflet_join: join,
                    ..CanopyParams::default()
                };
                let fan = Fan::new(&base, &p, &segments);
                keeps_its_side(
                    &fan,
                    fan.fork,
                    &format!("tip {tip}, cup {cup}, {apart} degrees apart, joined {join}"),
                );
            }
        }
    }
}

/// The same of a leaf whose seam at the fork lies past a leaflet's rib: the
/// margin comes back from there at once.
#[test]
fn a_seam_past_the_rib_takes_no_margin_with_it() {
    let leaf = ElementParams {
        width: 0.0895,
        widest_at: 0.352,
        cup: 0.377,
        curl: 0.0647,
        connector_length: 0.01,
        axial_segments: 11,
        cross_segments: 4,
        ..blade(|_| {})
    };
    let p = CanopyParams {
        size: 1.,
        leaflet_count: 6.,
        leaflet_fan_arc: 356.1,
        leaflet_fan_spread: 0.1163,
        leaflet_pitch: 76.7,
        leaflet_taper: 0.284,
        leaflet_join: 0.1722,
        rachis_length: 0.1447,
        ..CanopyParams::default()
    };
    let fan = Fan::new(&build_element(leaf).unwrap(), &p, &segments(&p));
    keeps_its_side(&fan, fan.fork + 1, "a costa's leaflets");
}

/// From row `from` on both margins of every leaflet of `fan` stay on their own
/// sides of its rib.
fn keeps_its_side(fan: &Fan, from: usize, name: &str) {
    let still = Finger {
        from: Vec3::ZERO,
        about: Vec3::X,
        angle: 0.,
        grown: 0.,
        join: 0.,
    };
    for (i, r) in (0..fan.joined).flat_map(|i| (from..fan.rows.len()).map(move |r| (i, r))) {
        let last = fan.rows[r].across.len() - 1;
        let [left, right] = [0, last].map(|c| {
            let off = fan.vertex(i, r, c, &still).0 - fan.rib(i, r);
            off.dot(fan.segments[i].side)
        });
        assert!(
            left < 1e-9 && right > -1e-9,
            "{name}: leaflet {i} from {left} to {right} at {}",
            fan.rows[r].t
        );
    }
}
