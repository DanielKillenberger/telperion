//! What each stage reads, derived once from the family: an owned copy of the
//! rows a stage reads and the family-level values derived from them, with no
//! reference back to the family. A derivation that can fail is kept as its
//! result and answered by the stage that reads it, so a request meets its
//! errors in stage order. Values that live at a branch or a surface sample
//! stay derived inside their stage, where their inputs exist.
#[cfg(feature = "geometry")]
use crate::pipeline::foliage::Reach;
#[cfg(feature = "geometry")]
use crate::pipeline::surface::SurfaceExtra;
use crate::{
    envelope::Envelope,
    math::Vec3,
    pipeline::bias::SupernaturalParams,
    pipeline::foliage::{BloomParams, CanopyParams, ElementParams, TwigPlacement},
    pipeline::grow::GrowthTraits,
    pipeline::surface::{buttress, BarkAges, SurfaceParams},
    pipeline::twigs::TwigParams,
    presets::Family,
    supernatural::Supernatural,
    tree::Tree,
    Result,
};

mod folds;
mod shoulder;
use folds::share;
pub use folds::{reach, Folds};
#[cfg(all(test, feature = "geometry"))]
use shoulder::bins;

/// The input of every stage past the skeleton, read off one family.
#[derive(Debug, Clone)]
pub(crate) struct Inputs {
    pub(crate) plan: PlanInput,
    #[cfg(feature = "geometry")]
    pub(crate) surface: SurfaceInput,
    #[cfg(feature = "geometry")]
    pub(crate) leaves: LeafInput,
    /// Flower initiation, placement and development (fn-216).
    #[cfg(feature = "geometry")]
    pub(crate) bloom: BloomParams,
    /// The share of its seats the tree flowers at, a schedule over the row.
    #[cfg(feature = "geometry")]
    pub(crate) flowering: f64,
    /// Wood modulus of elasticity (GPa) for portable motion-rig physics (`fn-388`).
    pub(crate) moe_gpa: f64,
}

/// The skeleton stage's inputs: physiology traits, age, seed, supernatural
/// settings, and crown canopy rows.
#[derive(Clone)]
pub(crate) struct GrowInput<'f> {
    pub(crate) ground: Option<&'f (dyn Fn(f64, f64) -> f64 + Sync)>,
    pub(crate) traits: GrowthTraits,
    pub(crate) age: f64,
    /// How often its buds have opened by then.
    pub(crate) springs: u32,
    pub(crate) remember: Option<super::grow::autumn::Remember>,
    pub(crate) seed: u32,
    pub(crate) season: super::grow::SeasonPose,
    pub(crate) flowering: f64,
    pub(crate) buds: super::grow::Buds,
    pub(crate) supernatural: Supernatural,
    pub(crate) bias_supernatural: SupernaturalParams,
    pub(crate) natural_internode: Option<f64>,
    /// The crown's rows a rosette's stem establishes by (fn-275 R2a).
    pub(crate) canopy: crate::pipeline::foliage::CanopyParams,
    /// The thinnest world-metre wood the conversion realizes as fine twigs
    /// (`Detail::min_wood_radius`); zero realizes every twig.
    pub(crate) min_wood_radius: f64,
}

impl<'f> GrowInput<'f> {
    pub(crate) fn of(family: &'f Family) -> Result<Self> {
        family.drawn_leaf()?;
        if !(0.0..=1.0).contains(&family.canopy.cauline_stem_share) {
            return Err(crate::Error::InvalidInput("cauline stem share"));
        }
        // Even a tree without flowers uses the bloom table for its annual clock.
        crate::catalogue::check(
            BloomParams::CHECKS,
            &family.bloom,
            crate::catalogue::Site::Bloom,
        )?;
        Ok(Self {
            ground: None,
            traits: family.traits,
            age: family.age,
            springs: super::grow::springs(family.age, &family.bloom),
            remember: super::grow::remember(family),
            seed: family.skeleton.seed,
            season: family.season(family.age),
            flowering: family.bloom.flowering,
            buds: super::grow::Buds {
                lateral: family.bloom.lateral_flowering,
                old: family.bloom.old_wood_flowering,
                stay: family.bloom.stay(),
            },
            supernatural: family.supernatural,
            bias_supernatural: family.skeleton.bias.supernatural,
            natural_internode: None,
            canopy: family.canopy,
            min_wood_radius: 0.0,
        })
    }
}

/// The envelope of a grown tree (fn-198 host decision 7): its height, its
/// widest reach off the root as a share of it, where its crown starts (the
/// lowest node off the stem), where the crown is widest between that and
/// the top, and the least shoulder whose outline holds the crown (host
/// decision 11a). The outline is smooth: irregularity is 0, and the lobe
/// scale, which nothing on this path reads, is the struct's until R0
/// removes both rows. A tree with no wood off the stem has its crown at
/// its top.
pub(crate) fn grown_envelope(tree: &Tree) -> Envelope {
    let folds = Folds::of(&tree.nodes, |i| !tree.nodes[i].dead);
    envelope(folds, tree.living().map(|n| n.position))
}

/// The envelope of a tree whose nodes fold to `folds` and whose crown's
/// shoulder is read off `points`: every node's position, or any set of
/// them that holds every node no other passes (`shoulder.rs`). The folds
/// may be combined from parts of the tree (fn-212 task 4).
pub fn envelope(folds: Folds, points: impl Iterator<Item = Vec3> + Clone) -> Envelope {
    let shape @ [base, height, radius, fullness] = folds.shape();
    Envelope {
        height,
        crown_base: share(base, height),
        spread: if height > 0.0 { radius / height } else { 0.0 },
        fullness,
        shoulder: shoulder::contained(points, shape),
        irregularity: 0.0,
        ..Envelope::default()
    }
}

/// The height a stem's flare is drawn over. A stem all below the soil has
/// none; its depth is as long.
fn stem_height(envelope: &Envelope, canopy: &CanopyParams) -> f64 {
    envelope
        .height
        .max(crate::pipeline::foliage::burial(canopy))
}

/// The element, the leaf plan and the box leaves are quantised against.
#[derive(Debug, Clone)]
pub(crate) struct PlanInput {
    pub(crate) element: ElementParams,
    pub(crate) envelope: Envelope,
    pub(crate) canopy: CanopyParams,
    pub(crate) surface: SurfaceParams,
    pub(crate) furrow_depth: f64,
    pub(crate) seed: u32,
    /// Where the family's twig rows put a leaf's stations.
    pub(crate) twig: Result<TwigPlacement>,
    /// How far a station stands from its wood: what the box leaves are
    /// quantised against grows the wood's extent by.
    #[cfg(feature = "geometry")]
    pub(crate) reach: Result<Reach>,
    /// Unperturbed species traits for canonical foliage spray assembly so
    /// trees of the same species share one `ElementBucket` across seeds.
    #[cfg(feature = "geometry")]
    pub(crate) traits: crate::pipeline::grow::Traits,
}

impl PlanInput {
    /// How many times its solved girth `tree`'s stem is drawn at by height,
    /// the same whether its wood is built or only its structure.
    pub(crate) fn flare(&self, tree: &Tree) -> impl Fn(f64) -> f64 {
        let radius = buttress::valley_flare_radius(tree, &self.surface);
        let height = stem_height(&self.envelope, &self.canopy).max(tree.stood.height);
        let falloff = self.surface.flare_falloff * height;
        move |y| buttress::flared(radius, falloff, y)
    }
}

/// The rings and the wood swept on them.
#[cfg(feature = "geometry")]
#[derive(Debug, Clone, Copy)]
pub(crate) struct SurfaceInput {
    pub(crate) height: f64,
    pub(crate) params: SurfaceParams,
    pub(crate) extra: SurfaceExtra,
    pub(crate) ages: BarkAges,
}

/// Placement: the rows an executor places leaves by.
#[derive(Debug, Clone, Copy)]
pub struct LeafInput {
    pub envelope: Envelope,
    pub canopy: CanopyParams,
    pub seed: u32,
}

impl Inputs {
    /// The inputs of every stage past the skeleton, under `envelope`: the
    /// grown tree's (`grown_envelope`), or for the suite's scaffold trees the
    /// family's own; read off the family as the supernatural group applies it.
    #[cfg(test)]
    pub(crate) fn of(family: &Family, envelope: Envelope) -> Self {
        Self::with_surface(family, envelope, family.surface, 0.0, [0.0; 7], 0)
    }

    /// One ridge depth per tree, using the bark at the base of the stem.
    /// The sweep fades that depth by each ring's own radius. The same
    /// section goes to the leaf box, contacts and both curve executors.
    pub(crate) fn grown(family: &Family, tree: &Tree) -> Self {
        let m = family.drawn_material();
        let base = tree.nodes.first().map_or(0.0, |n| n.radius);
        let base_y = tree.nodes.first().map_or(0.0, |n| n.position.y);
        let mature = BarkAges::of(&m).mature(base, base_y);
        let furrow = m.furrow_strength + mature * (m.mature_furrow_strength - m.furrow_strength);
        let surface = family.surface;
        let wood = family.traits.to_traits().branch_activity();
        // Match the renderer's ridge enable ramp.
        let ridges = crate::math::smoothstep(0.0, 0.0001, m.ridge_scale);
        let furrow_depth = 0.9 * 0.08 * furrow * wood * ridges;
        // Canonical close-up 3D bark-relief parameters shared by CPU tessellation,
        // WebGPU Hero/Forest, and UE 5.9 baked LOD0 relief: excludes smooth/papery bark.
        let eff_lenticel = m.lenticel_strength
            * crate::math::smoothstep(0.0, 0.001, m.lenticel_length)
            * crate::math::smoothstep(0.0, 1.0, m.lenticel_density);
        let papery = (eff_lenticel + m.peel_curl).clamp(0.0, 1.0);
        let papery_gate = 1.0 - crate::math::smoothstep(0.08, 0.35, papery);
        let yf = m.furrow_strength * papery_gate;
        let mf = m.mature_furrow_strength * papery_gate;
        let bark_relief = if m.ridge_scale > 0.004 && wood > 0.0 && (yf > 0.14 || mf > 0.14) {
            [
                yf as f32,
                mf as f32,
                m.mature_radius as f32,
                m.mature_span as f32,
                m.upper_bark_height as f32,
                m.upper_bark_span as f32,
                m.ridge_scale as f32,
            ]
        } else {
            [0.0; 7]
        };
        #[cfg(feature = "geometry")]
        let min_sides = crate::pipeline::surface::fluting::GROWN_MIN_SIDES;
        #[cfg(not(feature = "geometry"))]
        let min_sides = 0;
        let inputs = Self::with_surface(
            family,
            grown_envelope(tree),
            surface,
            furrow_depth,
            bark_relief,
            min_sides,
        );
        #[cfg(feature = "geometry")]
        let inputs = Self {
            surface: SurfaceInput {
                // A stump keeps the flare of the tree that stood on it.
                height: inputs.surface.height.max(tree.stood.height),
                ..inputs.surface
            },
            ..inputs
        };
        inputs
    }

    fn with_surface(
        family: &Family,
        envelope: Envelope,
        surface: SurfaceParams,
        furrow_depth: f64,
        bark_relief: [f32; 7],
        min_sides: u32,
    ) -> Self {
        let applied = family.applied();
        let family = &*applied;
        let skeleton = &family.skeleton;
        let twigs = skeleton.twigs.resolved();
        // The join drawn, so no later stage asks again whether it is dormant.
        let canopy = crate::pipeline::foliage::CanopyParams {
            leaflet_join: crate::pipeline::foliage::joined::share(&family.canopy, &family.element),
            ..family.canopy
        };
        #[cfg(not(feature = "geometry"))]
        let _ = (min_sides, bark_relief);
        Self {
            plan: PlanInput {
                element: family.element,
                envelope,
                canopy,
                surface,
                furrow_depth,
                seed: skeleton.seed,
                #[cfg(feature = "geometry")]
                twig: (twigs.as_ref())
                    .map(|twigs| placement(twigs, family.traits.form.phyllotaxis_rad))
                    .map_err(Clone::clone),
                #[cfg(not(feature = "geometry"))]
                twig: twigs.map(|twigs| placement(&twigs, family.traits.form.phyllotaxis_rad)),
                #[cfg(feature = "geometry")]
                reach: twigs.map(|twigs| {
                    let radii = family.radii;
                    Reach::from_params_with_furrow(
                        envelope,
                        &twigs,
                        radii,
                        &surface,
                        furrow_depth,
                        canopy,
                    )
                }),
                #[cfg(feature = "geometry")]
                traits: family.traits.to_traits(),
            },
            #[cfg(feature = "geometry")]
            surface: SurfaceInput {
                height: stem_height(&envelope, &canopy),
                params: surface,
                extra: SurfaceExtra {
                    furrow_depth,
                    bark_relief,
                    seed: skeleton.seed,
                    min_sides,
                    max_sides: None,
                    ages: None,
                },
                ages: BarkAges::of(&family.drawn_material()),
            },
            #[cfg(feature = "geometry")]
            leaves: LeafInput {
                envelope,
                canopy,
                seed: skeleton.seed,
            },
            #[cfg(feature = "geometry")]
            bloom: family.bloom,
            #[cfg(feature = "geometry")]
            flowering: super::grow::flowering_share(&family.supernatural, family.bloom.flowering),
            moe_gpa: family.traits.wood.moe_gpa,
        }
    }
}

/// The stations a family's resolved twig rows place, each joint turned by
/// the family's phyllotaxis.
fn placement(twigs: &TwigParams, turn: f64) -> TwigPlacement {
    TwigPlacement {
        internode_length: twigs.twig.internode_length,
        stations_per_internode: twigs.twig.stations_per_internode,
        turn,
    }
}
