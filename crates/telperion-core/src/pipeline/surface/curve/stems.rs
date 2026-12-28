//! What falls of a cut tree, by what still holds together: a cut through two
//! limbs side by side lets go of two stems.
use super::{Curve, Parting, Vec3};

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
    /// Of each run the stem it falls with, [`Stems::NONE`] where nothing falls.
    pub of: Vec<u32>,
    /// The wood of each stem.
    pub bulk: Vec<Bulk>,
}

impl Stems {
    pub const NONE: u32 = u32::MAX;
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
    /// One of less than `least` cubic metres falls with the nearest that has
    /// as much, or with the largest where none has.
    pub fn stems(&self, parting: &Parting, before: &[f64], least: f64) -> Stems {
        let ends = &parting.ends;
        let mut of = self.severed_by(parting, before);
        let joined = joined(parting);
        let mut bulk = vec![Bulk::default(); ends.len()];
        for (run, end) in of
            .iter_mut()
            .enumerate()
            .filter(|(_, k)| **k != Stems::NONE)
        {
            *end = joined[*end as usize];
            let stood = before.get(run).copied().unwrap_or(f64::INFINITY);
            let wood = self.bulk(run, [parting.kept[run], stood]);
            bulk[*end as usize] = bulk[*end as usize].with(wood);
        }

        let heavier = |a: &usize, b: &usize| bulk[*b].volume.total_cmp(&bulk[*a].volume);
        let mut stems: Vec<_> = (0..ends.len()).filter(|&k| joined[k] == k as u32).collect();
        stems.sort_by(heavier);
        // The largest is a stem of its own however light it is.
        let light = stems.iter().skip(1).position(|&k| bulk[k].volume < least);
        let own = light.map_or(stems.len(), |k| k + 1);
        // The rank of each stem's first end. A light one takes that of the
        // nearest heavy one, by where the two were cut.
        let mut rank = vec![Stems::NONE; ends.len()];
        for (place, &k) in stems[..own].iter().enumerate() {
            rank[k] = place as u32;
        }
        let of_end = |k: usize| rank[joined[k] as usize];
        let mut near = vec![(f64::INFINITY, Stems::NONE); ends.len()];
        for k in (0..ends.len()).filter(|&k| of_end(k) == Stems::NONE) {
            let own = &mut near[joined[k] as usize];
            for l in (0..ends.len()).filter(|&l| of_end(l) != Stems::NONE) {
                let apart = ends[k].centre.distance(ends[l].centre);
                if apart < own.0 {
                    *own = (apart, of_end(l));
                }
            }
        }
        for (rank, near) in rank.iter_mut().zip(near) {
            *rank = (*rank).min(near.1);
        }
        let mut whole = vec![Bulk::default(); own];
        for &k in &stems {
            let stem = &mut whole[rank[k] as usize];
            *stem = stem.with(bulk[k]);
        }
        // What a stem took on may have brought it past the one before it.
        let mut order: Vec<_> = (0..own).collect();
        order.sort_by(|&a, &b| whole[b].volume.total_cmp(&whole[a].volume));
        let mut place = vec![0; own];
        for (k, &stem) in order.iter().enumerate() {
            place[stem] = k as u32;
        }
        for stem in of.iter_mut().filter(|k| **k != Stems::NONE) {
            *stem = place[rank[*stem as usize] as usize];
        }
        let bulk = order.iter().map(|&stem| whole[stem]).collect();
        Stems { of, bulk }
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
                if gone || parting.kept[at as usize] != f64::NEG_INFINITY {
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
        let stems = curve.stems(&parting, &[], kg(1.0));
        assert_eq!(stems.bulk.len(), 3);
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
        let crown = curve.stems(&first, &[], 0.0);
        let second = sawn(&curve, 1.3, &first.kept);
        let log = curve.stems(&second, &first.kept, 0.0);
        let runs = crown.of.iter().zip(&log.of).zip(&first.kept);
        for ((&crown, &log), &kept) in runs {
            let whole = kept == f64::NEG_INFINITY;
            assert!(!whole || (crown != Stems::NONE && log == Stems::NONE));
        }
        let at_once = curve.stems(&sawn(&curve, 1.3, &[]), &[], 0.0);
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
        assert_eq!(curve.stems(&parting, &[], 0.0).bulk.len(), 1);
    }
}
