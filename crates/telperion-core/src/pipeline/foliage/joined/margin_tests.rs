//! Joined leaflets whose margins are cut or run out into a drip tip.
use super::*;
use crate::pipeline::foliage::compound;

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

/// Up to a tenth joined, leaflets keep teeth, lobes and tips by degree. None
/// of these cuts the closed part away between two ribs.
#[test]
fn a_cut_margin_leaves_the_joined_part_whole() {
    let kinds = [
        ("tip", blade(|l| l.acumination = 0.2)),
        (
            "teeth",
            blade(|l| (l.serration_depth, l.serration_count) = (0.6, 14.)),
        ),
        (
            "rays",
            blade(|l| (l.palmate, l.main_veins, l.lobe_depth) = (1., 5., 0.5)),
        ),
        ("lobes", blade(|l| (l.lobe_depth, l.lobe_count) = (0.6, 4))),
    ];
    for (name, leaf) in kinds {
        for join in [0.01, 0.03, 0.05, 0.07, 0.09] {
            let p = CanopyParams {
                leaflet_count: 5.,
                leaflet_fan_arc: 200.,
                leaflet_fan_spread: 1.,
                rachis_length: 0.001,
                leaflet_join: join,
                ..CanopyParams::default()
            };
            let e = compound(build_element(leaf).unwrap(), &leaf, &p, 5).unwrap();
            let leaf = outline(e.section_roundness, e.anatomy.as_ref().unwrap().outline);
            let holds = |[t, across]: [f64; 2]| {
                let (s, side) = (t as f32, across as f32);
                margin(s, side, &ray_frame(s, side, &leaf), &leaf)[1] >= 0.
            };
            assert!(cuts(&leaf)[3] > 0., "{name}: the margin is not cut");
            let sheet = e.anatomy.as_ref().unwrap().vertices.end as u32;
            let (mut all, mut hole) = (0., 0.);
            for t in e.indices.as_chunks::<3>().0 {
                if t.iter().any(|&i| i >= sheet) {
                    continue;
                }
                let on = |k: usize| {
                    t.map(|i| f64::from(e.coords[2 * i as usize + k]))
                        .iter()
                        .sum::<f64>()
                        / 3.
                };
                let area = e.surface_of(t);
                if on(0) < join {
                    all += area;
                    hole += if holds([on(0), on(1)]) { 0. } else { area };
                }
            }
            assert!(
                all > 0. && hole < 0.01 * all,
                "{name}, joined {join}: {:.3} cut away",
                hole / all
            );
        }
    }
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
    let still = Finger {
        from: Vec3::ZERO,
        about: Vec3::X,
        angle: 0.,
        grown: 0.,
        join: 0.,
    };
    for tip in [0., 0.1, 0.3] {
        let base = build_element(blade(|l| l.acumination = tip)).unwrap();
        for apart in [5., 15., 50.] {
            // The basal leaflets stand outermost, the end one in the middle.
            let segments = [-2., 2., -1., 1., 0.].map(|k| segment(k * apart));
            for join in [0.1, 0.3, 0.4, 0.5, 0.7] {
                let p = CanopyParams {
                    leaflet_join: join,
                    ..CanopyParams::default()
                };
                let fan = Fan::new(&base, &p, &segments);
                for (i, r) in (0..5).flat_map(|i| (fan.fork..fan.rows.len()).map(move |r| (i, r))) {
                    let last = fan.rows[r].across.len() - 1;
                    let [left, right] = [0, last].map(|c| {
                        let off = fan.vertex(i, r, c, &still).0 - fan.rib(i, r);
                        off.dot(fan.segments[i].side)
                    });
                    assert!(
                        left < 1e-9 && right > -1e-9,
                        "tip {tip}, {apart} degrees apart, joined {join}: {left} to {right} at {}",
                        fan.rows[r].t
                    );
                }
            }
        }
    }
}
