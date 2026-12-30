//! Which axes shade makes the trunk hold back, and which are left to the
//! species' own `apicalControl`.
//!
//! Shade at the side strengthens a trunk over its boughs. It says nothing of
//! one bough, so a bough's hold over its own branches stays as it is. Who
//! leads is read from the years an axis was set back at birth: none for a
//! bud that runs on, `relay_pa_frac` of a step for a leader's equal, a whole
//! step for a side branch.
use super::arena::{carries_on, Arena, Segment};
use super::propose::continuation_key;
use super::traits::{ModelConstants, Traits};

/// How one piece of wood stands to the trunk.
#[derive(Debug, Clone, Copy)]
pub struct Hold {
    /// How far its axis is a trunk: 1 for the trunk itself, 0 for a bough.
    pub(super) stem: f64,
    /// The part of its physiological age that wood other than a trunk gave it.
    pub(super) own: f64,
}

impl Hold {
    const TRUNK: Self = Self { stem: 1., own: 0. };

    /// The own part of a branch's age that is born `set_back` here.
    pub(super) fn beyond(self, set_back: f64) -> f64 {
        self.own + set_back.max(0.) * (1. - self.stem)
    }
}

/// The hold of piece `i`. A tree in the open works none out, and there every
/// axis counts as a trunk, which nothing strengthens.
pub(super) fn of(holds: &[Hold], i: usize) -> Hold {
    holds.get(i).copied().unwrap_or(Hold::TRUNK)
}

/// Every living piece's hold, parents first.
pub(super) fn holds(
    arena: &Arena,
    is_main: &[bool],
    traits: &Traits,
    mc: &ModelConstants,
) -> Vec<Hold> {
    let segs = &arena.segs;
    let leads_on = living_ends(segs);
    let step = traits.pa_step_eff(mc).max(mc.eps_div);
    let mut held = vec![Hold::TRUNK; segs.len()];
    for (i, s) in segs.iter().enumerate() {
        if s.parent == u32::MAX || !s.alive() {
            continue;
        }
        let p = s.parent as usize;
        let from = held[p];
        // The highest limb takes the place of a leader that died or was cut.
        let succeeds = is_main[i] && !leads_on[p];
        held[i] = if succeeds || carries_on(&segs[p], s) {
            from
        } else {
            let set_back = s.pa - bud_age(segs, p, s.birth_year);
            let equal = mc.relay_pa_frac;
            let borne = ((set_back / step - equal) / (1. - equal)).clamp(0., 1.);
            let share = f64::from(s.recruitment) / f64::from(segs[p].recruitment).max(mc.eps_div);
            Hold {
                stem: from.stem * (1. - borne) * share.clamp(0., 1.),
                own: from.beyond(set_back),
            }
        };
    }
    held
}

/// The age of the bud on `segs[p]` that broke in `year`. A side bud breaks on
/// the piece its bearer made that same year, and is as old as the piece before.
fn bud_age(segs: &[Segment], p: usize, year: u16) -> f64 {
    let bearer = &segs[p];
    if bearer.birth_year == year && bearer.parent != u32::MAX {
        segs[bearer.parent as usize].pa
    } else {
        bearer.pa
    }
}

/// Whether the axis through each piece still ends in its own living apex. A
/// sprout on a stump is none: it may repeat the leader that was cut, but a side
/// branch above it leads.
fn living_ends(segs: &[Segment]) -> Vec<bool> {
    let mut ends: Vec<bool> = segs.iter().map(Segment::terminal_alive).collect();
    for i in (1..segs.len()).rev() {
        let s = &segs[i];
        if !ends[i] || !s.alive() || s.parent == u32::MAX {
            continue;
        }
        let p = s.parent as usize;
        ends[p] |= s.key == continuation_key(segs[p].key, s.birth_year);
    }
    ends
}
