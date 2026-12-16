use super::*;

#[test]
fn a_thousand_trees_stand_apart_on_open_ground_and_none_floats() {
    let trees = landscape_specs(1024);
    assert_eq!(trees.len(), 1024);
    assert_eq!(trees.iter().filter(|t| t.hero).count(), 8);
    let mut seeds: Vec<u32> = trees.iter().map(|t| t.seed).collect();
    seeds.sort_unstable();
    seeds.dedup();
    assert_eq!(seeds.len(), 1024, "every tree has its own seed");

    let track = flight::corridor_track();
    let gorge = 1024 - mantle_count(1024);
    assert_eq!(mantle_count(1024), 349);
    for (i, tree) in trees.iter().enumerate() {
        let p = tree.position;
        let r = p.x.hypot(p.z);
        assert!(
            p.x.abs() < 272.0 && p.z.abs() < 272.0,
            "{p:?} is off the ground"
        );
        let ground = mesh_height(p.x, p.z);
        assert!(p.y < ground, "{p:?} floats");
        let young = (12.0..=25.0).contains(&tree.age);
        let mature = (36.0..=68.0).contains(&tree.age);
        assert!(
            (young || mature) && tree.age.fract() == 0.0,
            "age {}",
            tree.age
        );
        assert!((0.0..TAU).contains(&tree.yaw));
        if tree.hero {
            assert!(mature, "a showcase tree is mature");
        } else {
            if i < gorge {
                assert!(r <= FOREST_RADIUS, "{p:?} is inside the gorge");
            } else {
                assert!(
                    r >= FOREST_RADIUS && p.x.abs() <= MANTLE_HALF && p.z.abs() <= MANTLE_HALF,
                    "{p:?} is on the skyline band"
                );
            }
            assert!(clears_flight(&track, p.x, p.z), "{p:?} stands in the open");
        }
    }
    let filled: Vec<_> = trees.iter().filter(|t| !t.hero).collect();
    let young = filled.iter().filter(|t| t.age <= 25.0).count() as f64;
    let share = young / filled.len() as f64;
    assert!((0.28..=0.42).contains(&share), "understory share {share}");
    for (i, a) in filled.iter().enumerate() {
        for b in &filled[i + 1..] {
            let d = (a.position.x - b.position.x).hypot(a.position.z - b.position.z);
            assert!(d >= MIN_GAP - 1e-9, "{d} m between two trees");
        }
    }
}

#[test]
fn the_stands_follow_the_ground_and_no_row_lines_up() {
    let trees = landscape_specs(1024);
    let share = |pick: &dyn Fn(&LandscapeTree) -> bool, stand: Stand| {
        let group: Vec<_> = trees.iter().filter(|t| pick(t)).collect();
        group.iter().filter(|t| t.stand == stand).count() as f64 / group.len().max(1) as f64
    };
    let high = |t: &LandscapeTree| t.position.y > 15.0;
    let low = |t: &LandscapeTree| t.position.y < 7.0;
    assert!(share(&high, Stand::Ridge) > 0.75, "ridges hold evergreens");
    assert!(share(&low, Stand::Ridge) < 0.1, "the valley floor does not");
    for stand in [Stand::Knoll, Stand::Glade, Stand::Shade] {
        assert!(share(&low, stand) > 0.1, "{stand:?} is on the valley floor");
    }
    // A grid shows as a peak in how many trees share a coordinate band:
    // binned at a metre, no band along either axis holds a crowd.
    for axis in [0, 1] {
        let mut bins = std::collections::HashMap::new();
        for t in &trees {
            let v = if axis == 0 {
                t.position.x
            } else {
                t.position.z
            };
            *bins.entry(v.floor() as i64).or_insert(0) += 1;
        }
        let most = bins.values().max().copied().unwrap_or(0);
        assert!(most <= 12, "{most} trees share one metre band");
    }
}

#[test]
fn a_small_count_keeps_the_showcase_first() {
    let few = landscape_specs(4);
    assert_eq!(few.len(), 4);
    assert!(few.iter().all(|t| t.hero));
    assert_eq!(landscape_specs(64)[..8], landscape_specs(8)[..]);
}

const COUNTS: [usize; 5] = [8, 64, 256, 512, 1024];

#[test]
fn every_density_seats_roots_and_keeps_the_whole_flight_clear() {
    let track = flight::corridor_track();
    let heroes = landscape_specs(8);
    for count in COUNTS {
        let trees = landscape_specs(count);
        assert_eq!(trees.len(), count);
        assert_eq!(trees[..8], heroes);
        assert_eq!(trees, landscape_specs(count));
        for (i, t) in trees.iter().enumerate() {
            assert_eq!(t.hero, i < HERO_COUNT);
            assert_eq!(
                t.seed,
                if t.hero {
                    9001 + i as u32
                } else {
                    FIRST_SEED + (i - HERO_COUNT) as u32
                }
            );
            let r = t.root_radius_m();
            let p = t.position;
            assert!(t.crown_radius_m() <= super::super::MAX_CROWN_RADIUS_M);
            assert!((0.0..=1.0).contains(&t.canopy_density()));
            assert!(shore_clearance(p.x, p.z) > r + 0.35, "shore {t:?}");
            assert!(trail_clearance(p.x, p.z) > r + 0.35, "trail {t:?}");
            let s = site(p.x, p.z);
            assert!(s.rock < 0.75 && s.slope < 0.26, "cliff {t:?}");
            assert!(clears_flight(&track, p.x, p.z), "flight {t:?}");
            assert!(flight::track_distance(&track, p.x, p.z) >= CORRIDOR_CLEAR);
            for j in 0..32 {
                let (sin, cos) = (TAU * f64::from(j) / 32.0).sin_cos();
                let depth = mesh_height(p.x + cos * r, p.z + sin * r) - p.y;
                assert!(
                    (0.0..=ROOT_SINK + 0.75 * r + 0.09).contains(&depth),
                    "root depth {depth} m at {t:?}"
                );
            }
            for a in &trees[..i] {
                let d = (p.x - a.position.x).hypot(p.z - a.position.z);
                assert!(
                    d >= ecology::separation(t, a),
                    "{d} m between {t:?} and {a:?}"
                );
            }
        }
    }
}

#[test]
fn a_meadow_broadleaf_frames_the_left_of_the_trail_bend() {
    let t = landscape_specs(8)[5];
    assert_eq!(t.seed, 9006);
    let p = t.position;
    assert!(trail_clearance(p.x, p.z) > t.root_radius_m() + 0.35);
    assert!(p.x < super::super::trail_x(p.z));
    assert_eq!(t.stand, Stand::Knoll);

    // Leave room for the crown on the left and keep the creek open.
    let camera = flight::landscape_camera_at(20.5);
    let m = camera.view_projection(16.0 / 9.0).map(f64::from);
    let clip = |i: usize| m[i] * p.x + m[i + 4] * p.y + m[i + 8] * p.z + m[i + 12];
    let w = clip(3);
    assert!(w > 0.0 && clip(1).abs() < w);
    let screen_x = 0.5 * (1.0 + clip(0) / w);
    assert!((0.08..0.25).contains(&screen_x), "trunk at {screen_x}");
}

#[test]
fn flight_segments_between_eye_samples_are_reserved() {
    let track = [(-1.0, 0.0), (1.0, 0.0)];
    assert!(flight::track_distance(&track, 0.0, 8.59) > CORRIDOR_CLEAR);
    assert!(!clears_flight(&track, 0.0, 8.59));
    assert!(clears_flight(&track, 0.0, 8.61));
}

#[test]
fn recruits_cluster_more_tightly_than_veterans() {
    let trees = landscape_specs(1024);
    let mean_neighbour = |pick: fn(&LandscapeTree) -> bool| {
        let mut n = 0;
        let mut sum = 0.0;
        for t in trees.iter().filter(|t| pick(t)) {
            sum += trees
                .iter()
                .filter(|o| o.seed != t.seed)
                .map(|o| (o.position.x - t.position.x).hypot(o.position.z - t.position.z))
                .fold(f64::INFINITY, f64::min);
            n += 1;
        }
        assert!(n > 80);
        sum / f64::from(n)
    };
    let young = mean_neighbour(|t| t.age <= 25.0);
    let veteran = mean_neighbour(|t| t.age >= 58.0);
    eprintln!("nearest neighbour, recruits {young:.2} m, veterans {veteran:.2} m");
    assert!(young < 0.8 * veteran);
}

#[test]
fn placement_cost_by_density() {
    for count in COUNTS {
        let mut samples = [std::time::Duration::ZERO; 5];
        for elapsed in &mut samples {
            let start = std::time::Instant::now();
            let trees = landscape_specs(count);
            *elapsed = start.elapsed();
            assert_eq!(trees.len(), count);
        }
        samples.sort_unstable();
        eprintln!("{count} trees, median placement time {:?}", samples[2]);
    }
}

#[test]
fn lower_slopes_respond_to_aspect_and_drainage_and_banks_favour_glades() {
    let mut soil = site(0.0, 0.0);
    soil.height = 5.0;
    soil.moisture = 0.35;
    soil.slope = 0.04;
    soil.exposure = 0.2;
    soil.meadow = 0.1;
    let frequency = |s: Site, offset: f64, target: Stand| {
        (0..1000)
            .filter(|i| {
                ecology::niche(s, creek_x(0.0) + offset, 0.0, 0.0, f64::from(*i) / 1000.0) == target
            })
            .count()
    };
    let sunny = Site {
        normal: [0.0, 0.96, 0.28],
        ..soil
    };
    let cool = Site {
        normal: [0.0, 0.96, -0.28],
        ..soil
    };
    assert!(frequency(sunny, 40.0, Stand::Knoll) > frequency(cool, 40.0, Stand::Knoll) + 200);
    let moist = Site {
        moisture: 0.85,
        ..cool
    };
    assert!(frequency(moist, 40.0, Stand::Shade) > frequency(cool, 40.0, Stand::Shade));
    assert!(frequency(moist, 11.0, Stand::Glade) > frequency(moist, 40.0, Stand::Glade));
}

#[test]
fn the_gorge_eases_into_the_skyline() {
    let trees = landscape_specs(1024);
    let density = |min: f64, max: f64| {
        let count = trees
            .iter()
            .filter(|t| (min..max).contains(&t.position.x.hypot(t.position.z)))
            .count();
        count as f64 * 10000.0 / ((max * max - min * min) * TAU * 0.5)
    };
    let inner = density(FOREST_RADIUS - 25.0, FOREST_RADIUS);
    let outer = density(FOREST_RADIUS, FOREST_RADIUS + 25.0);
    eprintln!("skyline join, {inner:.1} to {outer:.1} trees per hectare");
    assert!(inner.max(outer) < 1.6 * inner.min(outer));
}

#[test]
fn veterans_reserve_more_space_and_only_allow_tolerant_recruits_close() {
    let peer = tree(Stand::Knoll, 1, 45.0, 0.0, 0.0, 0.0);
    let veteran = LandscapeTree { age: 68.0, ..peer };
    let tolerant = LandscapeTree {
        stand: Stand::Shade,
        age: 20.0,
        ..peer
    };
    let pioneer = LandscapeTree {
        stand: Stand::Glade,
        ..tolerant
    };
    assert!(ecology::separation(&veteran, &peer) > ecology::separation(&peer, &peer));
    assert!(ecology::separation(&veteran, &tolerant) < ecology::separation(&veteran, &pioneer));
}

#[test]
fn competition_is_reciprocal_until_capped_and_breaks_ties_by_index() {
    let mut trees = [(-3.0, 4.0), (3.0, 4.0), (0.0, 0.0), (0.0, -5.1)]
        .map(|(x, z)| tree(Stand::Shade, 1, 45.0, x, z, 0.0));
    trees[0].position.y = 10.0;
    let graph = landscape_competition_neighbors(&trees, 5.0, usize::MAX);
    assert_eq!(graph, [vec![2], vec![2], vec![0, 1], vec![]]);
    assert_eq!(
        landscape_competition_neighbors(&trees, 5.0, 1),
        [vec![2], vec![2], vec![0], vec![]]
    );
    assert_eq!(
        landscape_competition_neighbors(&trees, 5.0, 0),
        vec![Vec::<usize>::new(); 4]
    );
    assert!(landscape_competition_neighbors(&[], 5.0, 1).is_empty());
}

#[test]
fn competition_matches_an_exhaustive_search_across_grid_boundaries() {
    let trees = landscape_specs(256);
    for (radius, cap) in [(8.0, 4), (25.0, 8), (42.0, 12)] {
        let graph = landscape_competition_neighbors(&trees, radius, cap);
        for (i, tree) in trees.iter().enumerate() {
            let mut expected = Vec::new();
            for (j, other) in trees.iter().enumerate() {
                let delta = tree.position - other.position;
                let distance = delta.x.hypot(delta.z);
                if i != j && distance <= radius {
                    expected.push((distance, j));
                }
            }
            expected.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let nearest: Vec<_> = expected.iter().take(cap).map(|pair| pair.1).collect();
            assert_eq!(graph[i], nearest, "tree {i} at radius {radius}");
        }
    }
}

#[test]
fn competition_cost_for_a_thousand_trees() {
    let trees = landscape_specs(1024);
    let query = || landscape_competition_neighbors(&trees, 25.0, 8);
    let expected = query();
    assert!(expected.iter().any(|row| row.len() == 8));
    let mut samples = [std::time::Duration::ZERO; 11];
    for elapsed in &mut samples {
        let start = std::time::Instant::now();
        let graph = query();
        *elapsed = start.elapsed();
        assert_eq!(graph, expected);
    }
    samples.sort_unstable();
    eprintln!(
        "1024 trees, median competition time {:?}, range {:?}–{:?}",
        samples[5], samples[0], samples[10]
    );
}

#[test]
fn the_gorge_alternates_between_clearings_and_multi_age_groves() {
    let trees = landscape_specs(1024);
    let (mut clear, mut dense, mut layered) = (0, 0, 0);
    // Sample 20 m neighbourhoods on a 10 m lattice inside the gorge.
    for x in -14..=14 {
        for z in -14..=14 {
            let (x, z) = (10.0 * f64::from(x), 10.0 * f64::from(z));
            if x.hypot(z) > 145.0 {
                continue;
            }
            let mut stems = 0;
            let (mut veteran, mut pole, mut recruit) = (false, false, false);
            for t in &trees {
                if (x - t.position.x).powi(2) + (z - t.position.z).powi(2) <= 400.0 {
                    stems += 1;
                    veteran |= t.age >= 58.0;
                    pole |= (36.0..=45.0).contains(&t.age);
                    recruit |= t.age <= 25.0 && t.stand == Stand::Shade;
                }
            }
            clear += usize::from(stems == 0);
            dense += usize::from(stems >= 16);
            layered += usize::from(veteran && pole && recruit);
        }
    }
    eprintln!("{clear} empty, {dense} dense, {layered} mixed-age neighbourhoods");
    assert!(clear >= 15 && dense >= 85 && layered >= 200);
}

#[test]
fn the_creek_opens_onto_meadow_opposite_each_gallery() {
    let trees = landscape_specs(1024);
    for (bank, bend) in [(-27.0, 38.0), (27.0, 0.0), (-27.0, -34.0)] {
        let stems = |offset: f64| {
            trees
                .iter()
                .filter(|t| {
                    let p = t.position;
                    (p.x - creek_x(p.z) - offset).hypot(p.z - bend) <= 18.0
                })
                .count()
        };
        let (opening, gallery) = (stems(bank), stems(-bank));
        eprintln!("bend {bend}: {opening} stems facing {gallery}");
        assert!(opening <= 1 && gallery >= 8);
    }
}

#[test]
fn added_crowns_leave_the_approach_to_each_showcase_open() {
    let trees = landscape_specs(1024);
    let times = [13.5, 16.5, 17.0, 16.0, 19.5, 20.5, 17.5, 11.5];
    for (hero, time) in trees.iter().zip(times) {
        let eye = flight::landscape_camera_at(time).position;
        let ray = hero.position - eye;
        for t in &trees[HERO_COUNT..] {
            let p = t.position - eye;
            let u = (p.x * ray.x + p.z * ray.z) / (ray.x * ray.x + ray.z * ray.z);
            if (0.0..1.0).contains(&u) {
                let d = (p.x - ray.x * u).hypot(p.z - ray.z * u);
                assert!(
                    d > t.crown_radius_m(),
                    "{} covers {} at {time}s",
                    t.seed,
                    hero.seed
                );
            }
        }
    }
}

#[test]
fn slope_root_retraction_keeps_every_root_within_3cm_of_valley_terrain() {
    use crate::TreePlacement;
    use telperion_core::{pipeline, presets::Preset};

    let trees = landscape_specs(64);
    let mut tested_sloped = 0usize;
    let mut tested_flat = 0usize;
    // Sample a mix of flat valley-floor showcases and the steepest sloped trees in the stand.
    let mut indexed: Vec<(usize, f64)> = trees
        .iter()
        .enumerate()
        .map(|(i, t)| (i, site(t.position.x, t.position.z).slope))
        .collect();
    indexed.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut picks: Vec<usize> = indexed.iter().take(6).map(|&(i, _)| i).collect();
    picks.extend(indexed.iter().rev().take(4).map(|&(i, _)| i));

    for idx in picks {
        let t = trees[idx];
        let slope = site(t.position.x, t.position.z).slope;
        let preset = match t.stand {
            Stand::Knoll => Preset::OregonWhiteOak,
            Stand::Glade => Preset::SilverBirch,
            Stand::Shade => Preset::EuropeanBeech,
            Stand::Ridge => Preset::NorwaySpruce,
        };
        let mut family = preset.parameters();
        family.skeleton.seed = t.seed;
        family.age = t.age;
        let base_reach = family.traits.roots.reach;
        t.apply_slope_root_retraction(&mut family);
        if family.traits.roots.reach < base_reach {
            tested_sloped += 1;
        } else {
            tested_flat += 1;
        }
        assert!(
            family.traits.roots.reach <= base_reach,
            "slope retraction must never expand root reach"
        );
        let built = pipeline::build(&family, pipeline::Request::drawn()).unwrap();
        let placement = TreePlacement::new(t.position, t.yaw);
        let curve = built.outputs.curve.as_ref().unwrap();
        let segs = family.surface.radial_segments.max(family.surface.lobes * 4) as usize;
        let (positions, _) = curve.rings(segs).unwrap();
        // A descending root starts inside solid wood. Slice the actual trunk
        // mesh at height `p.y` along each longitudinal edge (handling slight
        // natural trunk tilt without assuming horizontal rings or `(0, 0)`
        // centering) and verify `p` lies strictly inside every facet of that
        // cross-section.
        let trunk = &curve.runs[0];
        assert!(trunk.trunk);
        let n = trunk.sides(segs);
        let stem: Vec<_> = positions
            .chunks_exact(3)
            .take(n * trunk.count as usize)
            .map(|p| Vec3::new(p[0].into(), p[1].into(), p[2].into()))
            .collect();
        let rings: Vec<_> = stem.chunks_exact(n).collect();
        let inside_stem = |p: Vec3| {
            let mut slice = Vec::with_capacity(n);
            for i in 0..n {
                let Some(pair) = rings
                    .windows(2)
                    .find(|pair| pair[0][i].y <= p.y && p.y <= pair[1][i].y)
                else {
                    return false;
                };
                let dy = pair[1][i].y - pair[0][i].y;
                let t = if dy > 1e-9 {
                    (p.y - pair[0][i].y) / dy
                } else {
                    0.0
                };
                slice.push(pair[0][i] + (pair[1][i] - pair[0][i]) * t);
            }
            let cx = slice.iter().map(|v| v.x).sum::<f64>() / n as f64;
            let cz = slice.iter().map(|v| v.z).sum::<f64>() / n as f64;
            let pr = Vec3::new(p.x - cx, 0.0, p.z - cz);
            (0..n).all(|i| {
                let j = (i + 1) % n;
                let qi = Vec3::new(slice[i].x - cx, 0.0, slice[i].z - cz);
                let qj = Vec3::new(slice[j].x - cx, 0.0, slice[j].z - cz);
                let dir = (qi + qj).normalized();
                pr.dot(dir) < qi.dot(dir).min(qj.dot(dir))
            })
        };
        let mut v_at = 0usize;
        for run in &curve.runs {
            let sides = run.sides(segs);
            let verts = run.count as usize * sides + 2;
            if run.root {
                for ring in 0..run.count as usize {
                    let base = v_at + ring * sides;
                    let mut min_float = f64::INFINITY;
                    for side in 0..sides {
                        let vi = base + side;
                        let local = telperion_core::math::Vec3::new(
                            f64::from(positions[3 * vi]),
                            f64::from(positions[3 * vi + 1]),
                            f64::from(positions[3 * vi + 2]),
                        );
                        let w = placement.world_point(local);
                        let ground = mesh_height(w.x, w.z);
                        min_float = min_float.min(w.y - ground);
                    }
                    let enclosed = || {
                        positions[base * 3..(base + sides) * 3]
                            .chunks_exact(3)
                            .all(|p| inside_stem(Vec3::new(p[0].into(), p[1].into(), p[2].into())))
                    };
                    assert!(
                        min_float <= 0.03 || (ring < 2 && enclosed()),
                        "tree {} (stand={:?}, slope={slope:.3}) root ring {ring} floated {:.4} m > 3 cm above terrain",
                        t.seed,
                        t.stand,
                        min_float
                    );
                }
            }
            v_at += verts;
        }
    }
    assert!(
        tested_sloped >= 4 && tested_flat >= 1,
        "expected both retracted sloped trees and un-retracted flat trees (retracted={tested_sloped}, full={tested_flat})"
    );
}
