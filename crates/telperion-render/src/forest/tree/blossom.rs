//! A tree's flowers and its fruit as crowns of their own, so that far off they
//! are parted into groups and drawn by the very rule its leaves are. The core
//! hands both over as one element, petals and skin each at its own stage of
//! growth. Here each gets the triangles it is made of and that stage as its
//! size. The stalks they hang on are drawn near by only.
use telperion_core::{
    foliage::{withered, Element, Instances, Level},
    math::Vec3,
    mesh::{Foliage, TreeMesh},
    surface::Curve,
};

use crate::{
    device::Result,
    forest::arena::{Groups, PackedFoliage},
};

/// What a blossom crown is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Petals,
    Fruit,
}

impl Part {
    /// Whether a vertex with this coordinate is of it: a petal's runs from its
    /// base to its tip, a fruit's skin stands at two, a stalk's lies below.
    fn holds(self, along: f32) -> bool {
        match self {
            Self::Petals => along >= 0.0 && along != 2.0,
            Self::Fruit => along == 2.0,
        }
    }
}

/// One of them packed for the forest's arenas.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PackedBlossom {
    pub(crate) part: Part,
    pub(crate) ripe: f32,
    pub(crate) element: Element,
    pub(crate) foliage: PackedFoliage,
}

/// The petals or the fruit of a tree.
pub(crate) struct Blossom {
    pub(crate) part: Part,
    /// How ripe the fruit is in the mean, `0` to `1`.
    pub(crate) ripe: f32,
    pub(crate) foliage: Foliage,
}

impl Blossom {
    fn of(organ: &Foliage, part: Part) -> Option<Self> {
        let element = element_of(&organ.element, part)?;
        let grown = |i: usize| {
            let stage = organ.instances.development.get(i);
            stage.map_or([255; 2], |s| [s[part as usize], s[2]])
        };
        let all = &organ.instances;
        let mut instances = Instances {
            source_prefix: all.source_prefix,
            overlap: all.overlap,
            ..Instances::new(all.reference)
        };
        let mut ripe = 0.0;
        for (i, &leaf) in all.leaves.iter().enumerate() {
            let [size, ripeness] = grown(i).map(|byte| f64::from(byte) / 255.0);
            // A rachis carries the flowers and is none.
            if size == 0.0 || withered(leaf) {
                continue;
            }
            let at = &all.reference;
            instances.leaves.push(at.moved(leaf, at, size));
            instances.sky_visibility.extend(all.sky_visibility.get(i));
            ripe += ripeness;
        }
        let ripe = (ripe / instances.len().max(1) as f64) as f32;
        (!instances.is_empty()).then_some(Self {
            part,
            ripe,
            foliage: Foliage { element, instances },
        })
    }

    /// Its groups, which stand for the wood of `curve` under `thin` metres too.
    pub(super) fn packed(
        &self,
        curve: &Curve,
        thin: f64,
        passing: bool,
        limbs: impl Fn(&Instances) -> Vec<u32>,
    ) -> Result<PackedBlossom> {
        let groups = Groups::of(&self.foliage, (curve, thin), passing)?;
        let limbs = limbs(&self.foliage.instances);
        Ok(PackedBlossom {
            part: self.part,
            ripe: self.ripe,
            foliage: PackedFoliage::of(&self.foliage, &groups, false, &limbs),
            element: self.foliage.element.clone(),
        })
    }
}

/// The petals and the fruit `mesh` bears, those there are.
pub(crate) fn blossoms(mesh: &TreeMesh) -> Vec<Blossom> {
    let parts = mesh.organ.iter().flat_map(|organ| {
        let part = |part| Blossom::of(organ, part);
        [Part::Petals, Part::Fruit].map(part)
    });
    parts.flatten().collect()
}

/// The triangles of `whole` that `part` is made of, at every level that has
/// any, on vertices of their own.
fn element_of(whole: &Element, part: Part) -> Option<Element> {
    let holds = |v: u32| {
        let along = whole.coords.get(2 * v as usize);
        along.is_some_and(|&along| part.holds(along))
    };
    let mut place = vec![u32::MAX; whole.positions.len()];
    let mut element = Element {
        section_roundness: whole.section_roundness,
        positions: Vec::new(),
        indices: Vec::new(),
        coords: Vec::new(),
        anatomy: None,
        level_indices: Vec::new(),
        levels: Vec::new(),
        stalk: 0.0,
    };
    let mut kept = |triangles: &[u32]| -> Vec<u32> {
        let triangles = triangles.as_chunks::<3>().0.iter();
        let own = triangles.filter(|t| t.iter().all(|&v| holds(v))).flatten();
        own.map(|&v| {
            let (v, place) = (v as usize, &mut place[v as usize]);
            if *place == u32::MAX {
                *place = element.positions.len() as u32;
                element.positions.push(whole.positions[v]);
                element.coords.extend(&whole.coords[2 * v..2 * v + 2]);
            }
            *place
        })
        .collect()
    };
    let indices = kept(&whole.indices);
    let (mut level_indices, mut levels) = (Vec::new(), Vec::new());
    for level in &whole.levels {
        let (from, to) = (level.indices.start as usize, level.indices.end as usize);
        let own = kept(&whole.level_indices[from..to]);
        if own.is_empty() {
            continue;
        }
        let start = level_indices.len() as u32;
        level_indices.extend(own);
        levels.push(Level {
            indices: start..level_indices.len() as u32,
            deviation: level.deviation,
        });
    }
    element.indices = indices;
    element.level_indices = level_indices;
    element.levels = levels;
    (!element.indices.is_empty()).then_some(element)
}

/// Which crown of a tree stands for the twigs it is drawn without: its leaves
/// or one of its blossoms, whichever is larger. More than one would draw them
/// more than once, and the last few petals would grow to be twigs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bearer {
    Leaves,
    Blossom(usize),
}

impl Bearer {
    pub(crate) fn of(leaves: &Foliage, blossoms: &[Blossom], (curve, thin): (&Curve, f64)) -> Self {
        let own = blossoms.iter().map(|b| area(&b.foliage)).enumerate();
        let Some((at, most)) = own.max_by(|a, b| a.1.total_cmp(&b.1)) else {
            return Self::Leaves;
        };
        match most > area(leaves) && most > twigs(curve, thin) {
            true => Self::Blossom(at),
            false => Self::Leaves,
        }
    }

    /// The width under which wood is `crown`'s to stand for.
    pub(crate) fn thin(self, crown: Self, thin: f64) -> f64 {
        if self == crown {
            thin
        } else {
            0.0
        }
    }
}

/// One side of every sheet of `foliage`, in square metres.
fn area(foliage: &Foliage) -> f64 {
    let Foliage { element, instances } = foliage;
    let corner = |i: u32| element.positions[i as usize];
    let sheet = |[a, b, c]: [Vec3; 3]| 0.5 * (b - a).cross(c - a).length();
    let triangles = element.indices.as_chunks::<3>().0.iter();
    let one: f64 = triangles.map(|t| sheet(t.map(corner))).sum();
    let scales = instances
        .leaves
        .iter()
        .map(|&l| instances.reference.scale(l));
    one * scales.map(|s| s * s).sum::<f64>()
}

/// What the wood of `curve` thinner than `thin` covers, seen from its side.
fn twigs(curve: &Curve, thin: f64) -> f64 {
    let run = |run: &telperion_core::surface::CurveRun| {
        let first = run.first as usize;
        let points = curve.points.get(first..first + run.count as usize);
        let points = points.unwrap_or_default();
        let spans = points.windows(2).filter(|w| w[1].radius < thin);
        let side = spans
            .map(|w| (w[1].centre - w[0].centre).length() * (w[0].radius.min(thin) + w[1].radius));
        side.sum::<f64>()
    };
    curve.runs.iter().map(run).sum()
}
