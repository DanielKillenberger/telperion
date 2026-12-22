//! The port gives what mote's shader gives, and the rule behaves as it says.
use super::{
    climate::{snow_line, Place},
    ground::{Ground, FINEST},
    mote::{self, Spot},
    nutrients, share,
    site::{direction, dot, level_axes},
    sizes::Sizes,
    species, stand,
    water::Soil,
};

/// What mote's own shaders gave, run by `shader-truth.mjs` in the evidence folder.
const TRUTH: &str = include_str!("mote-truth.txt");
/// Soil that holds nothing back.
const RICH: f32 = Soil::LEVEL.nutrients;

fn numbers(line: &str) -> Vec<f64> {
    let cells = line.split_whitespace().skip(1);
    cells.map(|c| c.parse().expect("a number")).collect()
}

fn rows(kind: &str) -> Vec<Vec<f64>> {
    let of_kind = TRUTH
        .lines()
        .filter(|l| l.split_whitespace().next() == Some(kind));
    of_kind.map(numbers).collect()
}

/// Writes the places `shader-truth.mjs` asks mote about: twelve directions,
/// and for each the brick its ground lies in at three depths.
#[test]
#[ignore = "writes the questions for the shader run, on demand"]
fn write_the_questions() {
    let mut ground = Ground::default();
    let mut out = String::new();
    for k in 0..12 {
        let (latitude, longitude) = (f64::from(k) * 13.0 - 71.0, f64::from(k * 97 % 360) - 180.0);
        let up = direction(latitude, longitude);
        let p = up.map(|v| v * (mote::RADIUS + ground.surface(up, FINEST).height));
        let at = Spot::new(p).at;
        out += &format!("spot {} {} {}\n", at[0], at[1], at[2]);
        for level in [6, 10, FINEST] {
            let brick = at.map(|v| v >> (30 - level));
            out += &format!("brick {level} {} {} {}\n", brick[0], brick[1], brick[2]);
        }
    }
    let path = std::env::var("BELONG_QUESTIONS").expect("BELONG_QUESTIONS names the file");
    std::fs::write(path, out).expect("the questions");
}

#[test]
fn climate_fields_match_the_shader() {
    let spots = rows("spot");
    assert_eq!(spots.len(), 12);
    for row in spots {
        let spot = Spot {
            at: [row[0] as i32, row[1] as i32, row[2] as i32],
            rest: [0.0; 3],
        };
        let relief = mote::relief(spot);
        let ours = [
            relief,
            mote::arid(spot),
            mote::rockiness(spot, relief),
            spot.sine_latitude(),
        ];
        for (ours, theirs) in ours.into_iter().zip(&row[3..]) {
            assert!((f64::from(ours) - theirs).abs() < 2e-5, "{row:?}: {ours}");
        }
        let snow = mote::snow(spot.sine_latitude(), 1234.0);
        assert!((f64::from(snow) - row[7]).abs() < 2e-5, "{row:?}: {snow}");
    }
}

#[test]
fn ground_matches_the_shader() {
    let mut ground = Ground::default();
    let (mut worst, mut count) = ([0.0_f64; 16], 0);
    for row in rows("weights") {
        let level = row[0] as u32;
        let brick = ground.brick(level, [row[1] as i32, row[2] as i32, row[3] as i32]);
        for (k, theirs) in row[4..].iter().enumerate() {
            let off = (f64::from(brick[k * 211]) - theirs).abs();
            worst[level as usize] = worst[level as usize].max(off);
            count += 1;
        }
    }
    assert_eq!(count, 12 * 3 * 33);
    println!("worst difference, cells: {worst:?}");
    // In cells: at 8 m cells a hundredth is 8 cm of ground.
    assert!(worst.iter().all(|w| *w < 0.01), "{worst:?}");
}

/// Level ground with nothing special about it.
fn place(latitude: f32, high: f32) -> Place {
    Place {
        sine: latitude.to_radians().sin(),
        high,
        dry: -0.3,
        relief: 0.0,
    }
}

#[test]
fn summers_melt_the_snow_at_motes_snow_line() {
    for latitude in [0.0_f32, 20.0, 36.0, 45.0] {
        let line = snow_line(latitude.to_radians().sin());
        let climate = place(latitude, line).climate();
        let mut warmest = climate.warmth;
        warmest.sort_by(f32::total_cmp);
        let summer = warmest[9..].iter().sum::<f32>() / 3.0;
        assert!((summer - 1.2).abs() < 0.3, "{latitude}: {summer}");
    }
}

#[test]
fn no_tree_stands_above_the_tree_line_or_on_bare_rock() {
    let species = species::all();
    let (_, high) = share::on_level(&species, &place(36.0, 2000.0).climate(), RICH);
    assert_eq!(high.cover, 0.0);
    let climate = place(36.0, 200.0).climate();
    let rock = Soil {
        depth: 0.0,
        ..Soil::LEVEL
    };
    let site = species::Site::new(&climate, climate.year().water(rock), rock);
    assert_eq!(share::usual(&species, &site).cover, 0.0);
    let (_, low) = share::on_level(&species, &climate, RICH);
    assert!(low.cover > 0.5, "{low:?}");
}

#[test]
fn planted_forms_are_never_sown() {
    let species = species::all();
    let planted: Vec<_> = species.iter().filter(|s| !s.sown).collect();
    assert_eq!(planted.len(), 2);
    for latitude in 0..60 {
        let (_, shares) = share::on_level(&species, &place(latitude as f32, 100.0).climate(), RICH);
        for (s, part) in species.iter().zip(&shares.part) {
            assert!(s.sown || *part == 0.0, "{} at {latitude}", s.name);
        }
    }
}

#[test]
fn old_ground_goes_to_those_that_bear_shade() {
    let species = species::all();
    let climate = place(36.0, 100.0).climate();
    let site = species::Site::new(&climate, climate.year().water(Soil::LEVEL), Soil::LEVEL);
    let forest = share::Forest::new(&species, &site);
    let shade = |age: f32| {
        let part = forest.at_age(age, 300.0);
        species
            .iter()
            .zip(&part)
            .map(|(s, p)| s.shade * p)
            .sum::<f32>()
    };
    assert!(shade(300.0) > shade(100.0) && shade(100.0) > shade(5.0));
}

#[test]
fn longitude_grows_to_the_right_of_someone_facing_north() {
    for [latitude, longitude] in [[0.0, 0.0], [36.0, 82.0], [-50.0, -170.0]] {
        let [east, north] = level_axes(direction(latitude, longitude));
        assert!(dot(direction(latitude, longitude + 1.0), east) > 0.01);
        assert!(dot(direction(latitude + 1.0, longitude), north) > 0.01);
    }
}

/// Where beech, birch, oak and pine meet on a mountain's flank.
const FLANK: [f64; 2] = [35.7977, 82.228_27];

fn square(north: f64, wide: f64) -> stand::Square {
    let up = direction(FLANK[0], FLANK[1]);
    let [_, along] = level_axes(up);
    let p = [0, 1, 2].map(|k| up[k] * mote::RADIUS + along[k] * north);
    let size = p.iter().map(|v| v * v).sum::<f64>().sqrt();
    stand::Square {
        up: p.map(|v| v / size),
        wide,
    }
}

#[test]
fn a_tree_stands_in_every_square_that_holds_its_place() {
    let species = species::all();
    let sizes = Sizes::new(&species);
    let (a, b) = (square(0.0, 120.0), square(50.0, 120.0));
    let inside = |square: &stand::Square, at: [i32; 3]| {
        let p = at.map(|v| f64::from(v) * f64::from(mote::STEP));
        let axes = level_axes(square.up);
        axes.iter()
            .all(|a| dot(p, *a).abs() < square.wide / 2.0 - 0.1)
    };
    let shared = |square: &stand::Square| {
        let mut out: Vec<_> = stand::trees(square, &species, &sizes)
            .into_iter()
            .filter(|t| inside(&a, t.at) && inside(&b, t.at))
            .map(|t| (t.at, t.seed, t.species, t.age.to_bits()))
            .collect();
        out.sort_unstable();
        out
    };
    let one = shared(&a);
    assert!(one.len() > 100, "{}", one.len());
    assert_eq!(one, shared(&b));
}

#[test]
fn trees_cover_the_ground_the_rule_gives_them() {
    let species = species::all();
    let sizes = Sizes::new(&species);
    let wide = 400.0;
    let square = square(0.0, wide);
    let mut stood = vec![0.0; species.len()];
    for t in stand::trees(&square, &species, &sizes) {
        stood[t.species] += std::f64::consts::PI * f64::from(t.crown).powi(2) / (wide * wide);
    }
    let mut ground = Ground::default();
    let mut wanted = vec![0.0; species.len()];
    let [east, north] = level_axes(square.up);
    const SIDE: usize = 40;
    for k in 0..SIDE * SIDE {
        let off = |i: usize| ((i as f64 + 0.5) / SIDE as f64 - 0.5) * wide;
        let (e, n) = (off(k % SIDE), off(k / SIDE));
        let p = [0, 1, 2].map(|a| square.up[a] * mote::RADIUS + east[a] * e + north[a] * n);
        let size = dot(p, p).sqrt();
        let spot = stand::spot(&mut ground, &species, p.map(|v| v / size));
        let parts = spot.forest.at_age(spot.opening.age, spot.opening.area);
        for (w, part) in wanted.iter_mut().zip(parts) {
            *w += f64::from(part * spot.forest.cover) / (SIDE * SIDE) as f64;
        }
    }
    for (s, (stood, wanted)) in species.iter().zip(stood.iter().zip(&wanted)) {
        println!("{}: {stood:.3} stood, {wanted:.3} wanted", s.name);
    }
    for (s, (stood, wanted)) in species.iter().zip(stood.iter().zip(&wanted)) {
        assert!(
            (stood - wanted).abs() < 0.03,
            "{}: {stood} for {wanted}",
            s.name
        );
    }
}

/// Level ground over the planet feeds as many places poorly as Germany's
/// forests do, and bare rock is poorer than the ground beside it.
#[test]
fn the_ground_is_as_poor_as_real_forest_ground() {
    let mut rocks: Vec<f32> = (0..20_000)
        .map(|k| {
            let turn = f64::from(k) * 137.507_764;
            let latitude = (1.0 - (f64::from(k) + 0.5) / 10_000.0).asin().to_degrees();
            Spot::new(direction(latitude, turn).map(|v| v * mote::RADIUS))
        })
        .map(nutrients::rock)
        .collect();
    let mean = rocks.iter().sum::<f32>() / 20_000.0;
    let spread = (rocks.iter().map(|r| (r - mean).powi(2)).sum::<f32>() / 20_000.0).sqrt();
    assert!(
        mean.abs() < 0.03 && (spread - 1.0).abs() < 0.03,
        "{mean} {spread}"
    );
    rocks.sort_by(f32::total_cmp);
    for (share, normal) in [(0.1, -1.282), (0.3, -0.524), (0.7, 0.524), (0.9, 1.282)] {
        let found = rocks[(share * 20_000.0) as usize];
        assert!((found - normal).abs() < 0.1, "{share}: {found}");
    }
    let spot = Spot::new(direction(35.8, 82.2).map(|v| v * mote::RADIUS));
    let bare = Soil {
        depth: 0.2,
        ..Soil::LEVEL
    };
    assert!(nutrients::rank(spot, &bare) < nutrients::rank(spot, &Soil::LEVEL));
}

#[test]
fn poor_soil_changes_nothing_where_nobody_has_looked() {
    let species = species::all();
    let climate = place(36.0, 1000.0).climate();
    let at = |feeds: f32| share::on_level(&species, &climate, feeds).1.part;
    assert_eq!(at(RICH), at(nutrients::of_rank(1.0)));
    assert_ne!(at(RICH), at(nutrients::of_rank(0.0)));
    let ranks = [0.0, 0.1, 0.3, 0.7, 0.9, 1.0].map(nutrients::of_rank);
    assert!(ranks.is_sorted(), "{ranks:?}");
    assert!(
        (ranks[2] - (0.755 + 0.875 * 4.80)).abs() < 1e-5,
        "{ranks:?}"
    );
}
