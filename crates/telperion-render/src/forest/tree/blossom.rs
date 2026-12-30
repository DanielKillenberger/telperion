//! A tree's flowers and its fruit as crowns of their own, so that far off they
//! are parted into groups and drawn by the very rule its leaves are. The core
//! hands both over as one element, petals and skin each at its own stage of
//! growth. Here each gets the triangles it is made of and that stage as its
//! size. The stalks they hang on are drawn near by only.
use telperion_core::{
    foliage::{keyed, withered, Element, Instances, Leaf, Level},
    mesh::{Foliage, TreeMesh},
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
    /// A cone: the inner petals that stay with a fruit, and its body.
    Scales,
}

impl Part {
    /// Whether a vertex with this coordinate is of it: a petal's runs from its
    /// base to its tip, a fruit's skin stands at two, a stalk's lies below. A
    /// petal that is a scale is `hinged`. A cone's body belongs to its scales:
    /// far off a few stand for many, and one drawn without the other is none.
    fn holds(self, along: f32, hinged: bool) -> bool {
        match self {
            Self::Petals => along >= 0.0 && along != 2.0 && !hinged,
            Self::Scales => hinged || along == 2.0,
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

/// The petals of a tree, or those of its fruit that are about as ripe.
pub(crate) struct Blossom {
    pub(crate) part: Part,
    /// How ripe the fruit is in the mean, `0` to `1`; a cone's scales go on
    /// from there to `2` as they open.
    pub(crate) ripe: f32,
    pub(crate) foliage: Foliage,
}

/// How far apart in ripeness fruit may be and still share a crown.
const ALIKE: f64 = 0.25;
/// The most crowns that makes of a tree's petals and fruit.
pub(crate) const MOST_BLOSSOMS: usize = 9;

/// How large the `part` borne at `i` has grown and how ripe it is.
fn stage(organ: &Foliage, part: Part, i: usize) -> [f64; 2] {
    let stage = organ.instances.development.get(i);
    if part == Part::Scales {
        let [size, open] = organ.instances.scales.get(i).copied().unwrap_or([0; 2]);
        let ripe = stage.map_or(0, |s| s[2]);
        return [f64::from(size), f64::from(ripe) + f64::from(open)].map(|byte| byte / 255.0);
    }
    let mut stage = stage.map_or([255; 2], |s| [s[part as usize], s[2]]);
    if part == Part::Fruit && organ.instances.scales.get(i).is_some_and(|s| s[0] > 0) {
        stage[0] = 0;
    }
    stage.map(|byte| f64::from(byte) / 255.0)
}

/// The least and the greatest ripeness of each crown the `part` of `organ` is
/// parted into. Fruit that set together ripen as one and make one crown.
fn ripenesses(organ: &Foliage, part: Part) -> Vec<[f64; 2]> {
    let fruit = (0..organ.instances.len()).map(|i| stage(organ, part, i));
    let most = if part == Part::Scales { 2.0 } else { 1.0 };
    let ripe = fruit.filter(|&[size, _]| size > 0.0).map(|[_, ripe]| ripe);
    let [low, high] = ripe.fold([most, 0.0_f64], |[l, h], r| [l.min(r), h.max(r)]);
    let count = ((high - low) / (ALIKE * most)).ceil().max(1.0);
    let bound = |k: f64| low + (high - low) * k / count;
    let own = |k| match k + 1 < count as usize {
        true => [bound(k as f64), bound(k as f64 + 1.0).next_down()],
        false => [bound(k as f64), most],
    };
    (0..count as usize).map(own).collect()
}

/// The core gives a flower no key, and a crown is varied by its leaves': one
/// out of where the flower stands and how it is turned.
fn key_of([x, y, z]: Leaf) -> u32 {
    let mixed = x ^ y.wrapping_mul(1_664_525) ^ z.wrapping_mul(1_013_904_223);
    (telperion_materials::inputs::vary_u32(mixed)[0] * 1024.0) as u32
}

impl Blossom {
    /// Those of `part` from `least` to `most` ripe.
    fn of(organ: &Foliage, part: Part, [least, most]: [f64; 2]) -> Option<Self> {
        let all = &organ.instances;
        let mut instances = Instances {
            source_prefix: all.source_prefix,
            overlap: all.overlap,
            ..Instances::new(all.reference)
        };
        let mut ripe = 0.0;
        for (i, &leaf) in all.leaves.iter().enumerate() {
            let [size, ripeness] = stage(organ, part, i);
            // A rachis carries the flowers and is none.
            if size == 0.0 || withered(leaf) || !(least..=most).contains(&ripeness) {
                continue;
            }
            let at = &all.reference;
            instances
                .leaves
                .push(keyed(at.moved(leaf, at, size), key_of(leaf)));
            instances.sky_visibility.extend(all.sky_visibility.get(i));
            ripe += ripeness;
        }
        let ripe = (ripe / instances.len().max(1) as f64) as f32;
        if instances.is_empty() {
            return None;
        }
        // Its scales stand about as far open as they do in the mean, by
        // eighths, so that trees share their meshes.
        let open = (f64::from(ripe - 1.0).max(0.0) * 8.0).round() / 8.0;
        let element = element_of(&organ.element, part, open)?;
        Some(Self {
            part,
            ripe,
            foliage: Foliage { element, instances },
        })
    }

    pub(super) fn packed(
        &self,
        passing: bool,
        limbs: impl Fn(&Instances) -> Vec<u32>,
    ) -> Result<PackedBlossom> {
        let groups = Groups::of(&self.foliage, passing, &[])?;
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
        let petals = Blossom::of(organ, Part::Petals, [0.0, 1.0]);
        let ripening = [Part::Fruit, Part::Scales]
            .into_iter()
            .flat_map(move |part| {
                let ripe = ripenesses(organ, part).into_iter();
                ripe.map(move |ripe| Blossom::of(organ, part, ripe))
            });
        std::iter::once(petals).chain(ripening)
    });
    parts.flatten().collect()
}

/// The triangles of `whole` that `part` is made of, at every level that has
/// any, on vertices of their own, its scales `open`.
fn element_of(whole: &Element, part: Part, open: f64) -> Option<Element> {
    let coords = whole.coords.as_chunks::<2>().0;
    let holds = |v: u32| {
        let coord = coords.get(v as usize);
        let hinge = whole.hinges.get(v as usize);
        let hinged = hinge.is_some_and(|h| h[1] != [0.0; 3]);
        coord.is_some_and(|&[along, _]| part.holds(along, hinged))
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
        hinges: Vec::new(),
    };
    let mut kept = |triangles: &[u32]| -> Vec<u32> {
        let triangles = triangles.as_chunks::<3>().0.iter();
        let own = triangles.filter(|t| t.iter().all(|&v| holds(v))).flatten();
        own.map(|&v| {
            let (v, place) = (v as usize, &mut place[v as usize]);
            if *place == u32::MAX {
                *place = element.positions.len() as u32;
                element.positions.push(whole.posed(v, open));
                // A cone's body shows where a far mesh leaves out a scale.
                let skin = part == Part::Scales && coords[v][0] == 2.0;
                element
                    .coords
                    .extend(if skin { [0.6, 0.0] } else { coords[v] });
            }
            *place
        })
        .collect()
    };
    let indices = kept(&whole.indices);
    // A level of an element without a list of its own is of its triangles.
    let of_levels = match whole.level_indices.is_empty() {
        true => &whole.indices,
        false => &whole.level_indices,
    };
    let (mut level_indices, mut levels) = (Vec::new(), Vec::new());
    for level in &whole.levels {
        let (from, to) = (level.indices.start as usize, level.indices.end as usize);
        let own = kept(&of_levels[from..to]);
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

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::math::Vec3;

    #[test]
    fn a_level_without_a_list_of_its_own_is_parted_too() {
        let whole = Element {
            section_roundness: 0.0,
            positions: vec![Vec3::ZERO; 5],
            indices: vec![0, 1, 2, 2, 3, 4],
            coords: vec![0.1, 0.0, 0.2, 0.0, 0.3, 0.0, -0.4, 0.0, -0.5, 0.0],
            anatomy: None,
            level_indices: Vec::new(),
            levels: vec![Level {
                indices: 0..6,
                deviation: 0.0,
            }],
            stalk: 0.0,
            hinges: Vec::new(),
        };
        let petals = element_of(&whole, Part::Petals, 0.0).unwrap();
        assert_eq!((petals.positions.len(), petals.coords.len()), (3, 6));
        assert_eq!(petals.level_indices, petals.indices);
        assert!(element_of(&whole, Part::Fruit, 0.0).is_none());
    }

    /// Far off a few stand for many, so a cone drawn in two crowns would lose
    /// its scales here and its body there.
    #[test]
    fn a_cone_is_one_crown_with_its_body() {
        let hinge = [[0.0; 3], [0.0, 0.5, 0.0]];
        let still = [[0.0; 3]; 2];
        let element = Element {
            section_roundness: 0.0,
            positions: (0..9).map(|i| Vec3::new(f64::from(i), 0.0, 0.0)).collect(),
            indices: (0..9).collect(),
            // An outer petal, a scale and the body.
            coords: [[0.5, 0.0]; 6]
                .into_iter()
                .chain([[2.0, 0.0]; 3])
                .flatten()
                .collect(),
            anatomy: None,
            level_indices: Vec::new(),
            levels: vec![Level {
                indices: 0..9,
                deviation: 0.0,
            }],
            stalk: 0.0,
            hinges: [[still; 3], [hinge; 3], [still; 3]].concat(),
        };
        let reference = telperion_core::foliage::Reference::default();
        let mut instances = Instances::new(reference);
        // Green, open, and one whose scales are gone.
        for (stage, scales) in [
            ([0, 255, 0, 255], [255, 0]),
            ([0, 255, 255, 255], [255, 255]),
            ([0, 255, 255, 255], [0, 255]),
        ] {
            instances.push(&[
                1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
            ]);
            instances.development.push(stage);
            instances.scales.push(scales);
        }
        let organ = Foliage { element, instances };
        let of = |part| -> Vec<Blossom> {
            let ripe = ripenesses(&organ, part).into_iter();
            ripe.filter_map(|r| Blossom::of(&organ, part, r)).collect()
        };
        assert!(of(Part::Petals).is_empty());
        let cones = of(Part::Scales);
        assert_eq!(cones.iter().map(|c| c.ripe).collect::<Vec<_>>(), [0.0, 2.0]);
        for cone in &cones {
            assert_eq!(cone.foliage.element.indices.len(), 6);
            assert_eq!(cone.foliage.instances.len(), 1);
        }
        let shut = &cones[0].foliage.element.positions;
        let open = &cones[1].foliage.element.positions;
        assert!(shut[0] != open[0] && shut[3] == open[3], "its scales turn");
        assert_eq!(of(Part::Fruit)[0].foliage.instances.len(), 1);
    }

    /// Prickles are drawn among the flowers of a near tree, and a far one's
    /// groups of petals are made of flowers alone.
    #[test]
    fn a_far_tree_groups_no_prickle_as_a_petal() {
        use telperion_core::presets::Preset;
        for preset in [Preset::EuropeanBeech, Preset::YoshinoCherry] {
            let placed = |density| {
                let mut f = preset.parameters();
                f.age = 6.0;
                f.traits.form.prickle_density = density;
                let mesh = telperion_core::mesh::drawn(&f).unwrap();
                assert_eq!(mesh.thorns.is_some(), density > 0.0);
                let groups = blossoms(&mesh);
                groups
                    .iter()
                    .map(|g| g.foliage.instances.clone())
                    .collect::<Vec<_>>()
            };
            assert_eq!(placed(0.0), placed(200.0));
        }
    }
}
