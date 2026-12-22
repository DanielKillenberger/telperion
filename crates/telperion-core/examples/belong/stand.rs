//! The trees that stand on a piece of ground, one by one. Everything about a
//! tree follows from its place: any stretch asked about gives the same trees
//! where it overlaps another, and nothing is stored.
use super::{
    ground::{cell_size, length, Ground, FINEST},
    maps::spread,
    mote::{corner_hash, hash, unit, RADIUS, STEP},
    openings::{self, Opening},
    share::Forest,
    site::{dot, find, level_axes},
    sizes::Sizes,
    species::{Site, Species},
};

type Up = [f64; 3];

/// Seeds fall in cubes this wide, metres, `SEEDS` to a cube: with the shell
/// below, one for every 2.7 square metres of ground.
const CUBE: f64 = 4.0;
const SEEDS: u32 = 12;
/// A seed counts when it lies this near the ground, metres up or down.
const SHELL: f64 = 1.0;
/// Part of the ground that round crowns cover when no more fit between them.
const PACKED: f32 = 0.55;
/// Thinner woods than this keep the room of one this thin, and lose trees by chance.
const THINNEST: f32 = 0.05;
/// Trees beyond the edge are worked out this far, metres, so that the edge
/// changes nothing inside it.
const MARGIN: f64 = 80.0;

#[derive(Clone, Debug)]
pub struct Tree {
    /// Whole steps of 1/256 m from the middle of the world: mote's own way.
    pub at: [i32; 3],
    /// Metres east and north of the middle of the stretch.
    pub east: f64,
    pub north: f64,
    /// Metres above the round world.
    pub ground: f64,
    /// Place in the table of species.
    pub species: usize,
    pub seed: u32,
    /// Years.
    pub age: f32,
    /// Years since the first tree took this place.
    since: f32,
    /// Metres, from Telperion's own trees of that age.
    pub tall: f32,
    pub crown: f32,
    /// How well the place suits it, 0 to 1.
    pub thrives: f32,
    /// Radius of the ground it keeps for itself.
    room: f32,
    /// False where a thin wood leaves that ground empty.
    stands: bool,
}

/// A square of ground, `wide` metres a side, around the direction `up`.
pub struct Square {
    pub up: Up,
    pub wide: f64,
}

fn hashed(seed: u32, k: u32) -> u32 {
    hash(seed ^ hash(k.wrapping_add(0x9e37_79b9)))
}

/// The seeds of one cube of the world, as places in metres.
fn seeds(cube: [i32; 3]) -> impl Iterator<Item = (u32, [f64; 3])> {
    let own = corner_hash(cube, 7001);
    (0..SEEDS).map(move |k| {
        let seed = hashed(own, k);
        let inside = |a: u32| f64::from(unit(hashed(seed, a)));
        let at = [0, 1, 2].map(|a| (f64::from(cube[a]) + inside(a as u32)) * CUBE);
        (seed, at)
    })
}

/// What a spot of ground is, before any seed falls on it.
pub struct Spot<'a> {
    pub site: Site,
    pub forest: Forest<'a>,
    pub opening: Opening,
    /// Metres from the middle of the world, and above the round world.
    place: [f64; 3],
    high: f64,
}

pub fn spot<'a>(ground: &mut Ground, species: &'a [Species], up: Up) -> Spot<'a> {
    let here = find(ground, up, FINEST);
    let high = here.surface.height;
    let place = up.map(|v| v * (RADIUS + high));
    let climate = here.place.climate();
    let around = ground.surface(up, FINEST - 3).height;
    let soil = here.soil(up, around, climate.sun);
    let site = Site::new(&climate, climate.year().water(soil), soil);
    Spot {
        forest: Forest::new(species, &site),
        opening: openings::last(place),
        site,
        place,
        high,
    }
}

/// What grew from one seed, before others take its room.
fn grown(
    ground: &mut Ground,
    species: &[Species],
    sizes: &Sizes,
    seed: u32,
    up: Up,
) -> Option<Tree> {
    let draw = |k: u32| unit(hashed(seed, k));
    let here = spot(ground, species, up);
    // Seeds take an opening bit by bit, about a tenth of what is left each year.
    let since = here.opening.age + 10.0 * (1.0 - draw(10)).ln();
    if since < 1.0 || here.forest.cover <= 0.0 {
        return None;
    }
    let old = |k: usize| since.min(0.9 * species[k].life);
    // Parts are of the ground covered: a wide crown needs fewer seeds for its part.
    let mut chance = here.forest.at_age(here.opening.age, here.opening.area);
    for (k, c) in chance.iter_mut().enumerate().filter(|(_, c)| **c > 0.0) {
        *c /= sizes.at(k, old(k)).1.powi(2);
    }
    let seeds = chance.iter().sum::<f32>();
    let mut left = draw(11) * seeds;
    let kind = chance.iter().position(|c| {
        left -= c;
        left < 0.0
    })?;
    let (tall, crown) = sizes.at(kind, old(kind));
    Some(Tree {
        at: here.place.map(|v| (v / f64::from(STEP)).round() as i32),
        east: 0.0,
        north: 0.0,
        ground: here.high,
        species: kind,
        seed: hashed(seed, 12),
        age: old(kind),
        since,
        tall,
        crown,
        thrives: species[kind].suits(&here.site),
        // The usual crown of the spot, not its own: else wide crowns seldom find room.
        room: (PACKED / here.forest.cover.max(THINNEST) / seeds).sqrt(),
        stands: draw(13) * THINNEST < here.forest.cover,
    })
}

/// Cubes near the ground in the square: every one the shell can touch.
fn cubes(ground: &mut Ground, square: &Square) -> Vec<[i32; 3]> {
    let [east, north] = level_axes(square.up);
    let half = square.wide / 2.0 + MARGIN;
    let step = cell_size(FINEST);
    let count = (2.0 * half / step).ceil() as i32;
    let mut out = Vec::new();
    for j in 0..=count {
        for i in 0..=count {
            let (e, n) = (f64::from(i) * step - half, f64::from(j) * step - half);
            let p = [0, 1, 2].map(|k| square.up[k] * RADIUS + east[k] * e + north[k] * n);
            let size = length(p);
            let up = p.map(|v| v / size);
            let surface = ground.surface(up, FINEST);
            let foot = up.map(|v| v * (RADIUS + surface.height));
            // A patch of 8 m: its slope says how far the ground rises within it.
            let rise = 1.0 / dot(surface.normal, up).max(0.2);
            let reach = 0.75 * step * rise + SHELL;
            let low = foot.map(|v| ((v - reach) / CUBE).floor() as i32);
            let high = foot.map(|v| ((v + reach) / CUBE).floor() as i32);
            for z in low[2]..=high[2] {
                for y in low[1]..=high[1] {
                    for x in low[0]..=high[0] {
                        out.push([x, y, z]);
                    }
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Lets each tree keep its room: whoever came first stands, those too near go.
fn spaced(mut trees: Vec<Tree>) -> Vec<Tree> {
    trees.sort_by(|a, b| b.since.total_cmp(&a.since).then(b.seed.cmp(&a.seed)));
    const CELL: f64 = 8.0;
    let cell = |t: &Tree| {
        (
            (t.east / CELL).floor() as i32,
            (t.north / CELL).floor() as i32,
        )
    };
    let mut kept: Vec<Tree> = Vec::new();
    let mut near: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    let widest = trees.iter().map(|t| t.room).fold(0.0, f32::max);
    for tree in trees {
        let (x, y) = cell(&tree);
        let reach = (f64::from(tree.room + widest) / CELL).ceil() as i32;
        let free = (y - reach..=y + reach).all(|b| {
            (x - reach..=x + reach).all(|a| {
                near.get(&(a, b)).is_none_or(|all| {
                    all.iter().all(|&k| {
                        let other = &kept[k];
                        let apart = (tree.east - other.east).hypot(tree.north - other.north);
                        apart >= f64::from(tree.room + other.room)
                    })
                })
            })
        });
        if free {
            near.entry((x, y)).or_default().push(kept.len());
            kept.push(tree);
        }
    }
    kept
}

/// Every tree of the square, whoever came first first.
pub fn trees(square: &Square, species: &[Species], sizes: &Sizes) -> Vec<Tree> {
    let [east, north] = level_axes(square.up);
    let half = square.wide / 2.0;
    let across = |p: [f64; 3]| (dot(p, east), dot(p, north));
    let mut ground = Ground::default();
    let falling: Vec<_> = cubes(&mut ground, square)
        .into_iter()
        .flat_map(seeds)
        .filter(|(_, p)| {
            let (e, n) = across(*p);
            e.abs() < half + MARGIN && n.abs() < half + MARGIN
        })
        .collect();
    let found = spread(&falling, |ground, (seed, p)| {
        let high = length(p);
        let up = p.map(|v| v / high);
        let off = high - RADIUS - ground.surface(up, FINEST).height;
        if off.abs() > SHELL {
            return None;
        }
        let mut tree = grown(ground, species, sizes, seed, up)?;
        (tree.east, tree.north) = across(up.map(|v| v * (RADIUS + tree.ground)));
        Some(tree)
    });
    let mut out = spaced(found.into_iter().flatten().collect());
    out.retain(|t| t.stands && t.east.abs() <= half && t.north.abs() <= half);
    out
}

/// The list a renderer reads: a line for each tree.
pub fn listed(trees: &[Tree], species: &[Species]) -> String {
    let mut out = String::from(
        "x,y,z,east m,north m,ground m,preset,seed,age,height m,crown radius m,thrives\n",
    );
    for t in trees {
        let [x, y, z] = t.at;
        out += &format!(
            "{x},{y},{z},{:.2},{:.2},{:.2},{},{},{:.0},{:.1},{:.1},{:.2}\n",
            t.east,
            t.north,
            t.ground,
            species[t.species].preset,
            t.seed,
            t.age,
            t.tall,
            t.crown,
            t.thrives
        );
    }
    out
}
