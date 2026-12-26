//! Which leaf's face each piece takes where a hundred pieces show the whole
//! crown. In a finer step the largest leaf of a group lends its own, and what
//! one piece shows too much of to a side, another of thousands makes up. So few
//! make up for nothing by chance: each takes the face, from among its own
//! leaves', that keeps what all of them so far show closest to what their
//! leaves would, to every side and to the sky.
use super::*;
use crate::math::Transcendental;
use std::f64::consts::{FRAC_PI_4, PI};

/// Level sides, sides looked down on from some 39 degrees, and straight above.
const SIDES: usize = 9;
const ABOVE: usize = SIDES - 1;

fn sides() -> [Vec3; SIDES] {
    std::array::from_fn(|k| {
        let (sin, cos) = (PI / 8.0 + FRAC_PI_4 * k as f64).sin_cos_fixed();
        match k {
            ABOVE => Vec3::Y,
            _ if k % 2 == 0 => Vec3::new(cos, 0.0, sin),
            _ => Vec3::new(cos, 0.8, sin).normalized(),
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

    /// Chooses the face of each of `pieces`, which are to show `up` times what
    /// their leaves do to the sky. How wide the pieces are drawn changes none.
    pub(in super::super) fn balance(&self, pieces: &mut Pieces, up: f64) {
        let sides = sides();
        let (mut owed, mut faces) = ([0.0; SIDES], Vec::with_capacity(pieces.len()));
        self.each(pieces, |group, _, _, own| {
            let sum = self.sum(group, own.axes[0]);
            let fit = self.fit(group, &sum, own, 1.0, 1.0);
            let mut shown = self.shown(group, &sides);
            shown[ABOVE] *= up;
            let area = fit.by[0] * fit.by[1];
            let mut best = (f64::MAX, sum.largest, owed);
            for &i in group {
                let face = self.turned(i, own.axes[2]);
                let across = face - fit.to[0] * face.dot(fit.to[0]);
                // A leaf that looks along the piece has no face to lend it.
                if across.length() < 0.1 * face.length() {
                    continue;
                }
                let n = across.normalized();
                let left: [f64; SIDES] =
                    std::array::from_fn(|k| owed[k] + area * (shown[k] - n.dot(sides[k]).abs()));
                let off = left.iter().map(|v| v * v).sum::<f64>();
                if off < best.0 {
                    best = (off, i, left);
                }
            }
            owed = best.2;
            faces.push(best.1);
        });
        pieces.faces = faces;
    }

    /// What the leaves of a group show to each of `sides`, as a share of what
    /// they would if all faced it.
    fn shown(&self, group: &[u32], sides: &[Vec3; SIDES]) -> [f64; SIDES] {
        let (mut shown, mut all) = ([0.0; SIDES], 1e-30);
        let leaves = group
            .iter()
            .flat_map(|&i| self.looks.iter().map(move |l| (i, *l)));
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

    fn turned(&self, leaf: u32, v: Vec3) -> Vec3 {
        let m = &self.matrices[leaf as usize];
        transform_point(m, v) - transform_point(m, Vec3::ZERO)
    }
}
