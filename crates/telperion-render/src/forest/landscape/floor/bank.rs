//! Extra plants on a stretch of woodland floor. Scatter whole colonies so
//! the lighter setting keeps the same individual plants and bare patches.
use super::{
    creek_x, fbm, instance, mesh_height, r2, smoothstep, trail_distance, unit, water, Floor,
    LandscapeTree, Shade, UndergrowthData, SHORE_M, TAU,
};

fn break_reeds(data: &mut UndergrowthData, [cx, cz]: [f64; 2]) {
    data.reeds.retain_mut(|reed| {
        let [x, _, z, _] = reed.pos_scale.map(f64::from);
        let near = 1. - smoothstep(23., 38., (x - cx).hypot(z - cz));
        if near == 0. {
            return true;
        }
        // Cut through the entire bed in places, with shallower notches
        // across its width. Short, leaning stems fringe the remaining islands.
        let across = x - creek_x(z);
        let run = fbm(z / 3.7, across.signum() * 19., 2, 1551);
        let edge = fbm(x / 1.2, z / 0.85, 2, 1555);
        let heart = smoothstep(0.34, 0.62, 0.65 * run + 0.35 * edge);
        let fringe = (near * (1. - heart)) as f32;
        reed.pos_scale[3] *= 1. - 0.76 * fringe;
        reed.rot_tint[1] += fringe * (edge as f32 - 0.5);
        reed.rot_tint[3] >= 0.82 * fringe * fringe && fringe < 0.98
    });
}

pub(in super::super) fn dress_bank(
    data: &mut UndergrowthData,
    centre: [f64; 2],
    density: f64,
    trees: &[LandscapeTree],
) {
    break_reeds(data, centre);
    let [cx, cz] = centre;
    let floor = Floor {
        trees,
        shade: Shade::new(trees),
    };
    for i in 0..7200 {
        let (a, b) = r2(i + (5 << 22));
        let x = cx + 24. * (a - 0.5);
        let z = cz + 24. * (b - 0.5);
        let near = 1. - smoothstep(6., 12., (x - cx).hypot(z - cz));
        let bank = (x - creek_x(z)).abs() - SHORE_M;
        if bank < 0.2 || unit(i, 1501) >= near * density {
            continue;
        }
        let dark = floor.shade(x, z);
        let open = 1. - smoothstep(0.07, 0.52, dark);
        let wet = 1. - smoothstep(1., 5., bank);
        let patch = smoothstep(0.31, 0.68, fbm(x / 1.3, z / 1.8, 3, 1510));
        let vigour = (0.14 + 0.86 * patch) * (0.23 + 0.77 * open.max(wet));
        let herb = unit(i, 1502) < 0.055 + 0.14 * dark;
        let chance = if herb { 0.18 + 0.28 * patch } else { vigour };
        if unit(i, 1503) >= chance {
            continue;
        }

        let age = 0.58 * unit(i, 1504) + 0.42 * fbm(x / 2., z / 3., 2, 1515);
        let size = (0.29 + 0.33 * unit(i, 1505)) * (0.78 + 0.55 * vigour);
        let count = if herb { 4 } else { 5 + (6. * patch) as u64 };
        for j in 0..count {
            let draw = |salt| unit(i * 16 + j, salt);
            let turn = TAU * draw(1520);
            let r = 0.24 * draw(1521);
            let (x, z) = (x + r * turn.cos(), z + r * turn.sin());
            if x.abs().max(z.abs()) >= super::super::EXTENT_M / 2.
                || water(x, z) > 0.46
                || trail_distance(x, z) < 1.35
                || floor.root_clearance(x, z) < 0.055
            {
                continue;
            }
            let scale = size * (0.61 + 0.69 * draw(1522));
            let tint = 0.72 * age + 0.28 * draw(1523);
            let plant = instance(
                [x, mesh_height(x, z), z, scale],
                [TAU * draw(1524), 0.54 * (draw(1525) - 0.5), dark, tint],
            );
            if herb {
                data.fronds.push(plant);
            } else {
                data.tufts.push(plant);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn woodland_colonies_thin_in_place_above_the_waterline() {
    let mut full = UndergrowthData::default();
    let mut half = UndergrowthData::default();
    dress_bank(&mut full, [29.12, 54.], 1., &[]);
    dress_bank(&mut half, [29.12, 54.], 0.5, &[]);
    full.validate().unwrap();
    for (dense, sparse) in [(&full.tufts, &half.tufts), (&full.fronds, &half.fronds)] {
        assert!(!sparse.is_empty() && sparse.len() < dense.len());
        let mut all = dense.iter();
        assert!(sparse.iter().all(|plant| all.any(|p| p == plant)));
        for item in dense {
            let [x, y, z, _] = item.pos_scale.map(f64::from);
            assert!(water(x, z) <= 0.46 && trail_distance(x, z) >= 1.35);
            assert!((mesh_height(x, z) - y).abs() < 1e-3);
        }
    }
}

#[cfg(test)]
#[test]
fn woodland_reeds_leave_gaps_and_short_fringes() {
    let mut data = UndergrowthData::default();
    for i in 0..400 {
        let z = 34. + i as f64 * 0.1;
        data.reeds.push(instance(
            [creek_x(z) + SHORE_M, 0., z, 1.],
            [0., 0., 0., 0.5],
        ));
    }
    break_reeds(&mut data, [29.12, 54.]);
    assert!(data.reeds.len() < 400);
    assert!(data.reeds.iter().any(|r| r.pos_scale[3] > 0.9));
    assert!(data.reeds.iter().any(|r| r.pos_scale[3] < 0.65));
}
