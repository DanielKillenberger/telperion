//! The port gives what mote's shader gives, and the rule behaves as it says.
use super::{
    climate::{snow_line, Place},
    ground::{Ground, FINEST},
    mote::{self, Spot},
    share,
    site::direction,
    species, water::Soil,
};

/// What mote's own shaders gave, run by `shader-truth.mjs` in the evidence folder.
const TRUTH: &str = include_str!("mote-truth.txt");

fn numbers(line: &str) -> Vec<f64> {
    let cells = line.split_whitespace().skip(1);
    cells.map(|c| c.parse().expect("a number")).collect()
}

fn rows(kind: &str) -> Vec<Vec<f64>> {
    let of_kind = TRUTH.lines().filter(|l| l.split_whitespace().next() == Some(kind));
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
        let ours = [relief, mote::arid(spot), mote::rockiness(spot, relief), spot.sine_latitude()];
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
    let (_, high) = share::on_level(&species, &place(36.0, 2000.0).climate());
    assert_eq!(high.cover, 0.0);
    let climate = place(36.0, 200.0).climate();
    let rock = Soil { depth: 0.0, ..Soil::LEVEL };
    let site = species::Site::new(&climate, climate.year().water(rock), rock);
    assert_eq!(share::usual(&species, &site).cover, 0.0);
    let (_, low) = share::on_level(&species, &climate);
    assert!(low.cover > 0.5, "{low:?}");
}

#[test]
fn planted_forms_are_never_sown() {
    let species = species::all();
    let planted: Vec<_> = species.iter().filter(|s| !s.sown).collect();
    assert_eq!(planted.len(), 2);
    for latitude in 0..60 {
        let (_, shares) = share::on_level(&species, &place(latitude as f32, 100.0).climate());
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
        species.iter().zip(&part).map(|(s, p)| s.shade * p).sum::<f32>()
    };
    assert!(shade(300.0) > shade(100.0) && shade(100.0) > shade(5.0));
}
