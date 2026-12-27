//! Which leaf's face each piece takes where a hundred pieces show the whole
//! crown. In a finer step the largest leaf of a group lends its own, and what
//! one piece shows too much of to a side, another of thousands makes up. So few
//! make up for nothing by chance: each takes the face, from among its own
//! leaves', that keeps what all of them so far show closest to what their
//! leaves would, to every side and to the sky.
use super::*;
use crate::math::Transcendental;
use std::f64::consts::{FRAC_PI_4, PI};

/// Four level sides, each an eighth of a turn from the next since one shows what
/// the side across from it does; four looked down on from some 39 degrees, all
/// round; and straight above.
const SIDES: usize = 9;
const ABOVE: usize = SIDES - 1;
/// How many leaves of a group are asked, evenly spread over it: they say what
/// thousands do.
const ASKED: usize = 32;
/// How often every piece chooses: first after those before it alone, then
/// anew beside all others. Of a dozen the last cannot make up for the first.
const ROUNDS: usize = 4;

fn sides() -> [Vec3; SIDES] {
    std::array::from_fn(|k| {
        let toward = |eighths: usize| (PI / 8.0 + FRAC_PI_4 * eighths as f64).sin_cos_fixed();
        match k {
            ABOVE => Vec3::Y,
            _ if k % 2 == 0 => {
                let (sin, cos) = toward(k / 2);
                Vec3::new(cos, 0.0, sin)
            }
            _ => {
                let (sin, cos) = toward(k);
                Vec3::new(cos, 0.8, sin).normalized()
            }
        }
    })
}

impl Crown<'_> {
    /// Draws its leaves from here on with no vertex inside their outline.
    pub(in super::super) fn plain(&mut self) {
        let (element, whole) = (self.element, self.meshes[0].len());
        self.looks = self.meshes[0]
            .faces(&self.piece([255, 255], whole))
            .collect();
        let ripe = [false, true];
        let plainer = |(mesh, ripe): (&Mesh, bool)| mesh.plain(element, ripe);
        self.meshes = self.meshes.iter().zip(ripe).map(plainer).collect();
        if self.facing.is_some() {
            self.facing = self.faced();
        }
    }

    /// What `balance` chooses from, once for a step: how wide the pieces are
    /// drawn changes none of it.
    pub(in super::super) fn choices(&self, pieces: &Pieces) -> Vec<Choice> {
        let sides = sides();
        let mut choices = Vec::with_capacity(pieces.len());
        let largest = pieces.lies.iter().map(|l| l.sum.largest);
        self.each(pieces, largest, |k, group, _, _, own| {
            let lie = &pieces.lies[k];
            let fit = self.fit(lie, own, 1.0, 1.0);
            let some = group.iter().step_by(group.len().div_ceil(ASKED));
            let face = |&i: &u32| {
                let face = self.turned(i, own.axes[2]);
                let across = face - fit.to[0] * face.dot(fit.to[0]);
                // A leaf that looks along the piece has no face to lend it.
                let lends = across.length() >= 0.1 * face.length();
                let n = across.normalized();
                lends.then(|| (i, sides.map(|side| n.dot(side).abs())))
            };
            choices.push(Choice {
                area: fit.by[0] * fit.by[1],
                shown: self.shown(some.clone(), &sides),
                faces: some.filter_map(face).collect(),
            });
        });
        choices
    }

    /// The leaves of a group `some` show this to each of `sides`, as a share
    /// of what they would if all faced it.
    fn shown<'b>(
        &self,
        some: impl Iterator<Item = &'b u32>,
        sides: &[Vec3; SIDES],
    ) -> [f64; SIDES] {
        let (mut shown, mut all) = ([0.0; SIDES], 1e-30);
        let leaves = some.flat_map(|&i| self.looks.iter().map(move |l| (i, *l)));
        for (face, area) in
            leaves.map(|(i, look)| (self.turned(i, look.normalized()), look.length()))
        {
            // A leaf twice as large has four times the area.
            let size = face.length();
            all += area * size * size;
            for (shown, side) in shown.iter_mut().zip(sides) {
                *shown += area * size * face.dot(*side).abs();
            }
        }
        shown.map(|s| s / all)
    }
}

/// A piece, and the faces it may take.
pub(in super::super) struct Choice {
    area: f64,
    /// What its leaves show to each side.
    shown: [f64; SIDES],
    /// Leaves of it, and what the piece with the face of each shows.
    faces: Vec<(u32, [f64; SIDES])>,
}

/// Gives each of `pieces` the face, of its `choices`, with which all together
/// show `up` times what their leaves do to the sky, and as much to the sides.
pub(in super::super) fn balance(pieces: &mut Pieces, choices: &[Choice], up: f64) {
    let mut owed = [0.0; SIDES];
    // What each piece's face leaves of its own.
    let mut left = vec![[0.0; SIDES]; choices.len()];
    for _ in 0..ROUNDS {
        for ((lie, choice), left) in pieces.lies.iter_mut().zip(choices).zip(&mut left) {
            let others: [f64; SIDES] = std::array::from_fn(|k| owed[k] - left[k]);
            let mut shown = choice.shown;
            shown[ABOVE] *= up;
            let mut best = (f64::MAX, lie.sum.largest, others);
            for (i, face) in &choice.faces {
                let all = std::array::from_fn(|k| others[k] + choice.area * (shown[k] - face[k]));
                let off = all.iter().map(|v| v * v).sum::<f64>();
                if off < best.0 {
                    best = (off, *i, all);
                }
            }
            (_, lie.face, owed) = best;
            *left = std::array::from_fn(|k| owed[k] - others[k]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_sides_show_the_same() {
        let sides = sides();
        for (k, a) in sides.iter().enumerate() {
            for b in &sides[..k] {
                assert!(a.dot(*b).abs() < 0.95, "{a:?} and {b:?}");
            }
        }
    }
}
