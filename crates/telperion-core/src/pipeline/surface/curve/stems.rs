//! What falls of a cut tree, by what still holds together: a cut through two
//! limbs side by side lets go of two stems.
use super::{Curve, Parting, Vec3};
use crate::math::sort_by;
use crate::wind::LooseTwig;

/// How much wood there is, in cubic metres, and where.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Bulk {
    pub volume: f64,
    /// The sum of each part's volume times its place.
    moment: Vec3,
}

impl Bulk {
    /// The middle of the wood.
    pub fn centre(&self) -> Vec3 {
        self.moment / self.volume.max(f64::MIN_POSITIVE)
    }

    pub fn with(self, other: Self) -> Self {
        Self {
            volume: self.volume + other.volume,
            moment: self.moment + other.moment,
        }
    }
}

/// The stems a cut let go of, the heaviest first.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stems {
    /// Of each run the stem it is of, [`Stems::NONE`] where nothing falls.
    pub of: Vec<u32>,
    /// The wood of each stem.
    pub bulk: Vec<Bulk>,
    /// Of each stem the first of the cut's ends it has.
    pub end: Vec<u32>,
}

impl Stems {
    pub const NONE: u32 = u32::MAX;

    /// How many have `least` cubic metres of wood. The heaviest counts however
    /// light it is.
    pub fn heavy(&self, least: f64) -> usize {
        let light = self.bulk.iter().skip(1).position(|b| b.volume < least);
        light.map_or(self.bulk.len(), |k| k + 1)
    }

    /// The stems from `own` on as they fall by themselves, of what `parting`
    /// took off `curve`, whose runs stood `before` that far. `limb` names the
    /// limb of the whole tree a run moves by.
    pub fn twigs(
        &self,
        (curve, parting, before): (&Curve, &Parting, &[f64]),
        own: usize,
        limb: impl Fn(usize) -> u32,
    ) -> Vec<LooseTwig> {
        let light = self.end.iter().zip(&self.bulk).skip(own);
        let twigs = light.map(|(&end, bulk)| {
            let end = &parting.ends[end as usize];
            LooseTwig {
                ends: [(limb(end.run as usize), end.centre); 2],
                centre: bulk.centre(),
                wood: Vec::new(),
            }
        });
        let mut twigs: Vec<_> = twigs.collect();
        let twig = |run: usize| (self.of[run] as usize).checked_sub(own);
        for end in &parting.ends {
            if let Some(twig) = twig(end.run as usize).and_then(|k| twigs.get_mut(k)) {
                twig.wood.push((end.centre, end.radius));
            }
        }
        for (k, run) in curve.runs.iter().enumerate() {
            if let Some(twig) = twig(k).and_then(|k| twigs.get_mut(k)) {
                let stood = before.get(k).copied().unwrap_or(f64::INFINITY);
                let falls = curve.run_points(run).iter();
                let falls = falls.filter(|p| p.along > parting.kept[k] && p.along <= stood);
                for p in falls {
                    let [foot, tip] = twig.ends.map(|(_, end)| end);
                    if p.centre.distance(foot) > tip.distance(foot) {
                        twig.ends[1] = (limb(k), p.centre);
                    }
                    twig.wood.push((p.centre, p.radius));
                }
            }
        }
        twigs
    }
}

impl Curve {
    /// The wood of a run between two places along it.
    pub fn bulk(&self, run: usize, [from, to]: [f64; 2]) -> Bulk {
        let mut out = Bulk::default();
        for pair in self.run_points(&self.runs[run]).windows(2) {
            let [a, b] = [&pair[0], &pair[1]];
            let share = |along: f64| ((along - a.along) / (b.along - a.along)).clamp(0.0, 1.0);
            let [s, t] = [share(from), share(to)];
            // Not above also where a ring stands on another.
            if t.partial_cmp(&s) != Some(std::cmp::Ordering::Greater) {
                continue;
            }
            let at = |s: f64| a.centre + (b.centre - a.centre) * s;
            let [r, q] = [s, t].map(|s| a.radius + (b.radius - a.radius) * s);
            let sum = r * r + r * q + q * q;
            let volume = std::f64::consts::PI / 3.0 * at(s).distance(at(t)) * sum;
            // Where the middle of a cone cut off lies between its two ends.
            let lean = (r * r + 2.0 * r * q + 3.0 * q * q) / (4.0 * sum);
            let moment = at(s + (t - s) * lean) * volume;
            out = out.with(Bulk { volume, moment });
        }
        out
    }

    /// The stems that fall by `parting`, of a tree whose runs stood `before`
    /// that far along the wood, or whole where that is empty. Limbs whose wood
    /// touches where they are cut are one stem, as the strands of a trunk are.
    pub fn stems(&self, parting: &Parting, before: &[f64]) -> Stems {
        let mut of = self.severed_by(parting, before);
        let joined = joined(parting);
        let mut bulk = vec![Bulk::default(); joined.len()];
        let falls = of.iter_mut().enumerate();
        for (run, end) in falls.filter(|(_, end)| **end != Stems::NONE) {
            *end = joined[*end as usize];
            let stood = before.get(run).copied().unwrap_or(f64::INFINITY);
            let wood = self.bulk(run, [parting.kept[run], stood]);
            bulk[*end as usize] = bulk[*end as usize].with(wood);
        }
        let ends = 0..joined.len() as u32;
        let mut end: Vec<_> = ends.filter(|&k| joined[k as usize] == k).collect();
        let volume = |end: u32| bulk[end as usize].volume;
        sort_by(&mut end, |&a, &b| volume(b).total_cmp(&volume(a)));
        let mut place = vec![Stems::NONE; joined.len()];
        for (k, &end) in end.iter().enumerate() {
            place[end as usize] = k as u32;
        }
        for stem in of.iter_mut().filter(|k| **k != Stems::NONE) {
            *stem = place[*stem as usize];
        }
        let bulk = end.iter().map(|&end| bulk[end as usize]).collect();
        Stems { of, bulk, end }
    }

    /// Of each run the end it falls by: its own, or that of what bore it.
    fn severed_by(&self, parting: &Parting, before: &[f64]) -> Vec<u32> {
        let mut out = vec![None; self.runs.len()];
        let mut line = Vec::new();
        for run in 0..self.runs.len() {
            let mut at = run as u32;
            let mut end = Stems::NONE;
            while let Some(known) = out.get(at as usize) {
                if let Some(known) = *known {
                    end = known;
                    break;
                }
                line.push(at as usize);
                if let Ok(k) = parting.ends.binary_search_by_key(&at, |end| end.run) {
                    end = k as u32;
                    break;
                }
                // What stands whole, or fell before, falls by none of these.
                let gone = before.get(at as usize) == Some(&f64::NEG_INFINITY);
                let foot = parting.feet.binary_search_by_key(&at, |foot| foot.run);
                if gone || (parting.kept[at as usize] != f64::NEG_INFINITY && foot.is_err()) {
                    break;
                }
                at = self.runs[at as usize].parent;
            }
            line.drain(..).for_each(|run| out[run] = Some(end));
        }
        out.into_iter()
            .map(|end| end.unwrap_or(Stems::NONE))
            .collect()
    }
}

/// The first of the ends each one's wood touches, or hangs on to by others.
fn joined(parting: &Parting) -> Vec<u32> {
    let ends = &parting.ends;
    let mut first: Vec<_> = (0..ends.len() as u32).collect();
    for (k, a) in ends.iter().enumerate() {
        for (l, b) in ends[..k].iter().enumerate() {
            let (from, to) = (first[k], first[l]);
            if from != to && a.centre.distance(b.centre) < a.radius + b.radius {
                let (from, to) = (from.max(to), from.min(to));
                first
                    .iter_mut()
                    .filter(|f| **f == from)
                    .for_each(|f| *f = to);
            }
        }
    }
    first
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mesh, presets::Preset, wind::WOOD_DENSITY, Solid};

    fn drawn(preset: Preset, age: f64) -> Curve {
        let mut family = preset.parameters();
        (family.age, family.skeleton.seed) = (age, 7);
        mesh::drawn(&family).unwrap().curve
    }

    fn sawn(curve: &Curve, height: f64, before: &[f64]) -> Parting {
        let plane = ([0.0, height, 0.0], [0.0, -1.0, 0.0]);
        curve.parting(&Solid::from_world([0.0; 3], 0.0, &[plane]), before)
    }

    fn kg(kg: f64) -> f64 {
        kg / f64::from(WOOD_DENSITY)
    }

    /// Two limbs of this birch leave its trunk below the saw.
    #[test]
    fn a_limb_beside_the_trunk_is_a_stem_of_its_own() {
        let curve = drawn(Preset::SilverBirch, 20.0);
        let parting = sawn(&curve, 1.3, &[]);
        let stems = curve.stems(&parting, &[]);
        assert_eq!(
            [0.0, 1.0, 1e6].map(|least| stems.heavy(kg(least))),
            [4, 3, 1]
        );
        for (run, &stem) in stems.of.iter().enumerate() {
            let kept = parting.kept[run];
            assert_eq!(stem == Stems::NONE, kept == f64::INFINITY, "{run}");
            if kept == f64::NEG_INFINITY {
                let bearer = curve.runs[run].parent as usize;
                assert_eq!(stem, stems.of[bearer], "{run} falls with what bears it");
            }
        }
        let fallen = (0..curve.runs.len()).map(|run| {
            let span = [parting.kept[run], f64::INFINITY];
            curve.bulk(run, span).volume
        });
        let (fallen, sum) = (
            fallen.sum::<f64>(),
            stems.bulk.iter().map(|b| b.volume).sum::<f64>(),
        );
        assert!((fallen - sum).abs() < 1e-9 * fallen);
    }

    /// What an earlier cut took is of no stem of a later one.
    #[test]
    fn wood_that_fell_before_is_no_stem() {
        let curve = drawn(Preset::SilverBirch, 20.0);
        let first = sawn(&curve, 3.5, &[]);
        let crown = curve.stems(&first, &[]);
        let second = sawn(&curve, 1.3, &first.kept);
        let log = curve.stems(&second, &first.kept);
        let runs = crown.of.iter().zip(&log.of).zip(&first.kept);
        for ((&crown, &log), &kept) in runs {
            let whole = kept == f64::NEG_INFINITY;
            assert!(!whole || (crown != Stems::NONE && log == Stems::NONE));
        }
        let at_once = curve.stems(&sawn(&curve, 1.3, &[]), &[]);
        let sum = |s: &Stems| s.bulk.iter().map(|b| b.volume).sum::<f64>();
        let (parts, all) = (sum(&crown) + sum(&log), sum(&at_once));
        assert!((parts - all).abs() < 1e-9 * all, "{parts} of {all}");
    }

    /// The bases of fallen leaves on a palm's trunk are cut along with it.
    #[test]
    fn wood_that_touches_at_the_cut_is_one_stem() {
        let curve = drawn(Preset::DatePalm, 25.0);
        let parting = sawn(&curve, 1.3, &[]);
        assert!(parting.ends.len() > 1);
        assert_eq!(curve.stems(&parting, &[]).bulk.len(), 1);
    }
}
