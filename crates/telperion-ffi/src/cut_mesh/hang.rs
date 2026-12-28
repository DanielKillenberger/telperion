//! Which part of a cut tree each leaf and flower goes with. All they know is
//! the limb they sway on, which a cut may go through, and where they are.
use crate::mesh::TelperionMesh;
use telperion_core::{math::Vec3, surface::Curve};

/// Which part what hangs on a limb goes with.
enum Way {
    /// All of the limb's wood is of one part.
    Whole(u32),
    /// By the wood nearest to it: the places of the limb's points from the
    /// lowest up, and the part of each.
    Parted(Vec<(Vec3, u32)>),
}

/// The way of every limb.
pub(super) struct Hang(Vec<Way>);

impl Hang {
    /// `part` tells of which part a run is some way along it, if of any. What
    /// hangs on a limb without a part goes with the first.
    pub fn of(
        curve: &Curve,
        run_to_limb: &[u32],
        part: impl Fn(usize, f64) -> Option<u32>,
    ) -> Self {
        let limbs = run_to_limb.iter().max().map_or(0, |&l| l as usize + 1);
        let mut runs = vec![Vec::new(); limbs];
        for (run, &limb) in run_to_limb.iter().enumerate() {
            runs[limb as usize].push(run);
        }
        let way = |runs: Vec<usize>| {
            let mut points = Vec::new();
            for run in runs {
                let own = curve.run_points(&curve.runs[run]).iter();
                points.extend(own.filter_map(|p| Some((p.centre, part(run, p.along)?))));
            }
            let first = points.first().map_or(0, |p| p.1);
            if points.iter().all(|p| p.1 == first) {
                return Way::Whole(first);
            }
            points.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
            Way::Parted(points)
        };
        Self(runs.into_iter().map(way).collect())
    }

    /// The part that what hangs on `limb` at `at` goes with.
    fn takes(&self, limb: u32, at: Vec3) -> u32 {
        let points = match &self.0[limb as usize] {
            Way::Whole(part) => return *part,
            Way::Parted(points) => points,
        };
        // Up and down from its own height until no nearer one can come.
        let (below, above) = points.split_at(points.partition_point(|p| p.0.y < at.y));
        let mut nearest = (f64::INFINITY, 0);
        let mut search = |points: &mut dyn Iterator<Item = &(Vec3, u32)>| {
            for &(p, part) in points {
                if (p.y - at.y).powi(2) > nearest.0 {
                    break;
                }
                let away = (p - at).dot(p - at);
                if away < nearest.0 {
                    nearest = (away, part);
                }
            }
        };
        search(&mut below.iter().rev());
        search(&mut above.iter());
        nearest.1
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
