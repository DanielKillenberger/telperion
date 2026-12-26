//! The ring of contact impulses a brush leaves in the twigs (`twig`).

use super::{apart_sq, xyz, TwigImpulseSlot, OMEGA, TWIG_SLOTS, ZETA};
use crate::{
    surface::Bounds,
    wind::{contact::Contact, math::V3},
};

/// Radians a twig turns per unit of a contact's push, before it saturates.
const COMPLIANCE: f64 = 0.12;
/// The most one contact presses a twig over, in radians.
const MAX_PRESS: f64 = 0.45;

/// The ring of contact impulses: each a damped spring pressed toward its
/// contact's push while the contact holds, and released to ring down to
/// exactly zero, which frees its slot.
#[derive(Clone, Debug)]
pub struct TwigContactRing {
    slots: [TwigImpulseSlot; TWIG_SLOTS],
    rate: [V3; TWIG_SLOTS],
    /// What a held slot is pressed toward; none once its contact let go.
    press: [Option<V3>; TWIG_SLOTS],
    omega: f32,
}

impl Default for TwigContactRing {
    fn default() -> Self {
        Self {
            slots: [TwigImpulseSlot::default(); TWIG_SLOTS],
            rate: [V3::ZERO; TWIG_SLOTS],
            press: [None; TWIG_SLOTS],
            omega: OMEGA,
        }
    }
}

fn narrow(a: [f64; 3]) -> V3 {
    V3(a[0] as f32, a[1] as f32, a[2] as f32)
}

/// Whether the contact's sphere overlaps the tree's box.
fn reaches(contact: &Contact, bounds: Bounds) -> bool {
    let (lo, hi) = (bounds.min, bounds.max);
    let gap = |c: f64, lo: f64, hi: f64| (lo - c).max(c - hi).max(0.0);
    let [x, y, z] = contact.centre;
    let (dx, dy, dz) = (gap(x, lo.x, hi.x), gap(y, lo.y, hi.y), gap(z, lo.z, hi.z));
    dx * dx + dy * dy + dz * dz < f64::from(contact.radius).powi(2)
}

/// Whether `next` carries one stroke on: the push and radius of `first`,
/// overlapping `last`, on the line the stroke has run along so far.
fn continues(first: &Contact, last: &Contact, next: &Contact) -> bool {
    if next.radius != first.radius || next.push != first.push {
        return false;
    }
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let radius = f64::from(first.radius);
    let step = sub(next.centre, last.centre);
    if dot(step, step) > 4.0 * radius * radius {
        return false;
    }
    let (line, to) = (
        sub(last.centre, first.centre),
        sub(next.centre, first.centre),
    );
    if dot(line, line) == 0.0 {
        return true;
    }
    // A stroke runs on past its last contact; one that turns back is another.
    if dot(to, line) < dot(line, line) {
        return false;
    }
    let off = sub(to, line.map(|v| v * dot(to, line) / dot(line, line)));
    dot(off, off) < (0.25 * radius).powi(2)
}

/// The deflection a push presses a twig toward: along it, saturating at
/// `MAX_PRESS` as a limb's bend saturates at its own limit.
fn pressed(push: [f64; 3]) -> V3 {
    let m = (push[0] * push[0] + push[1] * push[1] + push[2] * push[2]).sqrt() * COMPLIANCE;
    if m <= 1e-9 {
        return V3::ZERO;
    }
    narrow(push.map(|v| v * COMPLIANCE / (1.0 + m / MAX_PRESS)))
}

/// Consecutive contacts of one push and radius that overlap along a line,
/// held as one capsule: a brush is a row of spheres down the pointer's ray.
struct Stroke {
    a: V3,
    b: V3,
    radius: f32,
    toward: V3,
}

impl Stroke {
    /// Whether single precision, which the slots and the shaders work in,
    /// can square the stroke's ends and its span, as the kernel does. One it
    /// cannot, 10^19 m from the tree and more, presses no twig.
    fn held(&self) -> bool {
        let squares = [self.a, self.b, self.b.sub(self.a)].map(V3::len_sq);
        squares.iter().all(|s| s.is_finite())
    }

    /// Whether `slot` rings where this stroke lies.
    fn lies_on(&self, slot: &TwigImpulseSlot) -> bool {
        let near = (0.25 * self.radius).powi(2);
        slot.start[3] == self.radius
            && xyz(slot.start).sub(self.a).len_sq() < near
            && xyz(slot.start).add(xyz(slot.span)).sub(self.b).len_sq() < near
    }
}

/// The strokes among `contacts` that reach the tree's box and press.
fn strokes(contacts: &[Contact], bounds: Bounds) -> impl Iterator<Item = Stroke> + '_ {
    let mut i = 0;
    core::iter::from_fn(move || {
        while i < contacts.len() {
            let first = contacts[i];
            let mut last = first;
            let mut reached = reaches(&first, bounds);
            i += 1;
            while i < contacts.len() && continues(&first, &last, &contacts[i]) {
                last = contacts[i];
                reached |= reaches(&last, bounds);
                i += 1;
            }
            let stroke = Stroke {
                a: narrow(first.centre),
                b: narrow(last.centre),
                radius: first.radius,
                toward: pressed(first.push),
            };
            if reached && stroke.toward.len_sq() > 0.0 && stroke.held() {
                return Some(stroke);
            }
        }
        None
    })
}

impl TwigContactRing {
    /// The slots as a shader reads them; `count` of them from the front can
    /// hold an impulse.
    pub fn slots(&self) -> &[TwigImpulseSlot; TWIG_SLOTS] {
        &self.slots
    }

    /// One past the last slot holding an impulse: zero on a ring at rest.
    pub fn count(&self) -> usize {
        self.slots
            .iter()
            .rposition(|s| s.start[3] > 0.0)
            .map_or(0, |k| k + 1)
    }

    /// Whether an impulse rings within `reach` of the segment from `base`
    /// along `chord`.
    pub(in crate::wind) fn rings(&self, base: V3, chord: V3, reach: f32) -> bool {
        self.slots[..self.count()].iter().any(|s| {
            let gap = apart_sq(base, chord, xyz(s.start), xyz(s.span), s.span[3]);
            s.start[3] > 0.0 && gap < (s.start[3] + reach).powi(2)
        })
    }

    pub(in crate::wind) fn clear(&mut self) {
        let omega = self.omega;
        *self = Self {
            omega,
            ..Self::default()
        };
    }

    /// How fast its twigs ring, in rad/s.
    pub(in crate::wind) fn omega(&self) -> f32 {
        self.omega
    }

    pub(in crate::wind) fn set_omega(&mut self, omega: f32) {
        self.omega = omega;
    }

    /// A new tree's ring, at the frequency its wood's stiffness gives a twig.
    pub(in crate::wind) fn retune(&mut self, stiffness_scale: f32) {
        self.omega = OMEGA * stiffness_scale;
        self.clear();
    }

    /// Whether any contact would press a slot (`press`).
    pub(in crate::wind) fn reached(contacts: &[Contact], bounds: Bounds) -> bool {
        strokes(contacts, bounds).next().is_some()
    }

    /// Holds the strokes among `contacts` in their slots until the next call,
    /// and lets go of every other slot. A stroke still pressing where a slot
    /// rings keeps that slot, whatever order the strokes come in; only then
    /// do the new ones take what is left.
    pub(in crate::wind) fn press(&mut self, contacts: &[Contact], bounds: Bounds) {
        self.press = [None; TWIG_SLOTS];
        // Which stroke of this call keeps each slot.
        let mut keeps = [None; TWIG_SLOTS];
        for (n, stroke) in strokes(contacts, bounds).enumerate() {
            let ringing = |k: &usize| keeps[*k].is_none() && stroke.lies_on(&self.slots[*k]);
            if let Some(k) = (0..TWIG_SLOTS).find(ringing) {
                keeps[k] = Some(n);
                self.press[k] = Some(stroke.toward);
            }
        }
        for (n, stroke) in strokes(contacts, bounds).enumerate() {
            if !keeps.contains(&Some(n)) {
                self.begin(&stroke);
            }
        }
    }

    /// Starts a stroke in a free slot, or else over the quietest impulse no
    /// stroke holds. A ninth stroke at once finds none and is not recorded.
    fn begin(&mut self, stroke: &Stroke) {
        let energy = |k: &usize| {
            xyz(self.slots[*k].flex).len_sq() * self.omega * self.omega + self.rate[*k].len_sq()
        };
        let Some(k) = (0..TWIG_SLOTS)
            .find(|k| self.slots[*k].start[3] == 0.0)
            .or_else(|| {
                (0..TWIG_SLOTS)
                    .filter(|k| self.press[*k].is_none())
                    .min_by(|a, b| energy(a).total_cmp(&energy(b)))
            })
        else {
            return;
        };
        let (a, span) = (stroke.a, stroke.b.sub(stroke.a));
        let inverse = if span.len_sq() > 1e-12 {
            1.0 / span.len_sq()
        } else {
            0.0
        };
        self.slots[k] = TwigImpulseSlot {
            start: [a.0, a.1, a.2, stroke.radius],
            span: [span.0, span.1, span.2, inverse],
            flex: [0.0; 4],
        };
        self.rate[k] = V3::ZERO;
        self.press[k] = Some(stroke.toward);
    }

    /// One step of every impulse's spring. A released one that has come to
    /// rest (a tenth of a milliradian, a milliradian a second) frees its
    /// slot, all zero again.
    pub(in crate::wind) fn step(&mut self, dt: f32) {
        let w = self.omega;
        for k in 0..TWIG_SLOTS {
            if self.slots[k].start[3] == 0.0 {
                continue;
            }
            let flex = xyz(self.slots[k].flex);
            let acc = self.press[k]
                .unwrap_or(V3::ZERO)
                .sub(flex)
                .scale(w * w)
                .sub(self.rate[k].scale(2.0 * ZETA * w));
            self.rate[k] = self.rate[k].add(acc.scale(dt));
            let flex = flex.add(self.rate[k].scale(dt));
            if self.press[k].is_none() && flex.len_sq() < 1e-8 && self.rate[k].len_sq() < 1e-6 {
                self.slots[k] = TwigImpulseSlot::default();
                self.rate[k] = V3::ZERO;
            } else {
                self.slots[k].flex = [flex.0, flex.1, flex.2, 0.0];
            }
        }
    }
}
