//! The pipeline's stages as tools and tests reach them: a family's grown
//! tree and its expansion, and the CPU steps that make its artifacts,
//! never a stage to chain. `docs/pipeline.md` has the rationale.
use super::{GrowInput, Inputs, Request};
use crate::{
    envelope::Envelope,
    math::Vec3,
    mesh::{self, TreeMesh},
    pipeline::foliage::{
        self,
        prepared::{self, PreparedStations},
        CanopyParams, Element, ElementParams, Reference, TwigPlacement,
    },
    pipeline::surface::{self, Curve, SurfaceMesh},
    presets::Family,
    tree::Tree,
    Error, Result,
};

/// The skeleton stage's artifact and the inputs every later stage reads.
pub struct Grown {
    tree: Tree,
    inputs: Inputs,
}

/// Stage 2: the family read once into its stage inputs, and its skeleton.
pub fn grow(family: &Family) -> Result<Grown> {
    let tree = super::skeleton(GrowInput::of(family)?)?.tree;
    let inputs = Inputs::grown(family, &tree);
    Ok(Grown { tree, inputs })
}

/// Stage 3's tree-free checks, in the order their errors answer: the
/// element and its own check, the twig placement, and the canopy's rows.
fn planned(inputs: &Inputs) -> Result<(Element, TwigPlacement)> {
    let plan = &inputs.plan;
    let element = foliage::build_element(plan.element)?;
    element.validate()?;
    let twig = plan.twig.clone()?;
    foliage::canopy_rows(plan.canopy, Some(twig))?;
    Ok((element, twig))
}

/// A solved tree the caller already holds, read with this family's inputs
/// and the envelope it grew to: the same expansion `grow` leads to, for a
/// tree the caller was handed (its tests' hand-built trees). Growing a
/// tree stays inside the pipeline: nothing outside it converts the engine's
/// structure (fn-198).
pub fn expand(mut tree: Tree, family: &Family) -> Result<Expansion> {
    // Callers can edit the public nodes of a previously grown tree.
    // Its private foliage references must still name real parent edges.
    if family.canopy.branch_rosette == 0. {
        tree.branch_crowns.clear();
    }
    for &(tip, first, _) in &tree.branch_crowns {
        let mut i = tip;
        loop {
            let node = tree.nodes.get(i as usize);
            let Some(parent) = node.and_then(|n| n.parent).filter(|&p| p < i) else {
                return Err(Error::InvalidInput("branch rosette axis"));
            };
            if i == first {
                break;
            }
            i = parent;
        }
    }
    for i in tree.bearing_edges() {
        let parent = tree.nodes.get(i).and_then(|node| node.parent);
        if !parent.is_some_and(|p| (p as usize) < i) {
            return Err(Error::InvalidInput("foliage bearing edge"));
        }
    }
    let inputs = Inputs::grown(family, &tree);
    Grown { tree, inputs }.expansion()
}

/// The leaf element built from its rows, as the plan stage builds it.
pub fn element(params: ElementParams) -> Result<Element> {
    foliage::build_element(params)
}

/// The leaf element the grower itself makes, before the steps between its
/// levels (`foliage/steps.rs`).
#[cfg(test)]
pub(crate) fn own_element(family: &Family) -> Element {
    let Grown { mut tree, inputs } = grow(family).unwrap();
    super::clothe(&mut tree, &inputs, Request::drawn()).unwrap();
    let (raw, _) = planned(&inputs).unwrap();
    super::stage::leaf_element(&tree, &inputs.plan, raw)
        .unwrap()
        .0
}

impl Grown {
    /// Stage 3's descriptors, in the order their errors answer: the leaf
    /// bases hung on the stems, then `planned`'s, then the reach the box
    /// leaves are quantised against is grown by.
    pub fn expansion(self) -> Result<Expansion> {
        let (mut tree, inputs) = (self.tree, self.inputs);
        super::clothe(&mut tree, &inputs, Request::drawn())?;
        let (raw_element, twig) = planned(&inputs)?;
        let (element, axis, _) = super::stage::leaf_element(&tree, &inputs.plan, raw_element)?;
        let reference = Reference::grown(&tree, inputs.plan.reach.clone()?);
        let sheet = inputs.plan.canopy.leaflet_join > 0.;
        Ok(Expansion {
            tree,
            inputs,
            element: super::foliage::complete(element, axis.mates(), sheet),
            twig,
            reference,
        })
    }
}

/// A grown tree prepared for expansion.
pub struct Expansion {
    tree: Tree,
    inputs: Inputs,
    element: Element,
    twig: TwigPlacement,
    reference: Reference,
}

/// The leaf a crown carries on its shoots and the leaf drawn of it, one side
/// of each, in square metres at a scale of one.
#[cfg(feature = "geometry")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeafArea {
    /// What the grower counted, and shaded the crown with: what its leaves
    /// cover.
    pub carried: f64,
    /// Each placement by the leaf that is placed. The smaller blades that
    /// `axillaryFlush` adds beside it are neither counted by the grower nor
    /// here.
    pub drawn: f64,
    /// The share of a whole shoot the species' twigs have room for.
    pub share: f64,
    /// What a leaf or a needle shoot covers of its own leaf.
    pub cover: f64,
    /// Placements: one a needle shoot, one a broad leaf.
    pub placed: usize,
}

impl Expansion {
    pub fn tree(&self) -> &Tree {
        &self.tree
    }
    pub fn element(&self) -> &Element {
        &self.element
    }
    pub fn reference(&self) -> Reference {
        self.reference
    }
    fn envelope(&self) -> Envelope {
        self.inputs.leaves.envelope
    }
    fn canopy(&self) -> CanopyParams {
        self.inputs.leaves.canopy
    }

    /// The corners of the leaf box of the nodes `keep` keeps, and the
    /// root's position: combined by their corners, exactly the box of the
    /// whole (`reference`).
    pub fn wood_box(&self, keep: impl Fn(usize) -> bool) -> Result<(Vec3, Vec3)> {
        Ok(self.inputs.plan.reach.clone()?.wood_box(&self.tree, keep))
    }

    /// Stations with contact rings of their own; `None` where the family has
    /// no regular stations.
    pub fn stations(&self) -> Result<Option<PreparedStations>> {
        let (envelope, canopy) = (self.envelope(), self.canopy());
        let s = &self.inputs.surface;
        prepared::prepare_stations_with_extra(
            &self.tree,
            envelope,
            canopy,
            Some(self.twig),
            &s.params,
            s.extra,
        )
    }
    /// The wood as curves (fn-208): every run's ring points and frames, the
    /// run table and the clusters a view culls by, which the wood is surfaced
    /// from.
    pub fn curve(&self) -> Result<Curve> {
        let s = &self.inputs.surface;
        surface::curve_with_extra(&self.tree, s.height, &s.params, s.extra)
    }
    /// The wood the CPU builder sweeps.
    pub fn wood(&self) -> Result<SurfaceMesh> {
        let s = &self.inputs.surface;
        surface::build_with_extra(&self.tree, s.height, &s.params, s.extra)
    }
    /// The leaf its shoots carry and the leaf drawn on them, at full leaf
    /// whatever the day; `None` on a tree that bears no leafy shoots. While an
    /// evergreen's buds open, what is drawn is on its way from last summer's
    /// leaf to this year's, and what is carried is this year's.
    #[cfg(feature = "geometry")]
    pub fn leaf_area(&self) -> Result<Option<LeafArea>> {
        let plan = &self.inputs.plan;
        let Some(mut crown) = self.tree.carried.clone() else {
            return Ok(None);
        };
        if crown.bearers.is_empty() || plan.canopy.cauline <= 0. || plan.canopy.size <= 0. {
            return Ok(None);
        }
        crown.season_leaf_keep = 1.;
        crown.season_leaf_scale = 1.;
        crown.senescence = 0.;
        let raw = foliage::build_element(plan.element)?;
        let (drawn, axis, whole) = super::stage::leaf_element(&self.tree, plan, raw)?;
        let one = super::grow::spray::element_optical_area(whole.as_ref().unwrap_or(&drawn));
        let (share, cover) = (axis.share, axis.cover);
        let prepared = super::stage::Prepared {
            axis,
            element: Some(drawn),
            axils: Vec::new(),
            placement_element: whole,
            leaf_plan: None,
            reference: Some(self.reference),
            ms: 0.,
        };
        let placed = super::drawn::carried_sprays(
            &self.tree, &crown, plan, &prepared, 1., None, None, None, None, None,
        )?;
        let size = |leaf: &foliage::Leaf| placed.reference.scale(*leaf) / crown.scale;
        let sizes = placed.leaves.iter().map(|leaf| size(leaf).powi(2));
        Ok(Some(LeafArea {
            carried: crown.total_leaf,
            drawn: sizes.sum::<f64>() * one,
            share,
            cover,
            placed: placed.leaves.len(),
        }))
    }
    /// The pipeline's own build of this tree.
    pub fn mesh(&self) -> Result<TreeMesh> {
        mesh::assembled(super::outputs(&self.tree, &self.inputs, Request::mesh())?)
    }
}

#[cfg(test)]
mod tests;
