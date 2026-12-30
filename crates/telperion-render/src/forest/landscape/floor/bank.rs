//! Extra plants on a stretch of woodland floor. Scatter whole colonies so
//! the lighter setting keeps the same individual plants and bare patches.
use super::{
    creek_x, fbm, instance, mesh_height, r2, smoothstep, trail_distance, unit, water, Floor,
    LandscapeTree, Shade, UndergrowthData, SHORE_M, TAU,
};

fn break_reeds(data: &mut UndergrowthData, [cx, cz]: [f64; 2]) {
    let side = (cx - creek_x(cz)).signum();
    data.reeds.retain_mut(|reed| {
        let [x, _, z, _] = reed.pos_scale.map(f64::from);
        let across = x - creek_x(z);
        let facing = across * side < 0.;
        let start = if facing { 29. } else { 23. };
        let near = 1. - smoothstep(start, 38., (x - cx).hypot(z - cz));
        if near == 0. {
            return true;
        }
        // Cut through the entire bed in places, with shallower notches
        // across its width. Short, leaning stems fringe the remaining islands.
        let edge = fbm(x / 1.2, z / 0.85, 2, 1555);
        let heart = if facing {
            let bed = fbm(z / 2.2, across.signum() * 9., 2, 1583);
            smoothstep(0.45, 0.68, 0.86 * bed + 0.14 * edge)
        } else {
            let run = fbm(z / 3.7, across.signum() * 19., 2, 1551);
            smoothstep(0.34, 0.62, 0.65 * run + 0.35 * edge)
        };
        let fringe = (near * (1. - heart)) as f32;
        reed.pos_scale[3] *= 1. - 0.76 * fringe;
        reed.rot_tint[1] += fringe * (edge as f32 - 0.5);
        reed.rot_tint[3] >= 0.82 * fringe * fringe && fringe < 0.98
    });
}

/// Isolated colonies on the facing waterline. Their spread runs along
/// the water so a few high tips still stand above the view across it.
fn facing_reeds(data: &mut UndergrowthData, [cx, cz]: [f64; 2], floor: &Floor<'_>, density: f64) {
    let side = (creek_x(cz) - cx).signum();
    for i in 0..300 {
        let (a, b) = r2(i + (6 << 22));
        let z = cz + 64. * (a - 0.5);
        let near = 1. - smoothstep(19., 32., (z - cz).abs());
        let bed = smoothstep(0.40, 0.65, fbm(z / 2.9, side * 3., 2, 1570));
        if unit(i, 1571) >= near * density * bed {
            continue;
        }
        let height = 0.35 + 0.65 * unit(i, 1572);
        let lean = 0.48 * (unit(i, 1573) - 0.5);
        for j in 0..8 {
            let draw = |salt| unit(i * 8 + j, salt);
            let z = z + 0.86 * (draw(1574) - 0.5);
            let x = creek_x(z) + side * (SHORE_M + 0.72 * b + 0.42 * (draw(1575) - 0.5));
            if x.abs().max(z.abs()) >= super::super::EXTENT_M / 2.
                || floor.root_clearance(x, z) < 0.2
            {
                continue;
            }
            let scale = height * (0.54 + 0.83 * draw(1576));
            data.reeds.push(instance(
                [x, mesh_height(x, z), z, scale],
                [
                    TAU * draw(1577),
                    lean + 0.52 * (draw(1578) - 0.5),
                    floor.shade(x, z),
                    draw(1579),
                ],
            ));
        }
    }
}

pub(in super::super) fn dress_bank(
    data: &mut UndergrowthData,
    centre: [f64; 2],
    density: f64,
    trees: &[LandscapeTree],
) {
    let [cx, cz] = centre;
    let floor = Floor {
        trees,
        shade: Shade::new(trees),
    };
    facing_reeds(data, centre, &floor, density);
    // Both sowings share one waterline. Cut channels after planting so
    // the second set of clumps cannot fill the openings in the first.
    break_reeds(data, centre);
    // Keep the original meadow in clearings, but thin its scattered
    // shoots where little sky reaches the ground.
    data.tufts.retain(|plant| {
        let [x, _, z, _] = plant.pos_scale.map(f64::from);
        let dark = smoothstep(0.24, 0.47, floor.shade(x, z));
        let key = u64::from((x as f32).to_bits()) << 32 | u64::from((z as f32).to_bits());
        unit(key, 1530) >= 0.95 * dark
    });
    // Herbs and shade grasses share the first sowing. Two lighter
    // sowings follow the sky above the water and breaks in the canopy.
    const SOWING: u64 = 7200;
    let side = (cx - creek_x(cz)).signum();
    const SHORE: u64 = 4900;
    for i in 0..3 * SOWING + 2 * SHORE {
        let (a, b) = r2(i + (5 << 22));
        // Continue the colonies around the bend where the circular bed
        // falls away. Follow the waterline, including on the outside turn.
        let bend = i >= 3 * SOWING;
        let (x, z, near) = if bend {
            let z = cz + 44. * (b - 0.5);
            let facing = i >= 3 * SOWING + SHORE;
            let bank = if facing { -side } else { side };
            let x = creek_x(z) + bank * (SHORE_M + 0.45 + 5.2 * a);
            // On the far shore only the length along the creek matters.
            // The whole channel lies between that shore and the bed.
            let join = if facing {
                0.86
            } else {
                0.30 + 0.58 * smoothstep(4., 9., (x - cx).hypot(z - cz))
            };
            (x, z, join * (1. - smoothstep(14., 22., (z - cz).abs())))
        } else {
            let x = cx + 24. * (a - 0.5);
            let z = cz + 24. * (b - 0.5);
            (x, z, 1. - smoothstep(6., 12., (x - cx).hypot(z - cz)))
        };
        let bank = (x - creek_x(z)).abs() - SHORE_M;
        if bank < 0.2 || unit(i, 1501) >= near * density {
            continue;
        }
        let dark = floor.shade(x, z);
        let open = 1. - smoothstep(0.16, 0.47, dark);
        let wet = (1. - smoothstep(1.8, 5.6, bank)) * (1. - smoothstep(0.41, 0.65, dark));
        let herb = unit(i, 1502) < 0.055 + 0.14 * dark;
        let exposure = open.max(1. - smoothstep(3.5, 7., bank));
        if i >= SOWING && !bend && (herb || unit(i, 1506) >= 0.9 * exposure) {
            continue;
        }
        let island = fbm(x / 1.3, z / 1.8, 3, 1510);
        let patch = smoothstep(0.37, 0.59, island);
        let hollow = smoothstep(0.31, 0.55, fbm(x / 0.76, z / 0.93, 2, 1533));
        let growth = if (x - creek_x(z)) * side < 0. {
            0.28 + 0.72 * patch
        } else {
            (0.07 + 0.93 * patch) * (0.42 + 0.58 * hollow)
        };
        let vigour = growth * (0.05 + 0.95 * open.max(wet));
        let chance = if herb { 0.18 + 0.28 * patch } else { vigour };
        if unit(i, 1503) >= chance {
            continue;
        }

        // In the lee of a tree keep the darker short growth. At the
        // water a stand of taller blades ripens and bends together.
        let bed = fbm(x / 2., z / 3., 2, 1515);
        let edge = (1. - smoothstep(1., 4., bank)) * (1. - smoothstep(0.22, 0.56, dark));
        let flush = 0.52 * smoothstep(0.32, 0.67, bed) + 0.36 * edge + 0.12 * open;
        let age = 0.58 * unit(i, 1504) + 0.42 * bed;
        let lay = smoothstep(0.67, 0.95, unit(i, 1507));
        let size = (0.35 + 0.39 * unit(i, 1505)) * (0.72 + 0.66 * vigour);
        let count = if herb { 4 } else { 5 + (6. * patch) as u64 };
        for j in 0..count {
            let draw = |salt| unit(i * 16 + j, salt);
            let turn = TAU * draw(1520);
            let r = 0.26 * draw(1521).sqrt();
            let (x, z) = (x + r * turn.cos(), z + r * turn.sin());
            if x.abs().max(z.abs()) >= super::super::EXTENT_M / 2.
                || water(x, z) > 0.46
                || trail_distance(x, z) < 1.35
                || floor.root_clearance(x, z) < 0.055
            {
                continue;
            }
            let scale = size * (0.51 + 0.84 * draw(1522));
            let tint = 0.68 * age + 0.32 * draw(1523) - 0.09 * wet;
            let lean = 0.80 * (draw(1525) - 0.5);
            let (scale, lean, tint) = if herb {
                (scale, lean, tint)
            } else {
                (
                    scale * (0.57 + 0.68 * flush),
                    lean * (1. + 1.65 * lay),
                    0.57 * tint + 0.43 * flush,
                )
            };
            let plant = instance(
                [x, mesh_height(x, z), z, scale],
                [TAU * draw(1524), lean, dark, tint.max(0.)],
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
    let bend = full.tufts.iter().filter(|p| {
        let [x, _, z, _] = p.pos_scale.map(f64::from);
        (37. ..42.).contains(&z) && (1. ..4.).contains(&(x - creek_x(z) - SHORE_M))
    });
    assert!(bend.count() > 100);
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

#[test]
fn both_reed_layers_leave_open_water_between_beds() {
    let mut data = UndergrowthData::default();
    for i in 0..160 {
        let z = 29. + i as f64 * 0.1;
        data.reeds.push(instance(
            [creek_x(z) - SHORE_M, 0., z, 1.],
            [0., 0., 0., 0.5],
        ));
    }
    dress_bank(&mut data, [29.12, 54.], 1., &[]);
    let mut occupied = [false; 32];
    for reed in data.reeds {
        let z = reed.pos_scale[2];
        if (29. ..45.).contains(&z) {
            occupied[((z - 29.) * 2.) as usize] = true;
        }
    }
    assert!(occupied.windows(4).any(|w| w == [true; 4]));
    assert!(occupied.windows(3).any(|w| w == [false; 3]));
}

#[test]
fn woodland_grass_thins_under_crowns_away_from_water() {
    use super::super::Stand;
    use telperion_core::math::Vec3;
    let centre = [29.12, 54.];
    let tree = LandscapeTree {
        position: Vec3::new(32., 0., 54.),
        age: 80.,
        stand: Stand::Shade,
        seed: 1,
        yaw: 0.,
        hero: false,
    };
    let under_crown = |trees: &[LandscapeTree]| {
        let mut data = UndergrowthData::default();
        dress_bank(&mut data, centre, 1., trees);
        data.tufts
            .iter()
            .filter(|item| {
                let [x, _, z, _] = item.pos_scale.map(f64::from);
                // Exclude the root collar itself from the comparison.
                (1.5..3.5).contains(&(x - 32.).hypot(z - 54.))
            })
            .count()
    };
    let shaded = under_crown(&[tree]);
    assert!(shaded > 0 && under_crown(&[]) > 2 * shaded);
}

#[test]
fn woodland_facing_shore_grows_tall_and_short_reeds_in_separate_groups() {
    let mut data = UndergrowthData::default();
    let floor = Floor {
        trees: &[],
        shade: Shade::new(&[]),
    };
    facing_reeds(&mut data, [29.12, 54.], &floor, 1.);
    let mut stems = [0; 32];
    let mut low = 0;
    let mut high = 0;
    for reed in &data.reeds {
        let [x, y, z, h] = reed.pos_scale.map(f64::from);
        assert!((SHORE_M - 0.22..SHORE_M + 0.94).contains(&(creek_x(z) - x)));
        assert!((mesh_height(x, z) - y).abs() < 1e-3);
        if (36. ..52.).contains(&z) {
            stems[((z - 36.) * 2.) as usize] += 1;
            low += usize::from(h < 0.4);
            high += usize::from(h > 0.85);
        }
    }
    assert!(stems.contains(&0) && stems.iter().any(|&n| n > 8));
    assert!(low > 0 && high > 0);
}

#[test]
fn wet_margin_grows_taller_and_riper_than_the_upper_bank() {
    let mut data = UndergrowthData::default();
    dress_bank(&mut data, [29.12, 54.], 1., &[]);
    let means = |range: std::ops::Range<f64>| {
        let (mut count, mut height, mut tint) = (0, 0., 0.);
        for tuft in &data.tufts {
            let [x, _, z, scale] = tuft.pos_scale.map(f64::from);
            if range.contains(&((x - creek_x(z)).abs() - SHORE_M)) {
                count += 1;
                height += scale;
                tint += f64::from(tuft.rot_tint[3]);
            }
        }
        assert!(count > 100);
        (height / count as f64, tint / count as f64)
    };
    let (height, tint) = means(0. ..1.5);
    let (short, green) = means(4. ..8.);
    assert!(height > 1.1 * short && tint > green + 0.05);
    assert!(data.tufts.iter().any(|p| p.rot_tint[1].abs() > 0.7));
}

#[test]
fn grass_gathers_in_colonies_on_both_shores() {
    let mut data = UndergrowthData::default();
    dress_bank(&mut data, [29.12, 54.], 1., &[]);
    for side in [-1., 1.] {
        let mut density = [0; 16];
        for tuft in &data.tufts {
            let [x, _, z, _] = tuft.pos_scale.map(f64::from);
            let bank = side * (x - creek_x(z)) - SHORE_M;
            if (0.5..3.5).contains(&bank) && (38.0..54.0).contains(&z) {
                density[(z - 38.) as usize] += 1;
            }
        }
        assert!(density.iter().sum::<usize>() > 800, "{density:?}");
        assert!(
            density.iter().max().unwrap() > &(3 * density.iter().min().unwrap()),
            "{density:?}"
        );
    }
}
