//! Growth sidecar. The grower owns birth dates, the sweep owns vertex order.
//! A run can continue from old wood into the flush, but never back again.
use crate::{
    foliage::Instances,
    math::Vec3,
    pipeline::grow::rng::{key_mix, unit_f64},
    surface::Curve,
    tree::Tree,
};

#[derive(Default)]
pub struct GrowthMetadata {
    pub leaf_keys: Vec<u64>,
    pub leaf_bud_origins: Vec<[f32; 3]>,
    pub leaf_is_new_flush: Vec<u8>,
    pub leaf_emergence_order: Vec<f32>,
    /// Whether each node is of this year's wood: none of a twig, which is as new
    /// as what bears it.
    pub(crate) new_nodes: Vec<Option<bool>>,
    shoots: Vec<Option<Shoot>>,
}

#[derive(Clone, Copy)]
struct Shoot {
    bud: [f32; 3],
    // Last old ring, in the surface's distance coordinate.
    after: f32,
}

fn last_old_ring(along: f64, along_max: f64) -> f32 {
    use super::surface::encode::{coord, uncoord};
    let packed = uncoord(coord(along, 0., along_max), along_max)[0];
    // Relief uses raw distances and coarse wood decodes quantized ones.
    along.max(packed) as f32
}

fn xyz(p: Vec3) -> [f32; 3] {
    [p.x as f32, p.y as f32, p.z as f32]
}

// The extra chords of a phytomer share its birth date. Realized sprays
// beyond the skeleton inherit the bearer, including chained new laterals.
fn buds(tree: &Tree, new_nodes: &[Option<bool>]) -> Vec<Option<usize>> {
    let mut buds = vec![None; tree.nodes.len()];
    for (i, node) in tree.nodes.iter().enumerate() {
        if let Some(p) = node.parent {
            let parent = p as usize;
            buds[i] = match new_nodes.get(i).copied().flatten() {
                Some(true) => buds[parent].or(Some(parent)),
                Some(false) => None,
                None => buds[parent],
            };
        }
    }
    buds
}

impl GrowthMetadata {
    // Non-carried fronds are emitted in station order before Morton sorting.
    pub(crate) fn extend_keys(tree: &Tree, keys: &mut Vec<u64>, owners: &[u32]) {
        let mut slots = std::collections::HashMap::new();
        for &owner in &owners[keys.len()..] {
            let node = &tree.nodes[owner as usize];
            let key = tree.nodes[node.branch as usize].identity.birth_order();
            let slot = slots.entry(key).or_insert(0);
            keys.push(key_mix(key, 0x4652_4f4e, *slot, 0));
            *slot += 1;
        }
    }

    pub(crate) fn finish(
        &mut self,
        tree: &Tree,
        curve: &Curve,
        runs: &[u32],
        leaves: &Instances,
        owners: &[u32],
        along_max: f64,
    ) {
        let origins = buds(tree, &self.new_nodes);
        self.new_nodes = Vec::new();
        self.shoots.resize(curve.runs.len(), None);
        for (i, &run) in runs.iter().enumerate() {
            let Some(base) = origins[i] else { continue };
            let id = run as usize;
            if self.shoots[id].is_some() {
                continue;
            }
            let p = tree.nodes[base].position;
            let after = if base != 0 && runs[base] == run {
                // The shared ring belongs to the older edge.
                curve
                    .run_points(&curve.runs[id])
                    .iter()
                    .min_by(|a, b| a.centre.distance(p).total_cmp(&b.centre.distance(p)))
                    .map_or(0., |point| last_old_ring(point.along, along_max))
            } else {
                f32::NEG_INFINITY
            };
            self.shoots[id] = Some(Shoot { bud: xyz(p), after });
        }
        self.leaf_keys.truncate(leaves.len());
        let mut distances = Vec::with_capacity(leaves.len());
        let mut longest = vec![0f32; tree.nodes.len()];
        for (&owner, &leaf) in owners.iter().zip(&leaves.leaves) {
            let m = leaves.reference.unpack(leaf);
            let pos = [m[12], m[13], m[14]];
            let base = origins[owner as usize];
            let bud = base.map_or(pos, |i| xyz(tree.nodes[i].position));
            self.leaf_bud_origins.push(bud);
            self.leaf_is_new_flush.push(u8::from(base.is_some()));
            let distance =
                ((pos[0] - bud[0]).powi(2) + (pos[1] - bud[1]).powi(2) + (pos[2] - bud[2]).powi(2))
                    .sqrt();
            if let Some(i) = base {
                longest[i] = longest[i].max(distance);
            }
            distances.push((base, distance));
        }
        for ((base, d), &key) in distances.into_iter().zip(&self.leaf_keys) {
            let jitter = unit_f64(key) as f32;
            self.leaf_emergence_order.push(
                base.filter(|&i| longest[i] > 0.)
                    .map_or(jitter, |i| 0.8 * d / longest[i] + 0.2 * jitter),
            );
        }
    }

    /// Evaluate on final surface vertices, including seam copies and
    /// relief subdivisions. The axial UV is quantized over the whole mesh.
    pub fn collapse_delta(&self, run: u32, along: f32, pos: [f32; 3]) -> [f32; 3] {
        if let Some(Some(s)) = self.shoots.get(run as usize) {
            if along > s.after {
                return std::array::from_fn(|i| s.bud[i] - pos[i]);
            }
        }
        [0.; 3]
    }
}

#[test]
fn growth_transition_new_laterals_and_chained_shoots_share_the_prior_bud() {
    use crate::tree::Node;
    let mut tree = Tree::default();
    for parent in [None, Some(0), Some(1), Some(2), Some(2), Some(4)] {
        let mut node = Node::root();
        node.parent = parent;
        tree.nodes.push(node);
    }
    assert_eq!(
        buds(&tree, &[false, false, true, true, true].map(Some)),
        [None, None, Some(1), Some(1), Some(1), Some(1)]
    );
    let growth = GrowthMetadata {
        shoots: vec![
            None,
            Some(Shoot {
                bud: [0., 1., 0.],
                after: 1.,
            }),
        ],
        ..Default::default()
    };
    for rest in [[-0.2, 1.5, 0.], [0.2, 1.5, 0.]] {
        assert_eq!(growth.collapse_delta(0, 1.5, rest), [0.; 3]);
        assert_eq!(growth.collapse_delta(1, 1., rest), [0.; 3]);
        let shift = growth.collapse_delta(1, 1.5, rest);
        assert_eq!(
            std::array::from_fn::<_, 3, _>(|i| rest[i] + shift[i]),
            [0., 1., 0.]
        );
    }
}

#[test]
fn growth_transition_shared_ring_stays_fixed_on_relief_and_packed_wood() {
    use super::surface::encode::{coord, uncoord};

    // Exercise both directions of rounding on the shared ring.
    for d in [1.00001, 1.00002] {
        let coarse = uncoord(coord(d, 0., 4.), 4.)[0] as f32;
        let growth = GrowthMetadata {
            shoots: vec![Some(Shoot {
                bud: [0., 1., 0.],
                after: last_old_ring(d, 4.),
            })],
            ..Default::default()
        };
        let rest = [0.1, 1., 0.];
        for along in [d as f32, coarse] {
            assert_eq!(growth.collapse_delta(0, along, rest), [0.; 3]);
            assert_eq!(growth.collapse_delta(0, along + 0.01, rest), [-0.1, 0., 0.]);
        }
    }
}
