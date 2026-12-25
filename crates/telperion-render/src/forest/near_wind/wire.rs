//! The two messages between a page and the thread its near trees sway on.

use crate::{
    device::{RenderError, Result},
    forest::wire::{read_array, write_array, Reader, Writer},
    wind::{Contact, Drive, LimbPose, TwigPose},
};

use super::{pose_time, Posed, SlotWind};

/// The answer's flags: contacts still act on a tree, and moved its limbs.
const TOUCHED: u32 = 1;
const MOVED: u32 = 2;

pub(super) fn refused(what: &str) -> RenderError {
    RenderError::InvalidInput(format!("near wind: {what}"))
}

/// A request being written: its serial and clock, then each tree.
pub(super) struct Request {
    w: Writer,
}

impl Request {
    pub(super) fn new(serial: u32, seconds: f32) -> Self {
        let mut w = Writer::new(4096);
        w.u32(serial);
        w.f32(seconds);
        Self { w }
    }

    /// Names one tree's sway and what drives it, with its `limbs` at rest
    /// where the solvers do not hold them yet.
    pub(super) fn push(&mut self, generation: u32, now: &Drive, limbs: &[u8]) -> Result<()> {
        let w = &mut self.w;
        w.u32(generation);
        for value in [now.lag, now.strength, now.direction_rad, now.gust] {
            w.f32(value);
        }
        w.len(now.contacts.len())?;
        for value in now.contacts.iter().flat_map(Contact::parts) {
            w.f64(value);
        }
        write_array(w, limbs)
    }

    pub(super) fn finish(self) -> Vec<u8> {
        self.w.out
    }
}

/// One tree of a request as the solvers read it.
pub(super) struct Order<'a> {
    pub(super) generation: u32,
    pub(super) now: Drive<'a>,
    pub(super) limbs: Vec<u8>,
}

/// Hands each tree of `request` to `step`, in order.
pub(super) fn read_request(
    request: &[u8],
    mut step: impl FnMut(Order<'_>) -> Result<()>,
) -> Result<()> {
    let mut r = Reader::new(request);
    r.u32()?;
    let seconds = r.f32()?;
    let mut contacts = Vec::new();
    while r.remaining() > 0 {
        let generation = r.u32()?;
        let [lag, strength, direction_rad, gust] = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
        contacts.clear();
        for _ in 0..r.count(size_of::<[f64; 7]>())? {
            let mut parts = [0.0; 7];
            for part in &mut parts {
                *part = r.f64()?;
            }
            contacts.push(Contact::from_parts(parts)?);
        }
        step(Order {
            generation,
            limbs: read_array(&mut r)?,
            now: Drive {
                seconds,
                lag,
                strength,
                direction_rad,
                gust,
                contacts: &contacts,
            },
        })?;
    }
    Ok(())
}

/// Writes the sway of one tree after `now` into an answer, which begins with
/// its request's serial.
pub(super) fn write_sway(
    w: &mut Writer,
    generation: u32,
    now: &Drive,
    solver: &crate::wind::WindSolver,
) -> Result<()> {
    w.u32(generation);
    w.f32(pose_time(now));
    w.u32(u32::from(solver.touched()) * TOUCHED | u32::from(solver.contact_moved()) * MOVED);
    write_array(w, solver.poses())?;
    write_array(w, solver.twigs())
}

/// The serial a request begins with.
pub(super) fn serial_of(message: &[u8]) -> Result<u32> {
    Reader::new(message).u32()
}

/// One tree of an answer.
pub(super) struct Answered {
    pub(super) generation: u32,
    time: f32,
    posed: Posed,
}

impl Answered {
    /// Poses `wind`, whose twin this is of.
    pub(super) fn pose(self, wind: &mut SlotWind) -> Result<()> {
        if self.posed.poses.len() != wind.solver.poses().len()
            || self.posed.twigs.len() != wind.solver.twigs().len()
        {
            return Err(refused("an answer of another tree's limbs"));
        }
        wind.time = self.time;
        if let Some(away) = &mut wind.away {
            away.awaited = false;
            away.posed = Some(self.posed);
        }
        Ok(())
    }
}

/// The serial of the request `answer` is to, and each tree's sway.
pub(super) fn read_answer(answer: &[u8]) -> Result<(u32, Vec<Answered>)> {
    let mut r = Reader::new(answer);
    let serial = r.u32()?;
    let mut trees = Vec::new();
    while r.remaining() > 0 {
        let (generation, time, flags) = (r.u32()?, r.f32()?, r.u32()?);
        trees.push(Answered {
            generation,
            time,
            posed: Posed {
                poses: read_array::<LimbPose>(&mut r)?,
                twigs: read_array::<TwigPose>(&mut r)?,
                touched: flags & TOUCHED != 0,
                moved: flags & MOVED != 0,
            },
        });
    }
    Ok((serial, trees))
}
