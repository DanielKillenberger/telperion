//! Which part of a cut tree each leaf and flower goes with. All they know is
//! the limb they sway on, which a cut may go through, and where they are.
use crate::mesh::TelperionMesh;
use telperion_core::{math::Vec3, surface::Curve};

/// Which part what hangs on a limb goes with.
enum Way {
    /// All of the limb's wood is of one part.
    Whole(u32),
    /// By the nearest place on its wood: its pieces from the lowest up, and
    /// half the height of the tallest.
    Parted(Vec<Piece>, f64),
}

/// The wood from one point of a run to the next.
struct Piece {
    run: usize,
    ends: [Vec3; 2],
    along: [f64; 2],
    /// The part of each end, if it is of any.
    parts: [Option<u32>; 2],
}

impl Piece {
    fn middle(&self) -> f64 {
        0.5 * (self.ends[0].y + self.ends[1].y)
    }

    /// The share of its length at which it is nearest to `at`, and how far off
    /// that is, squared.
    fn foot(&self, at: Vec3) -> (f64, f64) {
        let [a, b] = self.ends;
        let way = b - a;
        let share = (at - a).dot(way) / way.dot(way).max(f64::MIN_POSITIVE);
        let share = share.clamp(0.0, 1.0);
        let off = a + way * share - at;
        (share, off.dot(off))
    }
}

/// The way of every limb, by what tells the part of its wood.
pub(super) struct Hang<P>(Vec<Way>, P);

impl<P: Fn(usize, f64) -> Option<u32>> Hang<P> {
    /// `part` tells of which part a run is some way along it, if of any. What
    /// hangs on a limb without a part goes with the first.
    pub fn of(curve: &Curve, run_to_limb: &[u32], part: P) -> Self {
        let limbs = run_to_limb.iter().max().map_or(0, |&l| l as usize + 1);
        let mut runs = vec![Vec::new(); limbs];
        for (run, &limb) in run_to_limb.iter().enumerate() {
            runs[limb as usize].push(run);
        }
        let way = |runs: Vec<usize>| {
            let mut pieces = Vec::new();
            for run in runs {
                let own = curve.run_points(&curve.runs[run]);
                pieces.extend(own.windows(2).map(|p| Piece {
                    run,
                    ends: [p[0].centre, p[1].centre],
                    along: [p[0].along, p[1].along],
                    parts: [part(run, p[0].along), part(run, p[1].along)],
                }));
            }
            pieces.retain(|piece| piece.parts != [None; 2]);
            let first = pieces.iter().flat_map(|p| p.parts).flatten().next();
            let whole = |part: Option<u32>| part.is_none() || part == first;
            if pieces.iter().flat_map(|p| p.parts).all(whole) {
                return Way::Whole(first.unwrap_or(0));
            }
            pieces.sort_by(|a, b| a.middle().total_cmp(&b.middle()));
            let tall = pieces.iter().map(|p| (p.ends[1].y - p.ends[0].y).abs());
            let half = 0.5 * tall.fold(0.0, f64::max);
            Way::Parted(pieces, half)
        };
        Self(runs.into_iter().map(way).collect(), part)
    }

    /// The part that what hangs on `limb` at `at` goes with.
    fn takes(&self, limb: u32, at: Vec3) -> u32 {
        let (pieces, half) = match &self.0[limb as usize] {
            Way::Whole(part) => return *part,
            Way::Parted(pieces, half) => (pieces, half),
        };
        // Up and down from its own height until no nearer one can come.
        let (below, above) = pieces.split_at(pieces.partition_point(|p| p.middle() < at.y));
        let mut nearest = (f64::INFINITY, 0, 0.0, None);
        let mut search = |pieces: &mut dyn Iterator<Item = &Piece>| {
            for piece in pieces {
                if ((piece.middle() - at.y).abs() - half).max(0.0).powi(2) > nearest.0 {
                    break;
                }
                let (share, away) = piece.foot(at);
                if away < nearest.0 {
                    let along = piece.along[0] + (piece.along[1] - piece.along[0]) * share;
                    let end = piece.parts[0].or(piece.parts[1]);
                    nearest = (away, piece.run, along, end);
                }
            }
        };
        search(&mut below.iter().rev());
        search(&mut above.iter());
        let (_, run, along, end) = nearest;
        (self.1)(run, along).or(end).unwrap_or(0)
    }

    /// The leaves and the flowers of `mesh` that go with each of so many parts.
    pub fn shared(&self, mesh: &TelperionMesh, parts: usize) -> [Vec<Vec<u32>>; 2] {
        let leaves = mesh.foliage_instances[..mesh.leaf_count as usize].iter();
        let leaves = leaves.map(|leaf| {
            let [x, y, z] = [12, 13, 14].map(|c| f64::from(leaf.transform[c]));
            self.takes(leaf.limb_id, Vec3::new(x, y, z))
        });
        let seats = mesh.stalks.seats.iter().zip(&mesh.stalks.limb_ids);
        let flowers = seats.map(|(seat, &limb)| {
            let [x, y, z] = [0, 1, 2].map(|c| f64::from(seat[c]));
            self.takes(limb, Vec3::new(x, y, z))
        });
        [sorted(leaves, parts), sorted(flowers, parts)]
    }
}

/// Which of them go with each part.
fn sorted(parts: impl Iterator<Item = u32>, count: usize) -> Vec<Vec<u32>> {
    let mut out = vec![Vec::new(); count];
    for (k, part) in parts.enumerate() {
        out[part as usize].push(k as u32);
    }
    out
}
