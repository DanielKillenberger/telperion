//! How tall and wide Telperion's own trees are at each age: grown once by
//! `belong sizes`, kept in `sizes.csv`, read between the ages it holds.
use super::{mote::mix, species::Species};
use telperion_core::{
    pipeline::{self, Request},
    presets::Preset,
};

const TABLE: &str = include_str!("sizes.csv");
/// Ages grown, years. An older tree is taken to be as large as the last.
const AGES: [f64; 6] = [5.0, 10.0, 20.0, 40.0, 60.0, 80.0];
const SECTORS: usize = 16;

/// For each species, its age, height and crown radius in rising age.
pub struct Sizes(Vec<Vec<[f32; 3]>>);

impl Sizes {
    pub fn new(species: &[Species]) -> Self {
        let rows = |s: &Species| {
            let own = TABLE.lines().filter_map(|l| {
                let (name, rest) = l.split_once(',')?;
                let mut cells = rest.split(',').map(|c| c.parse().ok());
                (name == s.preset).then(|| [0; 3].map(|_| cells.next().flatten().expect("a size")))
            });
            own.collect()
        };
        Self(species.iter().map(rows).collect())
    }

    /// Height and crown radius, metres.
    pub fn at(&self, species: usize, age: f32) -> (f32, f32) {
        let mut before = [0.0; 3];
        for &next in &self.0[species] {
            if age <= next[0] {
                let t = (age - before[0]) / (next[0] - before[0]);
                return (mix(before[1], next[1], t), mix(before[2], next[2], t));
            }
            before = next;
        }
        (before[1], before[2])
    }
}

/// Height, and the mean over sixteen directions of how far the crown reaches.
fn measured(preset: &str, age: f64) -> (f64, f64) {
    let mut family = Preset::from_id(preset).expect("a preset").parameters();
    family.age = age;
    let built = pipeline::build(&family, Request::default()).expect("a tree");
    let nodes = &built.skeleton.tree.nodes;
    let foot = nodes[0].position;
    let mut reach = [0.0_f64; SECTORS];
    let mut top = 0.0_f64;
    for node in nodes {
        let (x, z) = (node.position.x - foot.x, node.position.z - foot.z);
        let turn = z.atan2(x) / std::f64::consts::TAU + 0.5;
        let sector = ((turn * SECTORS as f64) as usize).min(SECTORS - 1);
        reach[sector] = reach[sector].max(x.hypot(z));
        top = top.max(node.position.y - foot.y);
    }
    (top, reach.iter().sum::<f64>() / SECTORS as f64)
}

/// The table, grown anew.
pub fn grown(species: &[Species]) -> String {
    let mut out = String::from("preset,age,height m,crown radius m\n");
    for s in species.iter().filter(|s| s.sown) {
        for age in AGES {
            let begun = std::time::Instant::now();
            let (tall, crown) = measured(&s.preset, age);
            eprintln!(
                "{} {age}: {tall:.1} {crown:.1} in {:.1?}",
                s.preset,
                begun.elapsed()
            );
            out += &format!("{},{age},{tall:.2},{crown:.2}\n", s.preset);
        }
    }
    out
}
