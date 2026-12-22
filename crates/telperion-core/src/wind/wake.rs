//! The branches past a tree's own limbs (`pushing-moves-branches-not-only-twigs`).
//! Each sleeps on the nearest limb that bears it and is drawn by that limb's
//! pose. A contact that reaches one wakes it, and every branch between it and
//! that limb: it gets a hinge at its own base, bends there by its own wood,
//! and goes back to sleep once it is at rest where its bearer would draw it.
//! So a brush moves as many branches as it touches, and wind and a tree at
//! rest cost what its own limbs do.
use super::{
    branch::{Branch, Branches, NONE},
    contact::{self, Contact, NEWTONS},
    math::{clamp_vec, Quat, V3},
    rig::Wood,
    twig::{self, Twig},
    Limb, LimbPose, TwigPose, WindSolver,
};
use crate::surface::Curve;

/// What a branch needs once it wakes and its wood is no longer at hand.
#[derive(Clone, Copy, Debug, Default)]
struct Asleep {
    give: f32,
    core: f32,
}

/// Every branch of a tree and the limb each is drawn by.
#[derive(Debug)]
pub(super) struct Crown {
    branches: Vec<Branch>,
    of_run: Vec<u32>,
    asleep: Vec<Asleep>,
    /// The limb that draws each branch now, and the one that does at rest.
    rides: Vec<[u32; 2]>,
    /// Whether `rides` changed since `WindSolver::take_rides` last gave it.
    moved: bool,
    wood: Wood,
    seen: Vec<Seen>,
}

/// A branch the contacts may reach, and where in `Crown::seen` its bearer is.
#[derive(Debug)]
struct Seen {
    branch: u32,
    bearer: u32,
    reached: bool,
}

impl Crown {
    /// `limb_of` names each branch's limb at rest.
    pub(super) fn new(curve: &Curve, all: Branches, limb_of: Vec<u32>, wood: Wood) -> Self {
        let mut asleep = vec![Asleep::default(); all.list.len()];
        for i in (0..asleep.len()).filter(|&i| all.list[i].bends) {
            asleep[i] = Asleep {
                give: NEWTONS / wood.youngs * all.slack(curve, i),
                core: all.core(curve, i),
            };
        }
        Self {
            branches: all.list,
            of_run: all.of_run,
            asleep,
            rides: limb_of.into_iter().map(|limb| [limb; 2]).collect(),
            moved: true,
            wood,
            seen: Vec::new(),
        }
    }

    /// Marks in `seen` every sleeping branch some contact reaches where the
    /// tree stands now and every branch that bears it, each after its bearer.
    /// A twig does not count: its bearer's twig flex bends it. Whether there is
    /// any.
    fn look(&mut self, limbs: &[Limb], contacts: &[Contact]) -> bool {
        let see = |branch, bearer| Seen {
            branch,
            bearer,
            reached: false,
        };
        self.seen.clear();
        let ground = self.branches.iter().take_while(|b| b.parent == NONE);
        self.seen
            .extend((0..ground.count()).map(|b| see(b as u32, NONE)));
        let mut at = 0;
        while at < self.seen.len() {
            let id = self.seen[at].branch;
            let b = &self.branches[id as usize];
            let limb = &limbs[self.rides[id as usize][0] as usize];
            let awake = limb.branch == id;
            let base = if awake {
                limb.base_world
            } else {
                limb.carry(b.pivot).0
            };
            if contact::near(contacts, base, V3::ZERO, b.reach) {
                self.seen[at].reached = b.bends && !awake && {
                    let chord = limb.carry(b.tip()).0.sub(base);
                    contact::near(contacts, base, chord, 0.0)
                };
                let stirs = |&k: &u32| {
                    let k = &self.branches[k as usize];
                    k.bears || k.bends
                };
                let kids = (b.kids..b.kids + b.borne).filter(stirs);
                self.seen.extend(kids.map(|k| see(k, at as u32)));
            }
            at += 1;
        }
        let mut any = false;
        for i in (0..self.seen.len()).rev() {
            let Seen {
                bearer, reached, ..
            } = self.seen[i];
            any |= reached;
            if reached && bearer != NONE {
                self.seen[bearer as usize].reached = true;
            }
        }
        any
    }

    fn awake(&self, limbs: &[Limb], branch: u32) -> bool {
        limbs[self.rides[branch as usize][0] as usize].branch == branch
    }

    /// The limb that draws what bears `branch`: on the ground the first, which
    /// draws every stem that is no limb of its own.
    fn bearer(&self, branch: usize) -> u32 {
        match self.branches[branch].parent {
            NONE => 0,
            p => self.rides[p as usize][0],
        }
    }

    /// Points every branch at its own limb, or at its bearer's.
    fn ride(&mut self, limbs: &[Limb]) {
        self.moved = true;
        self.rides.iter_mut().for_each(|r| r[0] = NONE);
        for (i, limb) in limbs.iter().enumerate() {
            self.rides[limb.branch as usize][0] = i as u32;
        }
        for i in 0..self.branches.len() {
            if self.rides[i][0] == NONE {
                self.rides[i][0] = self.bearer(i);
            }
        }
    }
}

impl Limb {
    /// Where this limb carries the rest point `at` of its wood and the turn
    /// it makes there, as the shaders draw them, and how far along it is.
    pub(super) fn carry(&self, at: V3) -> (V3, Quat, f32) {
        let rel = at.sub(self.pivot);
        let proj = rel.dot(self.dir);
        let along = if self.ground_anchor { at.1 } else { proj };
        let s = (along * self.inv_len).clamp(0.0, 1.0);
        let axial = self.dir.scale(proj);
        let off = rel.sub(axial);
        let q_chord = Quat::from_rotvec(self.bend.scale(0.5 * s));
        let q_tan = Quat::from_rotvec(self.bend.scale(s));
        let local = q_chord.rotate(axial).add(q_tan.rotate(off));
        let world = self.base_world.add(self.base_quat.rotate(local));
        (world, self.base_quat.mul(q_tan).normalize(), s)
    }

    /// The bend that lays this limb's tip toward where its bearer's `pose`
    /// and the lag of its bearer's `twigs` would draw it asleep, from the base
    /// it stands on now. A chord turns half its bend.
    fn ridden(&self, pose: &LimbPose, twigs: &TwigPose) -> V3 {
        if pose.bend[..3] == [0.0; 3] && twigs.whip == [0.0; 3] {
            return V3::ZERO;
        }
        let tip = self.pivot.add(self.dir.scale(1.0 / self.inv_len));
        let (tip, _) = twig::flex(pose, twigs, &[], [tip.0, tip.1, tip.2]);
        let chord = V3(tip[0], tip[1], tip[2]).sub(self.base_world);
        let chord = self.base_quat.conj().rotate(chord);
        let axis = self.dir.cross(chord);
        let sine = axis.len();
        if sine <= 1e-6 * chord.len() {
            return V3::ZERO;
        }
        axis.scale(2.0 * sine.atan2(self.dir.dot(chord)) / sine)
    }
}

impl WindSolver {
    /// A solver whose every branch bends where a contact presses it, for a
    /// renderer that reads `rides`: the wood and leaves are drawn under their
    /// branch (`run_to_branch`, `take_lazy_maps`), and `poses` has a row more
    /// for each branch awake. It is brushed and blown, not cut: strikes and
    /// `isolate_limbs` know the tree's own limbs only.
    pub fn waking() -> Self {
        Self {
            waking: true,
            ..Self::default()
        }
    }

    /// The branch each run of the tree's wood belongs to, on a `waking`
    /// solver; none on another.
    pub fn run_to_branch(&self) -> &[u32] {
        self.crown.as_ref().map_or(&[], |c| &c.of_run)
    }

    /// How many branches `run_to_branch` and the lazy maps may name, on a
    /// `waking` solver.
    pub fn branch_count(&self) -> usize {
        self.crown.as_ref().map_or(0, |c| c.branches.len())
    }

    /// Each branch's row of `poses` now, and its row at rest, on a `waking`
    /// solver whose rides changed since the last call.
    pub fn take_rides(&mut self) -> Option<&[[u32; 2]]> {
        let crown = self.crown.as_deref_mut()?;
        std::mem::take(&mut crown.moved).then_some(&crown.rides[..])
    }

    /// The row of `poses` that draws `run` now.
    pub fn limb_of(&self, run: usize) -> u32 {
        match &self.crown {
            Some(crown) => crown.rides[crown.of_run[run] as usize][0],
            None => self.run_to_limb[run],
        }
    }

    /// Gives each sleeping branch a contact reaches a hinge of its own.
    pub(super) fn wake(&mut self) {
        if self.contacts.is_empty() {
            return;
        }
        let Some(mut crown) = self.crown.take() else {
            return;
        };
        if crown.look(&self.limbs, &self.contacts) {
            for i in 0..crown.seen.len() {
                let Seen {
                    branch, reached, ..
                } = crown.seen[i];
                if !reached || crown.awake(&self.limbs, branch) {
                    continue;
                }
                let id = branch as usize;
                crown.rides[id][0] = if crown.branches[id].bends {
                    self.rouse(&crown, id);
                    self.limbs.len() as u32 - 1
                } else {
                    crown.bearer(id)
                };
            }
            crown.ride(&self.limbs);
        }
        self.crown = Some(crown);
    }

    /// The hinge of the sleeping `branch`, whose bearer is awake: it starts
    /// where its bearer draws it, moving with that.
    fn rouse(&mut self, crown: &Crown, branch: usize) {
        let b = &crown.branches[branch];
        let bearer = crown.bearer(branch);
        let (mut limb, mut pose) = Limb::hinge(branch, b, bearer, crown.wood);
        let on = bearer as usize;
        (limb.base_world, limb.base_quat, _) = self.limbs[on].carry(b.pivot);
        limb.ride = limb.ridden(&self.poses[on], &self.twig_poses[on]);
        limb.bend = limb.ride;
        limb.give = crown.asleep[branch].give;
        limb.draw(&mut pose, self.poses[on].base_world[3]);
        let borne = &crown.branches[b.kids as usize..(b.kids + b.borne) as usize];
        self.twigs.push(Twig::new(limb.omega0, crown.wood.scale));
        self.twig_poses.push(TwigPose {
            core: crown.asleep[branch].core,
            reach: borne.iter().map(|k| k.reach).fold(0.0, f32::max),
            ..TwigPose::default()
        });
        self.limbs.push(limb);
        self.poses.push(pose);
    }

    /// One step of the woken limb `i`: it leans on its bearer's motion, and a
    /// contact bends it from there. Whether one reaches it.
    pub(super) fn step_woken(&mut self, i: usize, dt: f32) -> bool {
        let (before, rest) = self.limbs.split_at_mut(i);
        let limb = &mut rest[0];
        let bearer = limb.parent as usize;
        (limb.base_world, limb.base_quat, _) = before[bearer].carry(limb.pivot);
        let ride = limb.ridden(&self.poses[bearer], &self.twig_poses[bearer]);
        limb.bend = limb.bend.add(ride.sub(limb.ride));
        limb.ride = ride;

        let pushed = limb.pressed(&self.contacts, limb.give);
        let target = pushed.map_or(V3::ZERO, |m| contact::saturate(V3::ZERO, m, limb.max_rad));
        let own = limb.bend.sub(ride);
        limb.swing(ride.add(target), limb.omega0, dt);
        let swung = clamp_vec(limb.bend.sub(ride), limb.max_rad * 1.25);
        limb.bend = ride.add(swung);

        // Its twigs lag its own motion, for what it rides has their bearer's
        // lag in it, and its leaves flutter in its bearer's gust.
        let whip = self.twigs[i].step(twig::rate(swung.sub(own), dt), dt);
        self.twig_poses[i].whip = [whip.0, whip.1, whip.2];
        let gust = self.poses[bearer].base_world[3];
        limb.draw(&mut self.poses[i], gust);
        pushed.is_some()
    }

    /// Puts the woken limbs that are back where their bearer would draw them,
    /// bear no limb still awake and feel no contact back to sleep.
    pub(super) fn lull(&mut self) {
        let own = self.own;
        if self.limbs.len() == own {
            return;
        }
        let mut stays = vec![false; self.limbs.len() - own];
        for i in (own..self.limbs.len()).rev() {
            let limb = &self.limbs[i];
            let off = limb.bend.sub(limb.ride);
            let still = off.len_sq() < 1e-8 && limb.vel.len_sq() < 1e-6 && self.twigs[i].quiet();
            let rung = || {
                let span = limb.dir.scale(1.0 / limb.inv_len);
                let reach = self.twig_poses[i].reach;
                self.ring.rings(limb.base_world, span, reach)
            };
            stays[i - own] |= limb.held > 0.0 || !still || rung();
            if stays[i - own] && limb.parent as usize >= own {
                stays[limb.parent as usize - own] = true;
            }
        }
        if stays.iter().all(|&s| s) {
            return;
        }
        let mut now = vec![NONE; stays.len()];
        let mut to = own;
        for from in (own..self.limbs.len()).filter(|&i| stays[i - own]) {
            now[from - own] = to as u32;
            self.limbs.swap(to, from);
            self.twigs.swap(to, from);
            self.poses.swap(to, from);
            self.twig_poses.swap(to, from);
            let parent = &mut self.limbs[to].parent;
            if *parent as usize >= own {
                *parent = now[*parent as usize - own];
            }
            to += 1;
        }
        self.sleep_past(to);
    }

    /// Drops every limb past the first `kept`.
    pub(super) fn sleep_past(&mut self, kept: usize) {
        if self.limbs.len() == kept {
            return;
        }
        self.limbs.truncate(kept);
        self.twigs.truncate(kept);
        self.poses.truncate(kept);
        self.twig_poses.truncate(kept);
        if let Some(crown) = &mut self.crown {
            crown.ride(&self.limbs);
        }
    }
}
