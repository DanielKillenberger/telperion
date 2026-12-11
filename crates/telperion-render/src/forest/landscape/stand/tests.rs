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
                ecology::niche(s, creek_x(0.0) + offset, 0.0, f64::from(*i) / 1000.0) == target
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
