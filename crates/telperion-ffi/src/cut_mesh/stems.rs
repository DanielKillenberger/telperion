//! A piece that fell, parted into the stems nothing joins any more.
use super::{Cut, Face, Faces, Fell, Hang};
use crate::{
    cut_wood,
    mesh::{Share, TelperionCapsule, TelperionMesh},
    wood_levels::WoodLevel,
};
use rayon::prelude::*;
use telperion_core::surface::{Bulk, Curve, Stems};

/// What each stem takes of a piece.
struct Parts {
    leaves: Vec<Vec<u32>>,
    organs: Vec<Vec<u32>>,
    capsules: Vec<Vec<TelperionCapsule>>,
}

impl Cut {
    /// The stems of a piece of this cut, or nothing where it is no piece, or a
    /// stem already.
    pub(crate) fn stems(&self, curve: &Curve, least_m3: f64) -> Option<Stems> {
        let fell = self.fell.as_ref()?;
        Some(curve.stems(&fell.parting, &fell.stood, least_m3))
    }
}

/// The meshes of the `stems` of `piece`, in their order.
pub(crate) fn part(piece: &TelperionMesh, stems: &Stems) -> Option<Vec<TelperionMesh>> {
    let cut = piece.cut.as_deref()?;
    let fell = cut.fell.as_ref()?;
    let count = stems.bulk.len();
    let of = |run: u32| stems.of[run as usize];
    let stem = |run: usize, along: f64| {
        let falls = of(run as u32) != Stems::NONE && along > fell.parting.kept[run];
        falls.then(|| of(run as u32))
    };
    let sorted = || {
        let hang = Hang::of(&piece.curve, &fell.run_to_limb, stem);
        let [leaves, organs] = hang.shared(piece, count);
        Parts {
            leaves,
            organs,
            capsules: capsules(&piece.capsules, of, count),
        }
    };
    let woods = [(&piece.wood, 0.0)].into_iter();
    let woods = woods.chain(piece.wood_levels.iter().map(|l| (&l.wood, l.error_m)));
    let woods: Vec<_> = woods.collect();
    let (mut woods, parts) = rayon::join(
        || {
            let parted = woods.par_iter().map(|&(wood, error_m)| {
                let parts = cut_wood::sorted(wood, of, count).into_iter();
                parts.map(move |wood| WoodLevel { error_m, wood })
            });
            parted.collect::<Vec<_>>()
        },
        sorted,
    );
    let parts = parts
        .leaves
        .into_iter()
        .zip(parts.organs)
        .zip(parts.capsules);
    let stems = parts.zip(&stems.bulk).enumerate().map(|(k, all)| {
        let (((leaves, organs), capsules), &bulk) = all;
        let mut levels = woods.iter_mut().filter_map(Iterator::next);
        let wood = levels.next()?.wood;
        let levels: Vec<_> = levels.collect();
        let faces = cut.faces.iter().filter(|face| of(face.run) == k as u32);
        let faces: Vec<_> = faces.cloned().collect();
        let cut = cut.stem(fell, &wood.limb_ids, faces, 1 + levels.len(), bulk, |run| {
            of(run) == k as u32
        });
        Some(piece.sharing(Share {
            wood,
            levels,
            leaves,
            organs,
            capsules,
            cut,
        }))
    });
    stems.collect()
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
        }
    }
}

/// Each limb once that a wood has.
pub(super) fn limbs(limb_ids: &[u32]) -> Vec<u32> {
    let mut out = limb_ids.to_vec();
    out.sort_unstable();
    out.dedup();
    out
}

/// The capsules of each stem. One whose parent is another stem's has none.
fn capsules(
    all: &[TelperionCapsule],
    of: impl Fn(u32) -> u32,
    count: usize,
) -> Vec<Vec<TelperionCapsule>> {
    let mut out = vec![Vec::new(); count];
    let mut at: Vec<(u32, u32)> = Vec::with_capacity(all.len());
    for capsule in all {
        let stem = of(capsule.run_id);
        let parent = at.get(capsule.parent_capsule as usize).copied();
        let parent = parent.filter(|parent| parent.0 == stem);
        let own = &mut out[stem as usize];
        at.push((stem, own.len() as u32));
        own.push(TelperionCapsule {
            parent_capsule: parent.map_or(u32::MAX, |parent| parent.1),
            ..*capsule
        });
    }
    out
}
