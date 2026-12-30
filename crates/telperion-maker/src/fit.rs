//! Which start a species is fitted from, and the fit itself.
use std::collections::BTreeSet;

use telperion_core::Family;

use super::aims::{self, read, Aim};
use super::free::twigs;
use super::starts::Start;
use super::sweep::{self, Row, Sweep};
use super::{alike, solve, Hands, Maker, Making, FIRST, PROOF, SEEDS};
use crate::measure::Flat;
use crate::reply::{refuse, Stop};

/// What was solved, and what it keeps of its start.
pub type Fit = (solve::Solved, Vec<Aim>);
/// The shares of a start, and the tree they make.
pub type Entry = (Vec<(String, f64)>, Family);

/// Each start of a mix is tried for this part of the first fit's time.
const HEATS: f64 = 5.0;

/// Where young side shoots aim at most, as radians above level, and the least
/// lead the leader keeps over them, in a start with its limbs opened. The
/// presets fitted by hand hold about these. Fits had driven the first to 1.1 to
/// 1.5 for a narrow crown, which a leader does without standing the limbs up.
const OPEN: f64 = 0.4;
const LED: f64 = 0.3;

/// Opens the side shoots of `family` where its lowest limbs, as `grown`, stand
/// steeper than `aims` ask. A fit alone hardly comes back from there.
fn open(family: &mut Family, aims: &[Aim], grown: &Flat) {
    let low = aims.iter().find(|a| a.name == "limb_low_deg");
    let is = low.and_then(|a| read(grown, &a.name));
    if low.zip(is).is_some_and(|(asked, is)| is < asked.low) {
        let form = &mut family.traits.form;
        form.lateral_angle_target = form.lateral_angle_target.min(OPEN);
        form.apical_control = form.apical_control.max(LED);
    }
}

/// The sweeps of the starts named, each with its share.
pub fn known<'a>(starts: &'a [Start], from: &[(String, f64)]) -> Vec<(f64, &'a Sweep)> {
    let total: f64 = from.iter().map(|(_, w)| w).sum();
    let of = |(id, w): &(String, f64)| {
        let start = starts.iter().find(|s| s.id == *id)?;
        Some((w / total, start.sweep.get()?))
    };
    from.iter().filter_map(of).collect()
}

/// A start tried, and how far it stayed from what the species is asked.
struct Tried {
    cost: f64,
    entry: Entry,
    age: f64,
    heavy: bool,
    kept: Vec<Aim>,
}

impl<H: Hands> Maker<'_, H> {
    /// Fits the best of the `entries`. Between two trees of unlike build may
    /// stand one of neither's, all whips, which no solving mends: so a mix is
    /// tried beside each of its parts, and what comes nearest goes on.
    pub async fn best(&self, making: &mut Making, mut entries: Vec<Entry>) -> Result<Fit, Stop> {
        let none = BTreeSet::new();
        if entries.len() == 1 {
            let (from, family) = entries.remove(0);
            making.set.from = from;
            return self.fitted(making, family, &none, None, FIRST).await;
        }
        let heat = FIRST / HEATS;
        let left = (FIRST - heat * entries.len() as f64).max(heat);
        let (mut stood, mut refused) = (Vec::new(), None);
        for entry in entries {
            match self.tried(making, entry, heat).await {
                Ok(tried) => stood.push(tried),
                Err(why) => refused = Some(why),
            }
        }
        let first = stood.into_iter().min_by(|a, b| a.cost.total_cmp(&b.cost));
        let Some(first) = first else {
            return Err(refused.expect("a start was tried"));
        };
        let (from, family) = first.entry;
        (making.set.from, making.set.age, making.set.heavy) = (from, first.age, first.heavy);
        self.fitted(making, family, &none, Some(first.kept), left)
            .await
    }

    /// Fits one of several entries for `heat` seconds.
    async fn tried(
        &self,
        making: &mut Making,
        (from, family): Entry,
        heat: f64,
    ) -> Result<Tried, Stop> {
        making.set.from.clone_from(&from);
        let none = BTreeSet::new();
        let fit = self.fitted(making, family, &none, None, heat);
        let (solved, kept) = fit.await?;
        // What else a tree keeps differs from start to start.
        let whole = kept
            .iter()
            .filter(|a| ["shoots", "sky"].contains(&&*a.name));
        let told = |a: &&Aim| making.aims.iter().any(|b| b.name == a.name);
        let all = making.aims.iter().chain(whole.filter(|a| !told(a)));
        let cost = all.map(|a| a.cost(read(&solved.metrics, &a.name).map(|v| a.stand(v))));
        Ok(Tried {
            cost: cost.sum(),
            entry: (from, solved.family),
            age: making.set.age,
            heavy: making.set.heavy,
            kept,
        })
    }

    /// The rows a measure may move: with the twigs `kept`, none of theirs.
    pub fn free(&self, kept: bool) -> Vec<Row> {
        let free = |r: &&Row| !(kept && twigs(r.entry.path()));
        self.shelf.rows.iter().filter(free).cloned().collect()
    }

    /// Solves the measures from `family`, and what it keeps of its start: a
    /// tree fresh from there keeps what it measures at this age, unsolved, or
    /// at one it is well in leaf at.
    pub async fn fitted(
        &self,
        making: &mut Making,
        mut family: Family,
        held: &BTreeSet<String>,
        kept: Option<Vec<Aim>>,
        time: f64,
    ) -> Result<Fit, Stop> {
        let known = known(&self.shelf.starts, &making.set.from);
        let fronds = family.canopy.rosette_fronds > 0.0;
        // Where nothing was moved by hand yet, the other starts tell of builds too.
        let fresh = kept.is_none() && time == FIRST;
        let mut aims = making.aims.clone();
        let mut at_start = async || -> Result<Vec<Aim>, Stop> {
            let heavy = known.iter().any(|(_, s)| s.heavy);
            let size = known.iter().map(|(_, s)| sweep::nodes(&s.base));
            let size = size.fold(1.0, f64::max);
            let leafy = sweep::leafy(family.clone(), heavy, size, self.hands).await;
            let why = || refuse("build-refused", "the start does not grow at this age");
            let (aged, mut grown, heavy) = leafy.ok_or_else(why)?;
            // A tree between two may throw whips neither has.
            let of = |s: &Sweep| s.base.get("crown_shoot_share").copied().flatten();
            let most = known.iter().filter_map(|(_, s)| of(s)).reduce(f64::max);
            if let Some(Some(is)) = grown.get_mut("crown_shoot_share") {
                *is = is.min(most.unwrap_or(*is));
            }
            (making.set.heavy, making.set.age) = (heavy, aged.age);
            open(&mut family, &aims, &grown);
            let mut kept = aims::kept(&grown, &aims);
            kept.push(alike::aim());
            Ok(kept)
        };
        let kept = match kept {
            Some(kept) => kept,
            None => at_start().await?,
        };
        family.age = making.set.age;
        // A heavy tree's time is better spent on its own rows, and a species
        // leans on its own earlier tree only where it was named.
        let others: Vec<&Family> = (self.shelf.starts.iter())
            .filter(|s| s.id != making.slug)
            .map(|s| &s.family)
            .filter(|f| fresh && !making.set.heavy && (f.canopy.rosette_fronds > 0.0) == fronds)
            .collect();
        let untold = |k: &&Aim| !making.aims.iter().any(|a| a.name == k.name);
        aims.extend(kept.iter().filter(untold).cloned());
        let rows = self.free(making.set.twigs_kept);
        let heavy = making.set.heavy;
        // A heavy tree's rounds take several times as long.
        let time = time * if heavy { 3.0 } else { 1.0 };
        let (at, seeds) = (self.hands.now(), &SEEDS[..2]);
        let solved = solve::solve(
            &family, &aims, &rows, &known, &others, held, seeds, &PROOF, heavy, self.hands, time,
        );
        let solved = solved.await;
        making.book("solve", self.hands.now() - at);
        let solved = solved.map_err(|why| refuse("build-refused", why))?;
        Ok((solved, kept))
    }
}

#[cfg(test)]
mod tests {
    use telperion_core::params;

    use super::*;

    #[test]
    fn a_start_whose_lowest_limbs_stand_too_steep_is_opened_and_no_other() {
        let mut steep = params::by_identity("silver-birch").unwrap();
        let form = &mut steep.traits.form;
        (form.lateral_angle_target, form.apical_control) = (1.3, 0.05);
        let asked = |low: f64| Aim {
            name: "limb_low_deg".into(),
            low,
            high: low + 30.0,
            weight: 1.0,
            from: String::new(),
            estimate: false,
        };
        let grown = Flat::from([("limb_angle_deg.low".to_string(), Some(30.0))]);
        let shoots = |aims: &[Aim]| {
            let mut family = steep.clone();
            open(&mut family, aims, &grown);
            let form = family.traits.form;
            (form.lateral_angle_target, form.apical_control)
        };
        assert_eq!(shoots(&[asked(45.0)]), (OPEN, LED));
        assert_eq!(shoots(&[asked(10.0)]), (1.3, 0.05));
        assert_eq!(shoots(&[]), (1.3, 0.05));
    }
}
