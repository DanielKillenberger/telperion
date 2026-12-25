//! The sway of the near trees, stepped away from the page's thread.
//!
//! A near tree's solver steps in the renderer by default. Once a caller sends
//! the near wind away (`send_near_wind_away`), a streamed tree's solver only
//! holds its limbs at rest here, and `NearWindSolvers`, on any other thread,
//! steps it: after the wind clock moved, `near_wind_request` names every near
//! tree's wind and contacts in one message, and what comes back
//! (`near_wind_reply`) is drawn from the next picture on, one picture late.
//! That picture, its shadows and all asked about it share the one pose. At
//! most one request is under way; a late one covers the whole time since the
//! last (`WindSolver::catch_up`), so the sway never runs slow.

use crate::{
    device::Result,
    forest::{contact::local_contacts, renderer::ForestRenderer},
    wind::{Drive, LimbPose, TwigPose, WindSolver},
};

mod solvers;
mod wire;
pub use solvers::NearWindSolvers;
use wire::Request;

/// One near tree's sway: a solver that steps here, or one that stays at rest
/// under the poses its twin elsewhere sent.
pub(crate) struct SlotWind {
    solver: WindSolver,
    /// When its poses are of, on the clock of its own gusts.
    pub(crate) time: f32,
    away: Option<Away>,
}

/// What ties a sway to its twin in the solvers' thread.
struct Away {
    /// No two sways share one, so no late answer meets another tree.
    generation: u32,
    /// The request that carried the limbs; `None` until one does, and again
    /// once the tree went to rest. No earlier answer counts.
    since: Option<u32>,
    /// The last request that named this sway: its twin is kept only so long.
    last: u32,
    posed: Option<Posed>,
}

#[derive(Default)]
struct Posed {
    poses: Vec<LimbPose>,
    twigs: Vec<TwigPose>,
    touched: bool,
    moved: bool,
}

impl SlotWind {
    pub(crate) fn here(solver: WindSolver) -> Self {
        Self {
            solver,
            time: 0.0,
            away: None,
        }
    }

    fn send_away(&mut self, generation: u32) {
        self.away = Some(Away {
            generation,
            since: None,
            last: 0,
            posed: None,
        });
    }

    pub(crate) fn away(&self) -> bool {
        self.away.is_some()
    }

    fn posed(&self) -> Option<&Posed> {
        self.away.as_ref()?.posed.as_ref()
    }

    /// Whether an answer to request `serial` for `generation` is this sway's:
    /// of its own twin, and stepped since the limbs were last sent.
    fn takes(&self, generation: u32, serial: u32) -> bool {
        self.away.as_ref().is_some_and(|away| {
            // Serials wrap: later is less than half the way round.
            let stepped = |since: u32| serial.wrapping_sub(since) <= u32::MAX / 2;
            away.generation == generation && away.since.is_some_and(stepped)
        })
    }

    /// The solver, for what never moves: its limbs and how they join.
    pub(crate) fn limbs(&self) -> &WindSolver {
        &self.solver
    }

    pub(crate) fn poses(&self) -> &[LimbPose] {
        self.posed().map_or(self.solver.poses(), |p| &p.poses)
    }

    pub(crate) fn twigs(&self) -> &[TwigPose] {
        self.posed().map_or(self.solver.twigs(), |p| &p.twigs)
    }

    pub(crate) fn touched(&self) -> bool {
        self.posed().map_or(self.solver.touched(), |p| p.touched)
    }

    pub(crate) fn contact_moved(&self) -> bool {
        self.posed()
            .map_or(self.solver.contact_moved(), |p| p.moved)
    }

    /// Back to rest, unless a contact still moves the limbs. Whether that
    /// changed the poses.
    pub(crate) fn calm(&mut self) -> bool {
        let moved = self.contact_moved();
        let Some(away) = &mut self.away else {
            return self.solver.calm();
        };
        if moved {
            return false;
        }
        away.since = None;
        away.posed.take().is_some()
    }

    /// Steps a sway that steps here (`WindSolver::drive`). One stepped away
    /// keeps the clock of its poses, and only at rest takes `now`'s.
    pub(crate) fn drive(&mut self, now: Drive) -> bool {
        if self.away() {
            if self.posed().is_none() {
                self.time = pose_time(&now);
            }
            return false;
        }
        self.time = pose_time(&now);
        self.solver.drive(now)
    }
}

/// The clock a tree's organs read beside its poses: that of its own gusts.
fn pose_time(now: &Drive) -> f32 {
    if now.strength > 0.0 {
        now.seconds - now.lag
    } else {
        now.seconds
    }
}

/// The requests to the solvers' thread and what came back.
#[derive(Default)]
pub(crate) struct NearWind {
    generations: u32,
    serial: u32,
    /// The clock the last request was of.
    asked: Option<f32>,
    under_way: bool,
    /// An answer waiting for the next picture.
    answer: Option<Vec<u8>>,
}

impl ForestRenderer {
    /// From here on the sway of each streamed tree that comes near is stepped
    /// by a `NearWindSolvers` the caller keeps, on whatever thread it likes:
    /// after each `set_wind_time` it carries `near_wind_request` there and the
    /// answer back to `near_wind_reply`.
    pub fn send_near_wind_away(&mut self) {
        self.near_wind.get_or_insert_default();
    }

    /// Sends the sway of the tree on its way in away, where they step there.
    pub(super) fn part_staged_wind(&mut self) {
        if let Some((near, item)) = self.near_wind.as_mut().zip(self.hero_pool.staged.as_mut()) {
            near.generations = near.generations.wrapping_add(1);
            item.wind.send_away(near.generations);
        }
    }

    /// Whether anything makes near tree `id` leave its rest.
    pub(super) fn sways(&self, id: usize) -> bool {
        self.scene.row().wind_strength > 0.0
            || !self.felling.pressing(id, &self.contacts).is_empty()
    }

    /// The staged tree's pose is there, or it needs none yet.
    pub(super) fn staged_is_posed(&self) -> bool {
        self.hero_pool.staged.as_ref().is_some_and(|item| {
            !item.wind.away() || item.wind.posed().is_some() || !self.sways(item.tree_id)
        })
    }

    /// What the solvers' thread must answer for the wind clock's new time, or
    /// `None` while an answer is still out or nothing asks for one.
    pub fn near_wind_request(&mut self) -> Result<Option<Vec<u8>>> {
        let due = self.near_wind_due();
        let near = self.near_wind.as_mut();
        let Some(near) = near.filter(|near| due && !near.under_way) else {
            return Ok(None);
        };
        let before = near.serial;
        near.serial = before.wrapping_add(1);
        (near.asked, near.under_way) = (Some(self.wind_time), true);
        let mut request = Request::new(near.serial, self.wind_time);
        let row = *self.scene.row();
        let windy = row.wind_strength > 0.0;
        for (id, wind) in self.hero_pool.away_winds() {
            let contacts = self.felling.pressing(id, &self.contacts);
            if !windy && contacts.is_empty() && !wind.touched() {
                continue;
            }
            let tree = &self.trees[id];
            let contacts = local_contacts(&tree.placement, contacts);
            let SlotWind { solver, away, .. } = wind;
            let Some(away) = away else { continue };
            // A twin the last request did not name is gone.
            if away.last != before {
                away.since = None;
            }
            let limbs = away.since.is_none().then(|| solver.rig());
            away.since.get_or_insert(near.serial);
            away.last = near.serial;
            let now = Drive {
                contacts: &contacts,
                ..tree.hero_drive(&row, self.wind_time)
            };
            request.push(away.generation, &now, limbs.as_deref().unwrap_or_default())?;
        }
        Ok(Some(request.finish()))
    }

    /// Whether the clock moved, or a near tree appeared, since the last
    /// request, with a tree that sways to ask for.
    fn near_wind_due(&mut self) -> bool {
        let Some(near) = &self.near_wind else {
            return false;
        };
        let (serial, moved) = (near.serial, near.asked != Some(self.wind_time));
        let windy = self.scene.row().wind_strength > 0.0;
        let (felling, contacts) = (&self.felling, &self.contacts);
        self.hero_pool.away_winds().any(|(id, wind)| {
            let sways = windy || wind.touched() || !felling.pressing(id, contacts).is_empty();
            let asked = |away: &Away| away.since.is_some() && away.last == serial;
            sways && (moved || !wind.away.as_ref().is_some_and(asked))
        })
    }

    /// Takes the answer to the request under way; the next picture draws it.
    pub fn near_wind_reply(&mut self, answer: Vec<u8>) -> Result<()> {
        let Some(near) = &mut self.near_wind else {
            return Err(wire::refused("no near wind was sent away"));
        };
        let serial = wire::serial_of(&answer)?;
        if !near.under_way || serial != near.serial {
            return Err(wire::refused("an answer to no request under way"));
        }
        (near.under_way, near.answer) = (false, Some(answer));
        Ok(())
    }

    /// Whether the next picture draws every near tree posed for exactly the
    /// wind clock's time, as a repeatable still needs: carry requests and
    /// answers until it does.
    pub fn near_wind_settled(&mut self) -> bool {
        self.near_wind.as_ref().is_none_or(|near| !near.under_way) && !self.near_wind_due()
    }

    /// Puts the waiting answer onto the near trees, at the start of a picture.
    pub(super) fn pose_near_trees(&mut self) -> Result<()> {
        let Some(near) = &mut self.near_wind else {
            return Ok(());
        };
        let Some(answer) = near.answer.take() else {
            return Ok(());
        };
        let serial = wire::serial_of(&answer)?;
        let windy = self.scene.row().wind_strength > 0.0;
        let mut changed = false;
        for sway in wire::read_answer(&answer)? {
            let mut winds = self.hero_pool.away_winds();
            let twin = winds.find(|(_, wind)| wind.takes(sway.generation, serial));
            // A tree gone since, or one at rest since, takes no late answer.
            let Some((id, wind)) = twin else { continue };
            sway.pose(wind)?;
            let pressed = !self.felling.pressing(id, &self.contacts).is_empty();
            if !windy && !pressed && !wind.touched() {
                wind.calm();
            }
            changed = true;
        }
        if changed {
            self.wind_revision = self.wind_revision.wrapping_add(1);
        }
        Ok(())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
