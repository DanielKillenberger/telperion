//! The wood a crown's twigs grow among. A shoot that meets a limb of its own
//! tree ends at its bark: its bud cannot grow into wood.
use super::rng::{add, dot, norm, scale, sub, V3};
use super::twigs::{to_zup, Joint};
use crate::memory;
use crate::tree::Tree;
use crate::Result;
use std::collections::HashMap;

/// The width of a cell, in metres: about an internode's length.
const CELL: f64 = 0.25;

/// How many times as thick as a shoot the wood is that ends it. Thinner wood
/// gives way.
const STOUTER: f64 = 2.0;

/// How far from its foot a shoot may come out of the wood it began in, in
/// radii of that wood.
const BURIED: f64 = 3.0;

/// One straight length of limb.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rod {
    pub from: V3,
    pub to: V3,
    pub radius: f64,
    /// The keys of the joints it runs between.
    pub on: u32,
    pub key: u32,
}

impl Rod {
    /// The share of the way from `p` by `way` at which it was last in this wood,
    /// where it comes into it at all.
    fn crossed(&self, p: V3, way: V3) -> Option<f64> {
        let axis = sub(self.to, self.from);
        let long = dot(axis, axis);
        if long <= 0.0 {
            return None;
        }
        let from = sub(p, self.from);
        // Along the axis, in shares of it, and across.
        let (at, by) = (dot(from, axis) / long, dot(way, axis) / long);
        let (off, side) = (sub(from, scale(axis, at)), sub(way, scale(axis, by)));
        let (a, b) = (dot(side, side), dot(off, side));
        let c = dot(off, off) - self.radius * self.radius;
        let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
        let mut within = |from: f64, to: f64| {
            (enter, leave) = (enter.max(from), leave.min(to));
        };
        if a > 1e-18 {
            let root = b * b - a * c;
            if root <= 0.0 {
                return None;
            }
            let root = root.sqrt();
            within((-b - root) / a, (-b + root) / a);
        } else if c >= 0.0 {
            return None;
        }
        if by.abs() > 1e-12 {
            let (foot, top) = (-at / by, (1.0 - at) / by);
            within(foot.min(top), foot.max(top));
        } else if !(0.0..=1.0).contains(&at) {
            return None;
        }
        (enter < leave).then_some(leave)
    }

    /// Where `p` stands along it, as a share, and whether it is no further
    /// from its line than its bark.
    fn beside(&self, p: V3) -> (f64, bool) {
        let axis = sub(self.to, self.from);
        let at = dot(sub(p, self.from), axis) / dot(axis, axis);
        let off = sub(sub(p, self.from), scale(axis, at));
        (at, dot(off, off) < self.radius * self.radius)
    }

    fn lines(&self, p: V3) -> bool {
        self.beside(p).1
    }

    fn holds(&self, p: V3) -> bool {
        let (at, within) = self.beside(p);
        within && (0.0..=1.0).contains(&at)
    }
}

/// The limbs of a crown, sorted by where they stand.
#[derive(Default)]
pub(super) struct Bark {
    rods: Vec<Rod>,
    /// Where each bucket begins in `held`, and the rods they hold.
    starts: Vec<u32>,
    held: Vec<u32>,
}

/// The limbs `tree` is drawn with.
pub(super) fn rods(tree: &Tree) -> Result<Vec<Rod>> {
    let mut out = Vec::new();
    memory::reserve(&mut out, tree.nodes.len(), "twig layer")?;
    out.extend(
        tree.nodes
            .iter()
            .zip(&tree.keys)
            .filter_map(|(node, &key)| {
                let on = node.parent? as usize;
                Some(Rod {
                    from: to_zup(tree.nodes[on].position),
                    to: to_zup(node.position),
                    radius: node.radius.max(node.start_radius),
                    on: tree.keys[on],
                    key,
                })
            }),
    );
    Ok(out)
}

/// The limbs that `stood` before a cut left `tree`, as thick as they were and
/// where they would stand now: what is gone goes with the wood it stood on.
pub(super) fn whole(tree: &Tree, stood: &[Rod]) -> Vec<Rod> {
    let joints = tree.nodes.iter().zip(&tree.keys).filter(|(n, _)| !n.cut);
    let joints = joints.map(|(n, &key)| (key, to_zup(n.position)));
    let now: HashMap<u32, V3> = joints.collect();
    let mut moved = HashMap::with_capacity(stood.len());
    let place = |rod: &Rod| {
        let foot = || now.get(&rod.on).map(|&at| sub(at, rod.from));
        let on = moved.get(&rod.on).copied().or_else(foot);
        let on = on.unwrap_or([0.0; 3]);
        let by = now.get(&rod.key).map_or(on, |&at| sub(at, rod.to));
        moved.insert(rod.key, by);
        Rod {
            from: add(rod.from, on),
            to: add(rod.to, by),
            ..*rod
        }
    };
    stood.iter().map(place).collect()
}

/// The cells the box round `a` and `b`, wider by `r`, lies in.
fn cells(a: V3, b: V3, r: f64) -> impl Iterator<Item = [i64; 3]> {
    let [x, y, z] = [0, 1, 2].map(|k| {
        let low = ((a[k].min(b[k]) - r) / CELL).floor() as i64;
        low..=((a[k].max(b[k]) + r) / CELL).floor() as i64
    });
    x.flat_map(move |x| {
        let z = z.clone();
        y.clone()
            .flat_map(move |y| z.clone().map(move |z| [x, y, z]))
    })
}

impl Bark {
    pub(super) fn new(rods: Vec<Rod>) -> Result<Self> {
        let buckets = (2 * rods.len()).next_power_of_two();
        let mut starts = Vec::new();
        memory::reserve(&mut starts, buckets + 1, "twig layer")?;
        starts.resize(buckets + 1, 0);
        let mut out = Self {
            rods,
            starts,
            held: Vec::new(),
        };
        for rod in out.rods.iter() {
            for cell in cells(rod.from, rod.to, rod.radius) {
                out.starts[bucket(cell, buckets)] += 1;
            }
        }
        let mut all = 0;
        for start in &mut out.starts {
            all += *start;
            *start = all;
        }
        memory::reserve(&mut out.held, all as usize, "twig layer")?;
        out.held.resize(all as usize, 0);
        for (i, rod) in out.rods.iter().enumerate() {
            for cell in cells(rod.from, rod.to, rod.radius) {
                let start = &mut out.starts[bucket(cell, buckets)];
                *start -= 1;
                out.held[*start as usize] = i as u32;
            }
        }
        Ok(out)
    }

    /// Ends the shoot laid through `chain`, which comes out of its bearer at
    /// joint `out`, at the last joint before it meets wood much thicker than
    /// itself; nothing is left of one that has none. How much of its leaf that
    /// leaves it, as a share. `at` is where a place of the chain is drawn.
    pub(super) fn end(&self, chain: &mut Vec<Joint>, out: usize, at: impl Fn(V3) -> V3) -> f64 {
        let borne = |chain: &[Joint]| chain.iter().map(|joint| joint.bears).sum::<f64>();
        let whole = borne(chain);
        let (foot, born) = (at(chain[0].at), at(chain[out].at));
        for j in 1..chain.len() {
            let (p, to) = (at(chain[j - 1].at), at(chain[j].at));
            let way = sub(to, p);
            let mut hidden = 0.0_f64;
            let stops = self.near(p, to).any(|rod| {
                let Some(leave) = rod.crossed(p, way) else {
                    return false;
                };
                if rod.radius <= STOUTER * chain[j].radius {
                    return false;
                }
                // Its bearer runs through its foot, and hides its collar.
                if j <= out {
                    return !rod.lines(foot);
                }
                // It leaves the wood it began in near its foot, or never.
                hidden = hidden.max(leave);
                let end = add(p, scale(way, leave));
                !rod.holds(born) || leave == 1.0 || norm(sub(end, foot)) > BURIED * rod.radius
            });
            if stops {
                chain.truncate(if j <= out + 1 { 0 } else { j });
                break;
            }
            if j == out + 1 && hidden > 0.0 {
                // Thicker wood than its limb's own hides more of it, bare.
                let end = chain[j].at;
                let collar = &mut chain[out].at;
                *collar = add(*collar, scale(sub(end, *collar), hidden));
                chain[j].bears *= 1.0 - hidden;
            }
        }
        if whole > 0.0 {
            borne(chain) / whole
        } else {
            1.0
        }
    }

    /// The limbs in the cells the way from `a` to `b` may cross, some twice.
    fn near(&self, a: V3, b: V3) -> impl Iterator<Item = &Rod> {
        let buckets = self.starts.len().saturating_sub(1);
        let cells = cells(a, b, 0.0).filter(move |_| buckets > 0);
        let held = cells.flat_map(move |cell| {
            let at = bucket(cell, buckets);
            &self.held[self.starts[at] as usize..self.starts[at + 1] as usize]
        });
        held.map(|&i| &self.rods[i as usize])
    }
}

fn bucket(cell: [i64; 3], buckets: usize) -> usize {
    let mixed = cell.iter().fold(0u64, |h, &c| {
        (h ^ c as u64)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .rotate_left(29)
    });
    (mixed ^ (mixed >> 32)) as usize & (buckets - 1)
}
