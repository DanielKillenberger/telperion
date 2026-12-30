//! Where the wood the grower holds is drawn. The conversion lowers an
//! establishing rosette's stem, buries it, scales the tree and lets it
//! writhe. A cut is made on the tree a person sees, so it asks for each
//! place here. Where none of these is at work a place is itself.
use super::convert::{
    apply_rosette_establishment, effective_scale, established_position, to_yup, to_zup, LimbWood,
};
use super::rng::V3;
use super::solid::Solid;
use super::traits::Traits;
use super::twigs::SegSpan;
use crate::math::Vec3;
use crate::pipeline::bias::SupernaturalParams;
use crate::pipeline::foliage::{burial, CanopyParams};
use crate::pipeline::GrowInput;
use crate::tree::Stood;
use crate::Result;

/// How a family's tree is set from the grower's metres into its own.
#[derive(Clone, Copy)]
pub(crate) struct Setting<'a> {
    pub canopy: &'a CanopyParams,
    pub scale: f64,
    pub writhe: SupernaturalParams,
    pub seed: u32,
    /// Whether its limbs carry their twigs as last summer laid them.
    pub keeps: bool,
}

impl<'a> Setting<'a> {
    pub fn of(input: &'a GrowInput<'_>) -> Self {
        Self {
            canopy: &input.canopy,
            scale: effective_scale(input),
            writhe: input.bias_supernatural,
            seed: input.seed,
            keeps: input.season.keeps,
        }
    }

    /// A tree drawn where it grows but for what `canopy` does to it.
    #[cfg(test)]
    pub fn plain(canopy: &'a CanopyParams) -> Self {
        Self {
            canopy,
            scale: 1.0,
            writhe: SupernaturalParams::default(),
            seed: 0,
            keeps: false,
        }
    }
}

/// Whether `bias` bends a tree at all.
pub(super) fn writhes(bias: SupernaturalParams) -> bool {
    bias.enabled && bias.writhe_amplitude > 0.0
}

/// The bend `writhe` gives a tree `height` metres tall; none where it is off.
pub(super) fn writhe(
    bias: SupernaturalParams,
    seed: u32,
    height: f64,
) -> Option<impl Fn(Vec3) -> Vec3> {
    use crate::math::Transcendental;
    let height = height.max(1.0);
    let amp = (bias.writhe_amplitude * height).min(bias.max_writhe_magnitude * height * 0.25);
    let wl = (bias.writhe_wavelength * height).max(0.5);
    let phase0 = (seed as f64) * 1.618_033_988_75;
    writhes(bias).then_some(move |p: Vec3| {
        let y = p.y.max(0.0);
        let hf = (y / height).clamp(0.0, 1.0);
        let env = hf * hf * (3.0 - 2.0 * hf);
        let phase = std::f64::consts::TAU * (y / wl + bias.spiral_rate * hf) + phase0;
        let dx = amp * env * phase.sin_fixed();
        let dz = amp * env * phase.cos_fixed();
        Vec3::new(p.x + dx, p.y, p.z + dz)
    })
}

/// The limbs of one tree where they are drawn.
#[derive(Clone)]
pub(super) struct Placed<'a> {
    setting: Setting<'a>,
    /// The height the tree's writhe goes by.
    height: f64,
    /// How an establishing rosette's stem rises: its foot, the metres a
    /// year, and the years. None where no stem establishes.
    rises: Option<(Vec3, f64, f64)>,
    /// By segment, whether it is that stem, and its last node.
    stem: Vec<bool>,
    tip: Vec<u32>,
    /// How far each node of the limbs moved; none where no stem establishes.
    moved: Vec<Vec3>,
}

impl<'a> Placed<'a> {
    pub fn of(
        setting: Setting<'a>,
        limbs: &LimbWood,
        stood: &Stood,
        traits: &Traits,
    ) -> Result<Self> {
        let mut tree = limbs.tree.clone();
        let moved = apply_rosette_establishment(&mut tree, setting.canopy, traits, stood.stem)?;
        let foot = limbs.tree.nodes[0].position;
        let nodes = &limbs.tree.nodes;
        Ok(Self {
            setting,
            height: stood.height,
            rises: (!moved.is_empty()).then(|| {
                let rise = traits.shoot_max_m.max(1e-3);
                (foot, rise, setting.canopy.frond_establishment)
            }),
            stem: (limbs.tip.iter())
                .map(|&n| nodes.get(n as usize).is_some_and(|n| n.stem))
                .collect(),
            tip: limbs.tip.clone(),
            moved,
        })
    }

    pub fn setting(&self) -> Setting<'a> {
        self.setting
    }

    pub fn scale(&self) -> f64 {
        self.setting.scale
    }

    /// Where the place `p` on segment `i` is drawn.
    pub fn place(&self, i: usize, p: V3) -> V3 {
        match self.rises {
            Some((foot, rise, years)) if self.stem[i] => {
                self.set(to_yup(p), |p| established_position(p, foot, rise, years))
            }
            _ => self.place_twig(self.tip[i], p),
        }
    }

    /// Where the place `p` on a twig is drawn that stands on the limbs' node
    /// `foot`, which carries it along as it is.
    pub fn place_twig(&self, foot: u32, p: V3) -> V3 {
        let by = self.moved.get(foot as usize).copied();
        self.set(to_yup(p), |p| p + by.unwrap_or(Vec3::ZERO))
    }

    fn set(&self, p: Vec3, establish: impl Fn(Vec3) -> Vec3) -> V3 {
        let bend = writhe(self.setting.writhe, self.setting.seed, self.height);
        let down = burial(self.setting.canopy);
        if self.rises.is_none() && down == 0.0 && self.setting.scale == 1.0 && bend.is_none() {
            return to_zup(p);
        }
        let mut p = establish(p) * self.setting.scale;
        p.y -= down;
        to_zup(bend.map_or(p, |bend| bend(p)))
    }

    /// The share of `span` at which segment `i` first enters `region` as it is
    /// drawn.
    pub fn enters(&self, i: usize, span: &SegSpan, region: &Solid) -> Option<f64> {
        let at = |t: f64| {
            let on = std::array::from_fn(|k| span.p0[k] + (span.p1[k] - span.p0[k]) * t);
            self.place(i, on)
        };
        let bent = (self.rises.is_some() && self.stem[i]) || writhes(self.setting.writhe);
        if !bent {
            let ends = [span.p0, span.p1].map(|p| self.place(i, p));
            return region.first_inside(ends[0], ends[1]);
        }
        // Drawn wood turns within a segment: its eighths are all but
        // straight, and theirs are.
        let eighth = |from: f64, long: f64| {
            (0..8).find_map(|k| {
                let start = from + long * f64::from(k) / 8.0;
                let share = region.first_inside(at(start), at(start + long / 8.0))?;
                Some((start, share))
            })
        };
        let (start, share) = eighth(0.0, 1.0)?;
        let (start, share) = eighth(start, 0.125).unwrap_or((start, 8.0 * share));
        Some(start + share / 64.0)
    }

    /// Metres past its own reach that writhing may set wood from its limb.
    pub fn slack(&self) -> f64 {
        let bias = &self.setting.writhe;
        match writhes(*bias) {
            true => 2.0 * bias.writhe_amplitude * self.height.max(1.0),
            false => 0.0,
        }
    }
}
