use super::*;

#[test]
fn dormant_petals_match_original_mesh_and_levels() {
    // FNV-1a over the complete organ buffers for the shipped flowers, including signed zero.
    for &(_, id, _, _) in crate::presets::CATALOGUE {
        let f = crate::presets::by_identity(id).unwrap();
        let p = f.applied().bloom;
        // The one shipped table that states a notch (species-yoshino-cherry)
        // has no dormant petal to hold to the original mesh.
        if id == "yoshino-cherry" {
            assert!(p.petal_notch > 0.0);
            continue;
        }
        let e = element(&p).unwrap();
        let mut hash = 0xcbf29ce484222325_u64;
        let mut add = |word: u64| {
            for byte in word.to_le_bytes() {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
        };
        for v in e.positions {
            for x in [v.x, v.y, v.z] {
                add(x.to_bits());
            }
        }
        for x in e.coords {
            add(u64::from(x.to_bits()));
        }
        for i in e.indices.iter().chain(&e.level_indices) {
            add(u64::from(*i));
        }
        for level in e.levels {
            add(u64::from(level.indices.start));
            add(u64::from(level.indices.end));
            add(level.deviation.to_bits());
        }
        assert_eq!(p.petal_notch, 0.0);
        let expected = match id {
            "telperion" => 0xf08d05e18d35c350,
            "laurelin" => 0x4e4e25012fd56cfc,
            _ => 0x11b1ed218b01c6a7,
        };
        assert_eq!(hash, expected, "{id}");
    }
}

fn yoshino(petal_notch: f64) -> BloomParams {
    BloomParams {
        petal_notch,
        petal_widest: 0.95,
        petal_width: 0.015,
        open: 65.,
        petal_cup: 0.49,
        petal_curl: 0.2,
        droop: 0.72,
        spread: 48.,
        ..BloomParams::default()
    }
}

#[test]
fn shoulders_recede_to_a_central_cleft_by_the_requested_depth() {
    let mut last = -1.;
    for depth in [0., 0.05, 0.15, 0.30, 0.5] {
        let p = yoshino(depth);
        let e = element(&p).unwrap();
        e.validate().unwrap();
        // First petal opens towards +X. Project out the cup and curl.
        let (s, c) = p.open.to_radians().sin_cos_fixed();
        let axis = Vec3::new(s, c, 0.);
        let face = Vec3::new(-c, s, 0.);
        let blade = if depth == 0. { 12 } else { 26 };
        let mut peaks = [0.0_f64; 3];
        let mut previous = None;
        for tri in &e.indices.as_chunks::<3>().0[..blade] {
            let [a, b, c] = tri.map(|i| e.positions[i as usize]);
            let n = (b - a).cross(c - a).normalized();
            assert!(n.is_finite() && n.dot(face) > 0.);
            if tri[0] == 8 {
                if let Some(before) = previous {
                    assert!(n.dot(before) > 0.);
                }
                previous = Some(n);
            }
            for v in [a, b, c] {
                let side = if v.z < 0. {
                    0
                } else if v.z > 0. {
                    2
                } else {
                    1
                };
                peaks[side] = peaks[side].max(v.dot(axis));
            }
        }
        let measured = if depth == 0. {
            0.
        } else {
            (peaks[0] - peaks[1]) / p.petal_length
        };
        assert!(measured > last);
        assert!((measured - depth).abs() < 1e-6);
        assert_eq!(peaks[0], peaks[2]);
        last = measured;
    }
}

#[test]
fn the_distant_floret_pays_no_extra_triangles() {
    let counts = |d| {
        let e = element(&yoshino(d)).unwrap();
        e.levels[RACHIS_LEVELS..]
            .iter()
            .map(|l| l.indices.len() / 3)
            .collect::<Vec<_>>()
    };
    let plain = counts(0.);
    for depth in [0.05, 0.15, 0.30, 0.5] {
        let levels = counts(depth);

        assert_eq!(&levels[..levels.len() - 1], plain);
        assert_eq!(*levels.last().unwrap(), plain.last().unwrap() + 14 * 5);
        assert!(levels.windows(2).all(|w| w[0] < w[1]));
    }
}

#[test]
fn tiny_cleft_keeps_valid_faces() {
    for depth in [f64::EPSILON, 1e-8, 3e-8, 1e-7, 2e-7, 1e-6, 1e-4] {
        for width in [0.015, 0.002, 0.001, 0.0001] {
            let p = BloomParams {
                petal_width: width,
                petal_notch: depth,
                ..BloomParams::default()
            };
            element(&p)
                .unwrap_or_else(|e| panic!("{width} {depth}: {e:?}"))
                .validate()
                .unwrap();
        }
        element(&yoshino(depth)).unwrap().validate().unwrap();
    }
}

#[test]
fn the_shallow_notch_switches_below_half_a_pixel() {
    // select.wgsl picks the first deviation projecting below half a pixel.
    // Issue 214's six metre tree fills 900 px at 150 px/m.
    let e = element(&yoshino(0.05)).unwrap();
    let selected = |pixels: f64| {
        let level = e.levels[RACHIS_LEVELS..]
            .iter()
            .find(|l| l.deviation * pixels < 0.5)
            .unwrap();
        level.indices.len() / 3
    };
    assert_eq!(selected(150.), 26);
    assert_eq!(selected(10_000.), 216);
}
