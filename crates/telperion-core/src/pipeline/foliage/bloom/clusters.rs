//! A tree's flowers for a renderer that keeps them the whole year: which they
//! are, when each opens and its fruit falls, and where each stands on a day.
use super::{
    developing, inflorescence_opts, now, Axil, Axis, BloomParams, Ground, Matrix, Site, RUN,
};
use crate::{math::Vec3, pipeline::grow, tree::Stay, tree::Tree, Error, Result};

/// How large the organs are laid, and how old.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Pose {
    /// As the day finds each, and none where nothing shows.
    Season,
    /// Every flower wide open.
    Flower,
    /// Each as large as its open flower, standing as it does on the day.
    Date,
}

/// One organ through the year.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrganYear {
    /// Where in the spread of openings its flower opens; none on a rachis.
    pub opening: Option<f64>,
    /// Where on its cluster's axis its stalk leaves it.
    pub along: f64,
    /// The size its fruit comes to, as a share of its flower's.
    pub sets: f64,
    /// From when to when anything stands on its stalk, in years since the
    /// tree began to flower.
    pub comes: f64,
    pub gone: f64,
    /// How old its fruit is when the tree begins to flower.
    pub stay: Option<Stay>,
}

/// Where an organ stands on a day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrganPlace {
    /// Where its stalk leaves the wood, or a rachis its seat. On an axis,
    /// how far off the point `OrganYear::along` it, as the axis is drawn, so
    /// that a flower laid between two days' places stays on it.
    pub foot: [f32; 3],
    /// The way its stalk runs, or a rachis sets out.
    pub axis: [f32; 3],
    /// How much of its stalk has emerged.
    pub share: f32,
}

/// The organs of one laying: each transform, its state and its year.
#[derive(Default)]
pub(super) struct Laid {
    pub matrices: Vec<Matrix>,
    pub data: Vec<[u8; 6]>,
    pub years: Vec<OrganYear>,
}

/// Every flower cluster of one tree, laid again for any day without it.
pub struct Clusters {
    sites: Vec<Site>,
    bloom: BloomParams,
    ground: Option<Ground>,
    developmental: bool,
    /// The season its sites' stays are told at.
    told: f64,
    /// Each organ, in the order of the flowers' instances.
    pub years: Vec<OrganYear>,
}

impl BloomParams {
    /// The years since a tree of these began to flower, as [`Clusters::aged`].
    pub fn aged(&self, now: f64) -> f64 {
        let since = (now - self.opens).rem_euclid(1.);
        grow::flowered(0, self, now) as f64 + since
    }

    /// How far apart the first and the last flower open, a share of the year.
    pub fn spread_of_openings(&self) -> f64 {
        self.lasts - self.life()
    }
}

impl Clusters {
    pub(super) fn of(
        tree: &Tree,
        p: &BloomParams,
        step: Option<f64>,
        axils: &[Axil],
    ) -> Result<Self> {
        let ground = match step {
            Some(step) => Some(Ground::of(&super::element(p)?, p, step)),
            None => None,
        };
        let most = tree.blooms.len() + tree.wood_blooms.len() + axils.len();
        let mut sites = Vec::new();
        crate::memory::reserve(&mut sites, most, "flower sites")?;
        let tips = tree.blooms.iter().map(|b| Site::of(tree, b, p, None));
        let old = tree.wood_blooms.iter().map(|b| (b, None));
        let lateral = axils.iter().map(|a| (&a.bud, Some(a.adaxial)));
        let buds = old.chain(lateral);
        let buds = buds.map(|(bud, up)| Site::of(tree, &bud.bloom, p, Some((bud, up))));
        sites.extend(tips.chain(buds).flatten());
        Ok(Self {
            sites,
            bloom: *p,
            ground,
            developmental: developing(tree, p),
            told: 0.,
            years: Vec::new(),
        })
    }

    pub(super) fn lay(&self, now: f64, pose: Pose) -> Result<Laid> {
        let p = &self.bloom;
        // Every inflorescence's florets and its rachis at most, reserved once
        // (fn-369): a floret too small to draw takes fewer.
        let florets = p.florets.ceil() as usize;
        let rachises = match p.axis() > 0. {
            true => florets.div_ceil(RUN),
            false => 0,
        };
        let each = florets.saturating_add(rachises);
        let most = self.sites.len().saturating_mul(each);
        let mut laid = Laid::default();
        crate::memory::reserve(&mut laid.matrices, most, "flower store")?;
        if self.developmental {
            crate::memory::reserve(&mut laid.data, most, "organ development")?;
        }
        if pose == Pose::Flower {
            crate::memory::reserve(&mut laid.years, most, "flower years")?;
        }
        let older = match pose {
            Pose::Date => self.aged(now) - self.told,
            _ => 0.,
        };
        for site in &self.sites {
            let stay = site.stay.map(|s| Stay {
                age: s.age + older,
                ..s
            });
            let how = (self.ground.as_ref(), self.developmental);
            inflorescence_opts(&Site { stay, ..*site }, p, (now, pose), how, &mut laid)?;
        }
        Ok(laid)
    }

    /// Keeps each organ's year from a laying at the time `now`.
    pub(super) fn tell(mut self, now: f64, mut years: Vec<OrganYear>) -> Self {
        self.told = self.aged(now);
        for stay in years.iter_mut().filter_map(|y| y.stay.as_mut()) {
            stay.age -= self.told;
        }
        self.years = years;
        self
    }

    /// The years since this tree began to flower, at the time `now` of the
    /// year: under nothing between its buds' opening and its flowers'.
    pub fn aged(&self, now: f64) -> f64 {
        self.bloom.aged(now)
    }

    /// Whether anything of these moves with the season.
    pub fn moves(&self) -> bool {
        self.bloom.fruits()
    }

    /// Where every organ stands at the time `season` of the year, in the order
    /// of `years`: the core's own placement for that day.
    pub fn places(&self, season: f64) -> Result<Vec<OrganPlace>> {
        let p = &self.bloom;
        let laid = self.lay(now(p, Some(season)), Pose::Date)?;
        if laid.matrices.len() != self.years.len() {
            return Err(Error::InvalidInput("a cluster lost an organ to the day"));
        }
        // A rachis follows the florets it bears.
        let mut drawn: Option<(Vec3, Axis, f64)> = None;
        let place = |(i, (m, rachis)): (usize, &Matrix)| {
            let v = |k: usize| Vec3::new(m[k].into(), m[k + 1].into(), m[k + 2].into());
            let share = laid.data.get(i).map_or(1., |d| f64::from(d[3]) / 255.);
            let axis = v(4).normalized();
            let long = if *rachis { 0. } else { p.pedicel * share };
            let mut foot = v(12) - axis * long;
            if *rachis {
                drawn = Some((foot, Axis::laid(foot, axis, p), share));
            } else if let Some((seat, line, share)) = &drawn {
                foot = foot - seat.lerp(line.at(self.years[i].along).0, *share);
            }
            OrganPlace {
                foot: [foot.x as f32, foot.y as f32, foot.z as f32],
                axis: [axis.x as f32, axis.y as f32, axis.z as f32],
                share: share as f32,
            }
        };
        let mut places: Vec<_> = laid.matrices.iter().enumerate().rev().map(place).collect();
        places.reverse();
        Ok(places)
    }
}
