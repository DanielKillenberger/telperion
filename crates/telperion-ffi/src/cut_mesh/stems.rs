//! A piece that fell, parted into the stems nothing joins any more.
use super::{Cut, Face, Faces, Fell, Hang};
use crate::{
    cut_wood,
    mesh::{Share, TelperionCapsule, TelperionMesh},
    relief::OwnedWoodBuffers,
    wood_levels::WoodLevel,
};
use rayon::prelude::*;
use telperion_core::{
    colliders::Fit,
    surface::{Bulk, Curve, Stems},
    wind::LooseTwig,
};

impl Cut {
    /// The stems of a piece of this cut, or nothing where it is no piece, or a
    /// stem already.
    pub(crate) fn stems(&self, curve: &Curve) -> Option<Stems> {
        let fell = self.fell.as_ref()?;
        Some(curve.stems(&fell.parting, &fell.stood))
    }
}

/// The meshes of the first `own` of the `stems` of `piece`, in their order,
/// and one of all the others, where there are any. In that each stem is a limb.
pub(crate) fn part(piece: &TelperionMesh, stems: &Stems, own: usize) -> Option<Vec<TelperionMesh>> {
    let cut = piece.cut.as_deref()?;
    let fell = cut.fell.as_ref()?;
    let all = stems.bulk.len();
    let count = all.min(own + 1);
    let of = |run: u32| stems.of[run as usize];
    let group = |run: u32| of(run).min(own as u32);
    let stem = |run: usize, along: f64| {
        let falls = of(run as u32) != Stems::NONE && along > fell.parting.kept[run];
        falls.then(|| of(run as u32))
    };
    let woods = [(&piece.wood, 0.0)].into_iter();
    let woods = woods.chain(piece.wood_levels.iter().map(|l| (&l.wood, l.error_m)));
    let woods: Vec<_> = woods.collect();
    let (mut woods, [mut leaves, mut organs]) = rayon::join(
        || {
            let parted = woods.par_iter().map(|&(wood, error_m)| {
                let parts = cut_wood::sorted(wood, group, count).into_iter();
                parts.map(move |wood| WoodLevel { error_m, wood })
            });
            parted.collect::<Vec<_>>()
        },
        || Hang::of(&piece.curve, &fell.run_to_limb, stem).shared(piece, all),
    );
    let mut capsules = fell.capsules(&piece.capsules, group, count);
    let meshes = (0..count).map(|k| {
        let loose = k == own;
        let mut levels: Vec<_> = woods.iter_mut().filter_map(Iterator::next).collect();
        let mut faces: Vec<_> = cut
            .faces
            .iter()
            .filter(|f| group(f.run) == k as u32)
            .cloned()
            .collect();
        if loose {
            levels
                .iter_mut()
                .for_each(|level| renumber(&mut level.wood, |run| of(run) - own as u32));
            faces
                .iter_mut()
                .for_each(|face| face.limb = of(face.run) - own as u32);
        }
        let mut levels = levels.into_iter();
        let wood = levels.next()?.wood;
        let levels: Vec<_> = levels.collect();
        let last = if loose { all } else { k + 1 };
        let bulk = stems.bulk[k..last]
            .iter()
            .fold(Bulk::default(), |sum, &b| sum.with(b));
        let mut own_cut = cut.stem(fell, &wood.limb_ids, faces, 1 + levels.len(), bulk, |run| {
            group(run) == k as u32
        });
        if loose {
            own_cut.loose = twigs(&piece.curve, fell, stems, own);
        }
        let (leaf_limbs, leaves) = gathered(&mut leaves[k..last]);
        let (organ_limbs, organs) = gathered(&mut organs[k..last]);
        let mut mesh = piece.sharing(Share {
            wood,
            levels,
            leaves,
            organs,
            // One is as good as none to a twig that engines move by its limb.
            capsules: if loose {
                Vec::new()
            } else {
                std::mem::take(&mut capsules[k])
            },
            cut: own_cut,
        });
        if loose {
            mesh.stalks.limb_ids.clone_from(&organ_limbs);
            let hang = leaf_limbs.into_iter().chain(organ_limbs);
            for (item, limb) in mesh.foliage_instances.iter_mut().zip(hang) {
                item.limb_id = limb;
            }
        }
        Some(mesh)
    });
    meshes.collect()
}

/// The rows of all of `stems` in one, and of each the stem it is of.
fn gathered(stems: &mut [Vec<u32>]) -> (Vec<u32>, Vec<u32>) {
    let rows = stems.iter().enumerate();
    let limbs = rows
        .flat_map(|(k, rows)| rows.iter().map(move |_| k as u32))
        .collect();
    (limbs, stems.iter_mut().flat_map(std::mem::take).collect())
}

impl Cut {
    /// What the cut did to the stem that has the runs `own`.
    fn stem(
        &self,
        fell: &Fell,
        limb_ids: &[u32],
        faces: Vec<Face>,
        levels: usize,
        bulk: Bulk,
        own: impl Fn(u32) -> bool,
    ) -> Self {
        let ends = fell.parting.ends.iter().filter(|end| own(end.run));
        let roots = ends.map(|end| (fell.run_to_limb[end.run as usize], end.centre));
        Self {
            kept: Vec::new(),
            limbs: limbs(limb_ids),
            roots: roots.collect(),
            levels: (0..levels).map(|level| Faces::of(&faces, level)).collect(),
            faces,
            table: self.table.clone(),
            bulk,
            fell: None,
            fine: None,
            loose: Vec::new(),
        }
    }
}

/// Gives each run's wood the `limb` it moves by.
fn renumber(wood: &mut OwnedWoodBuffers, limb: impl Fn(u32) -> u32) {
    let stops = wood.runs.iter().skip(1).map(|run| run[1] as usize);
    let stops = stops.chain([wood.indices.len()]);
    for (&[run, first], stop) in wood.runs.iter().zip(stops) {
        for &v in &wood.indices[first as usize..stop] {
            wood.limb_ids[v as usize] = limb(run);
        }
    }
}

/// The stems from `own` on as they fall.
fn twigs(curve: &Curve, fell: &Fell, stems: &Stems, own: usize) -> Vec<LooseTwig> {
    let light = stems.end.iter().zip(&stems.bulk).skip(own);
    let twigs = light.map(|(&end, bulk)| {
        let end = &fell.parting.ends[end as usize];
        LooseTwig {
            ends: [(fell.run_to_limb[end.run as usize], end.centre); 2],
            centre: bulk.centre(),
            wood: Vec::new(),
        }
    });
    let mut twigs: Vec<_> = twigs.collect();
    let twig = |run: u32| (stems.of[run as usize] as usize).checked_sub(own);
    for end in &fell.parting.ends {
        if let Some(twig) = twig(end.run).and_then(|k| twigs.get_mut(k)) {
            twig.wood.push((end.centre, end.radius));
        }
    }
    for (k, run) in curve.runs.iter().enumerate() {
        if let Some(twig) = twig(k as u32).and_then(|k| twigs.get_mut(k)) {
            let stood = fell.stood.get(k).copied().unwrap_or(f64::INFINITY);
            let falls = curve.run_points(run).iter();
            let falls = falls.filter(|p| p.along > fell.parting.kept[k] && p.along <= stood);
            for p in falls {
                let [foot, tip] = twig.ends.map(|(_, end)| end);
                if p.centre.distance(foot) > tip.distance(foot) {
                    twig.ends[1] = (fell.run_to_limb[k], p.centre);
                }
                twig.wood.push((p.centre, p.radius));
            }
        }
    }
    twigs
}

/// Each limb once that a wood has.
pub(super) fn limbs(limb_ids: &[u32]) -> Vec<u32> {
    let mut out = limb_ids.to_vec();
    out.sort_unstable();
    out.dedup();
    out
}

/// The thinnest wood a stem is given capsules of, in metres.
pub(super) const FINEST: f64 = 0.005;

impl Fell {
    /// The capsules of each group of stems. The piece's `own` reach down to wood of
    /// 3 cm on its boughs' boughs, which of a thin bough is only its foot, and
    /// what falls has to lie on its whole length. So where a third of the foot
    /// is thinner these reach down to that, and count the boughs from there.
    pub(super) fn capsules(
        &self,
        own: &[TelperionCapsule],
        group: impl Fn(u32) -> u32,
        count: usize,
    ) -> Vec<Vec<TelperionCapsule>> {
        let tree = Fit::default();
        let mut feet = vec![(0.0f64, 0u32); count];
        for (end, &order) in self.parting.ends.iter().zip(&self.order) {
            let foot = &mut feet[group(end.run) as usize];
            if end.radius > foot.0 {
                *foot = (end.radius, order);
            }
        }
        let thinnest = |k: u32| feet[k as usize].0 / 3.0;
        let mut out = vec![Vec::new(); count];
        shared(own, &mut out, |c| {
            let k = group(c.run_id);
            (k, thinnest(k) >= tree.min_radius)
        });
        shared(&self.fine, &mut out, |c| {
            let k = group(c.run_id);
            let thick = f64::from(c.radius) >= thinnest(k).max(FINEST);
            let near = c.order <= feet[k as usize].1 + tree.max_order;
            (k, thinnest(k) < tree.min_radius && thick && near)
        });
        out
    }
}

/// Adds each capsule to the group `takes` tells, if it takes it at all. One
/// whose parent is another group's has none, and one whose parent is left out
/// has that one's.
fn shared(
    all: &[TelperionCapsule],
    out: &mut [Vec<TelperionCapsule>],
    takes: impl Fn(&TelperionCapsule) -> (u32, bool),
) {
    let mut at: Vec<Option<(u32, u32)>> = Vec::with_capacity(all.len());
    for capsule in all {
        let (k, takes) = takes(capsule);
        let parent = at.get(capsule.parent_capsule as usize).copied().flatten();
        let parent = parent.filter(|parent| parent.0 == k);
        if !takes {
            at.push(parent);
            continue;
        }
        let own = &mut out[k as usize];
        at.push(Some((k, own.len() as u32)));
        own.push(TelperionCapsule {
            parent_capsule: parent.map_or(u32::MAX, |parent| parent.1),
            ..*capsule
        });
    }
}
