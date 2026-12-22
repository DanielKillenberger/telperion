//! Fields over a stretch of the planet, written as plain numbers for the
//! drawing script: a line of names and sizes, then 32-bit floats, one field
//! after another.
use super::{
    ground::{length, Ground},
    mote,
    share::{on_level, usual},
    site::{direction, find},
    species::{Site, Species},
    water::Soil,
};
use std::{fs, io, path::Path};

type Up = [f64; 3];

/// A stretch between two latitudes and two longitudes, degrees.
pub struct Window {
    pub south: f64,
    pub north: f64,
    pub west: f64,
    pub east: f64,
}

/// How finely to look, and whether slope and rock count.
pub struct Detail {
    pub wide: usize,
    pub high: usize,
    pub level: u32,
    pub soil: bool,
}

const FIELDS: [&str; 11] = [
    "height", "relief", "sand", "white", "mean", "coldest", "warmest", "rain", "season", "water",
    "cover",
];

fn row(ground: &mut Ground, species: &[Species], up: Up, detail: &Detail) -> Vec<f32> {
    let here = find(ground, up, detail.level);
    let climate = here.place.climate();
    let (site, shares) = if detail.soil {
        let around = ground.surface(up, detail.level - 3).height;
        let soil = here.soil(up, around, climate.sun);
        let site = Site::new(&climate, climate.year().water(soil), soil);
        let shares = usual(species, &site);
        (site, shares)
    } else {
        on_level(species, &climate, Soil::LEVEL.nutrients)
    };
    let place = here.place;
    let mut out = vec![
        place.high,
        place.relief,
        place.sand(),
        mote::snow(place.sine, place.high),
        climate.mean(),
        climate.coldest(),
        climate.warmest(),
        climate.rainfall(),
        climate.season().0,
        site.water.supply,
        shares.cover,
    ];
    out.extend(shares.part);
    out
}

/// `work` over the points on four threads, each with a ground of its own.
pub fn spread<P: Copy + Sync, T: Send>(
    points: &[P],
    work: impl Fn(&mut Ground, P) -> T + Sync,
) -> Vec<T> {
    let each = points.len().div_ceil(4).max(1);
    let one = |part: &[P]| {
        let mut ground = Ground::default();
        part.iter()
            .map(|point| work(&mut ground, *point))
            .collect::<Vec<_>>()
    };
    std::thread::scope(|scope| {
        let parts: Vec<_> = points
            .chunks(each)
            .map(|part| scope.spawn(|| one(part)))
            .collect();
        parts
            .into_iter()
            .flat_map(|p| p.join().expect("a worker"))
            .collect()
    })
}

pub fn write(path: &Path, species: &[Species], points: &[Up], detail: &Detail) -> io::Result<()> {
    let rows = spread(points, |ground, up| row(ground, species, up, detail));
    let names: Vec<&str> = FIELDS
        .into_iter()
        .chain(species.iter().map(|s| s.name.as_str()))
        .collect();
    let mut out = format!("{} {} {}\n", detail.wide, detail.high, names.join(",")).into_bytes();
    for field in 0..names.len() {
        rows.iter().for_each(|r| out.extend(r[field].to_le_bytes()));
    }
    fs::write(path, out)
}

/// The points of a map in reading order, north to south and west to east.
pub fn over(window: &Window, wide: usize, high: usize) -> Vec<Up> {
    let between = |a: f64, b: f64, k: usize, n: usize| a + (b - a) * (k as f64 + 0.5) / n as f64;
    (0..wide * high)
        .map(|i| {
            direction(
                between(window.north, window.south, i / wide, high),
                between(window.west, window.east, i % wide, wide),
            )
        })
        .collect()
}

/// Points along the straight way between two places.
pub fn along(from: [f64; 2], to: [f64; 2], count: usize) -> Vec<Up> {
    let (a, b) = (direction(from[0], from[1]), direction(to[0], to[1]));
    (0..count)
        .map(|k| {
            let t = k as f64 / (count - 1) as f64;
            let p = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
            let size = length(p);
            p.map(|v| v / size)
        })
        .collect()
}
