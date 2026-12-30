//! The surface of one leaf, and how much leaf it is. The mesh is this surface
//! at a few sections; its area is the surface's own, whatever draws it.
use super::{element::ElementParams, margin, outline};
use crate::math::{Transcendental, Vec3};

/// Stations along a leaf, and places across it, at which its area is taken.
/// Four times as many of both move no shipped leaf by 0.6 %. A leaf of more
/// than eight lobes takes eight stations a lobe.
const FINE: u32 = 64;

/// The blade the rows describe, sampled at any station.
pub(super) struct Lamina {
    p: ElementParams,
    cover: f64,
    /// How deep the strip itself follows the lobes.
    follows: f64,
    /// Where the blade starts on its connector, in metres.
    pub base: f64,
    /// Columns the rows ask for, and the columns a rolled margin needs.
    authored: u32,
    pub columns: u32,
    /// How much wider the mesh is than the outline, for its chords cut it short.
    wide: f64,
}

/// What a leaf's area is, as shares of the surface of its mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeafShare {
    /// One side of the leaf over the surface that draws it.
    pub side: f64,
    /// What lobes, rays and teeth leave of that.
    pub within: f64,
}

/// How deep a strip of `sections` follows the lobes of `p`: only with a section
/// at a lobe's crest and one at its sinus. With fewer it keeps the whole
/// blade's outline, and the lobes are the mask's alone. It never cuts deeper
/// than the tenth from which it is the mask's carrier, and as it rolls shut
/// they fade, as the mask's do: so it hardly moves where a walk reaches the
/// sections to follow them.
fn follows(p: &ElementParams, sections: u32) -> f64 {
    match sections > 2 * p.lobe_count {
        true => p.lobe_depth.min(0.1) * outline::open(p),
        false => 0.,
    }
}

/// Twice the area of the two triangles of a quad.
fn doubled([a, b, c, d]: [Vec3; 4]) -> f64 {
    (b - a).cross(c - a).length() + (c - a).cross(d - a).length()
}

impl Lamina {
    pub fn new(p: ElementParams) -> Self {
        let authored = p.cross_segments + p.cross_segments % 2;
        // Four intervals per margin resolve a half-turn even on a two-column blade.
        let columns = if outline::roll(&p) != 0. {
            authored * 16_u32.div_ceil(authored)
        } else {
            authored
        };
        // The blade stands on its connector at scale_appress 0, and slides
        // continuously down onto the attachment origin as scale_appress approaches
        // 1 so a clasping imbricate scale leaves zero bare petiole gap.
        let base = if p.scale_appress == 0.0 {
            p.connector_length
        } else {
            p.connector_length * (1.0 - p.scale_appress)
        };
        // What lies behind the stalk's end hangs down beside it.
        let base = base - outline::basal(&p) * p.length;
        let mut lamina = Self {
            cover: outline::carrier(&p),
            follows: follows(&p, p.axial_segments),
            p,
            base,
            authored,
            columns,
            wide: 1.,
        };
        lamina.wide = lamina.widened();
        lamina
    }

    /// Where the mesh's section `row` lies along the blade.
    pub fn station(&self, row: u32) -> f64 {
        let t = row as f64 / self.p.axial_segments as f64;
        // Resolve the rounded end within the existing section budget.
        let t = if self.p.tip_sharpness < 0.2 {
            let blunt = (0.2 - self.p.tip_sharpness) / 0.18;
            t + blunt * t * t * (1. - t)
        } else {
            t
        };
        // Narrow the terminal fans so a rounded lobe can turn inside
        // the mesh right up to the petiole and tip.
        t + self.cover * (t * (1. - t) * (2. * t - 1.))
    }

    /// How far the blade stands out of its plane at `t`.
    pub fn bend(&self, t: f64) -> f64 {
        let (p, s) = (&self.p, self.p.scale_appress);
        if s == 0.0 {
            p.curl * p.length * t * t
        } else {
            // Damp free-blade curl as appression rises, gently arching the
            // scale body so its base seats cleanly into the shoot core and its
            // tip lies flush against the overlapping neighbor above.
            p.curl * (1.0 - 0.85 * s) * p.length * t * t
                + 0.03 * s * p.length * (4.0 * t * (1.0 - t) - 1.2 * t * t)
        }
    }

    /// The corners across the blade at `t`, each with its place across it.
    pub fn row(&self, t: f64) -> impl Iterator<Item = (Vec3, f64)> + '_ {
        let p = &self.p;
        let strip = ElementParams {
            lobe_depth: self.follows,
            ..*p
        };
        let outer = outline::half_width(&strip, t, self.cover);
        let half = outer * self.wide;
        let (y, bend) = (self.base + t * p.length, self.bend(t));
        let side = 1. + self.cover * (2. * outer / outline::effective_width(p) - 1.);
        (0..=self.columns).map(move |col| {
            let u = 2. * col as f64 / self.columns as f64 - 1.;
            let (x, z) = self.section(half, col, u);
            (Vec3::new(x, y, z + bend), u * side)
        })
    }

    fn section(&self, half: f64, col: u32, u: f64) -> (f64, f64) {
        let (x, z) = outline::section(&self.p, half, u);
        if self.columns == self.authored {
            return (x, z);
        }
        // Extra samples start on the authored chords, so a tiny roll
        // cannot suddenly turn a two-segment V into a parabola.
        let base = ElementParams {
            margin_roll: 0.,
            ..self.p
        };
        let step = 2. / self.authored as f64;
        let slot = col as f64 * self.authored as f64 / self.columns as f64;
        let left = slot.floor() * step - 1.;
        let a = outline::section(&base, half, left);
        let b = outline::section(&base, half, left + step);
        let t = slot - slot.floor();
        let fade = (1. - outline::roll(&self.p).abs()).powi(16);
        let straight = outline::section(&base, half, u);
        (
            x + fade * (a.0 + t * (b.0 - a.0) - straight.0),
            z + fade * (a.1 + t * (b.1 - a.1) - straight.1),
        )
    }

    /// Calls `quad` with the corners of each cell of the blade between the
    /// stations `at`, and with its middle along the blade and across it.
    fn cells(&self, at: impl Iterator<Item = f64>, mut quad: impl FnMut([Vec3; 4], [f64; 2])) {
        let mut below: Option<(f64, Vec<(Vec3, f64)>)> = None;
        for t in at {
            let row: Vec<_> = self.row(t).collect();
            if let Some((s, under)) = &below {
                for (a, b) in under.windows(2).zip(row.windows(2)) {
                    let across = (a[0].1 + a[1].1 + b[0].1 + b[1].1) / 4.;
                    quad([a[0].0, a[1].0, b[1].0, b[0].0], [(s + t) / 2., across]);
                }
            }
            below = Some((t, row));
        }
    }

    fn surface(&self, at: impl Iterator<Item = f64>) -> f64 {
        let mut sum = 0.;
        self.cells(at, |quad, _| sum += doubled(quad) / 2.);
        sum
    }

    /// The width that gives the mesh the area its outline has. A cut leaf's
    /// outline is drawn whole on a mesh that only carries it. A margin rolls
    /// without making its leaf wider.
    fn widened(&self) -> f64 {
        let open = Self {
            p: ElementParams {
                margin_roll: 0.,
                ..self.p
            },
            columns: self.authored,
            ..*self
        };
        let sections = self.p.axial_segments;
        let coarse = open.surface((0..=sections).map(|row| self.station(row)));
        1. + (1. - self.cover) * (open.surface(self.fine()) / coarse - 1.)
    }

    /// One side of the blade in square metres before and after its margin is
    /// cut. A flat blade is taken unrolled, a round one as the outline it
    /// shows on a scanner, which is how leaf mass per area is measured.
    fn area(&self) -> [f64; 2] {
        let (mut all, mut within) = (0., 0.);
        self.places(&mut |area, _, inside| {
            all += area;
            if inside {
                within += area;
            }
        });
        [all, within]
    }

    /// Calls `place` with the area of each small piece of the blade, where it
    /// lies, and whether that is within the cut margin.
    fn places(&self, place: &mut dyn FnMut(f64, [f32; 2], bool)) {
        let round = self.p.section_roundness;
        // Laid flat it keeps the notch and the tip its roundness left it.
        let open = outline::open(&self.p);
        let flat = Self {
            p: ElementParams {
                section_roundness: 0.,
                cordation: self.p.cordation * open,
                acumination: self.p.acumination * open,
                margin_roll: 0.,
                cross_segments: FINE,
                ..self.p
            },
            authored: FINE,
            columns: FINE,
            follows: follows(&self.p, u32::MAX),
            wide: 1.,
            ..*self
        };
        let leaf = margin::outline(round, outline::cut(&self.p));
        let whole = margin::cuts(&leaf)[3] == 0.;
        flat.cells(self.fine(), |quad, [along, across]| {
            let shown = quad.map(|v| Vec3::new(v.x, v.y, 0.));
            let area = ((1. - round) * doubled(quad) + round * doubled(shown)) / 2.;
            let [s, side] = [along as f32, across as f32];
            let inside = whole
                || margin::margin(s, side, &margin::ray_frame(s, side, &leaf), &leaf)[1] >= 0.;
            place(area, [s, side], inside);
        });
    }

    /// What speaks for each section as the one a far mesh keeps between base
    /// and tip, beside its width: how much of the leaf that mesh would draw.
    /// The more, the further the blade grows back past its stalk, for its first
    /// strip starts in a point and cuts the lobes there.
    pub fn lean(&self) -> Vec<f64> {
        let basal = outline::basal(&self.p);
        if basal == 0. {
            return Vec::new();
        }
        let leaf = margin::outline(self.p.section_roundness, outline::cut(&self.p));
        // Base and tip are kept whatever speaks for them.
        let rows: Vec<_> = (1..self.p.axial_segments)
            .map(|row| self.station(row) as f32)
            .collect();
        let mut drawn = vec![0.; rows.len() + 1];
        self.places(&mut |area, [s, side], inside| {
            for (row, drawn) in rows.iter().zip(&mut drawn[1..]).filter(|_| inside) {
                let strip = (s / row).min((1. - s) / (1. - row));
                if side.abs() <= strip * margin::mesh_reach(*row, &leaf) {
                    *drawn += basal * area;
                }
            }
        });
        drawn
    }

    /// Stations close together at both ends, where a blade widens fastest.
    fn fine(&self) -> impl Iterator<Item = f64> + use<> {
        let last = match self.p.lobe_depth > 0. {
            true => FINE.max(8 * self.p.lobe_count),
            false => FINE,
        };
        let turn = std::f64::consts::PI / f64::from(last);
        (0..=last).map(move |i| match i == last {
            true => 1.,
            false => 0.5 - 0.5 * (turn * f64::from(i)).cos_fixed(),
        })
    }

    /// What the leaf's area is of its mesh's `surface`, its stalk's outline
    /// (`length` by twice `radius`) with it.
    pub fn share(&self, surface: f64, (length, radius): (f64, f64)) -> LeafShare {
        let [all, within] = self.area();
        let stalk = 2. * radius * length;
        LeafShare {
            side: (all + stalk) / surface,
            within: (within + stalk) / (all + stalk),
        }
    }
}

#[cfg(all(test, feature = "geometry"))]
mod tests;
