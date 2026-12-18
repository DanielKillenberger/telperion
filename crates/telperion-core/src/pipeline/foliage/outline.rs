//! The numeric outline of one foliage element: how wide it is at each station
//! along its axis, and what its transverse section looks like there. Both are
//! continuous in the element's own traits, so the lobed blade and the
//! four-sided needle are two rows of one table and every point between them is
//! an element in its own right.
use super::element::ElementParams;
use crate::math::Transcendental;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// The margin at a sinus keeps this fraction of the local envelope at full
/// lobe depth: the midrib the retired five-lobe oak table carried. It is why
/// depth 1 cuts a blade into lobes rather than into nothing, and why a fully
/// lobed section is still a section.
const MIDRIB: f64 = 0.17;

/// How the cut is distributed along a lobe period. A plain cosine spends as
/// much of the period cutting as it does at full width, which draws a chevron
/// between two notches as wide as the lobe itself; raising it broadens the
/// crest and narrows the notch without moving either. Six is measured, not
/// chosen: it puts 60.2% of the period within a quarter of the crest and 17.2%
/// within a quarter of the sinus floor, where the retired five-lobe oak table
/// sat at 60.2% and 16.9% by the same two contours.
const LOBE_BROADNESS: i32 = 6;

/// Widen the cupped strip continuously to carry the analytically cut
/// outline. Keep the original point fans and all rolled needle sections.
pub(super) fn carrier(p: &ElementParams) -> f64 {
    let keep = if p.scale_appress == 0.0 {
        1.
    } else {
        1. - p.scale_appress
    };
    let teeth = (p.serration_depth * keep) * p.serration_count.min(1.);
    let lobes = if p.lobe_count > 0 {
        p.lobe_depth * keep
    } else {
        0.
    };
    let fan = p.palmate * keep;
    (10. * teeth.max(lobes).max(fan)).min(1.) * (1. - 2. * p.section_roundness).max(0.)
}

/// Effective peak width in metres: authored `p.width` at `scale_appress == 0`,
/// widening smoothly toward a sleek botanical scale proportion (`0.30 * length`)
/// for narrow needles as `scale_appress` approaches 1.
pub(super) fn effective_width(p: &ElementParams) -> f64 {
    if p.scale_appress == 0.0 || p.width >= 0.30 * p.length {
        p.width
    } else {
        p.width + p.scale_appress * (0.30 * p.length - p.width)
    }
}

/// Half the transverse extent at `t` along the axis, in metres. The envelope
/// is the widest point with its base fullness and tip sharpness; the lobes cut
/// sinuses into it, `lobe_count` crests along the margin at (2k+1)/2n with a
/// sinus between each pair and one at either end, each cutting `lobe_depth` of
/// the way to the midrib.
pub(super) fn half_width(p: &ElementParams, t: f64, cover: f64) -> f64 {
    let envelope = if t <= p.widest_at {
        (FRAC_PI_2 * t / p.widest_at)
            .sin_fixed()
            .powf_fixed(p.base_fullness)
    } else if p.tip_sharpness < 0.2 {
        // A low power amplifies the residual of cos(pi/2). Evaluate from
        // the tip so even the bluntest outline closes exactly.
        let remaining = (1. - t).max(0.);
        let taper = (FRAC_PI_2 * remaining / (1. - p.widest_at))
            .sin_fixed()
            .powf_fixed(p.tip_sharpness);
        let cap = (0.5 * p.width / p.length).min(1. - p.widest_at);
        let u = (1. - remaining / cap).max(0.);
        let rounded = (1. - u * u).sqrt();
        // A cut margin needs support out to the analytic power envelope.
        taper + (0.2 - p.tip_sharpness) / 0.18 * (1. - cover) * (rounded - taper)
    } else {
        (FRAC_PI_2 * (t - p.widest_at) / (1. - p.widest_at))
            .cos_fixed()
            .powf_fixed(p.tip_sharpness)
    };
    // No lobes, no sinuses: an entire margin, whatever the depth says.
    let sinus = if p.lobe_count == 0 {
        0.
    } else {
        (0.5 + 0.5 * (TAU * p.lobe_count as f64 * t).cos_fixed()).powi(LOBE_BROADNESS)
    };
    let natural = envelope * (1. - sinus * p.lobe_depth * (1. - MIDRIB));
    // Fit the carrier to the swept outline. The small allowance covers
    // curvature between stations and avoids counting empty corners as leaf.
    let axial = (1.07 * envelope + 0.025).min(1.);
    let fan = (4.6 * (1. - t)).min(1.);
    let support = axial + p.palmate * (fan - axial);
    let base_hw = p.width / 2. * (natural + cover * (support - natural));
    let s = p.scale_appress;
    if s == 0.0 {
        return base_hw;
    }
    // Sleek ovate-lanceolate clasping conifer scale silhouette: decurrent base
    // seating smoothly into the shoot axis (widest near t = 0.34) and tapering
    // gracefully to a gently rounded-acute tip (avoiding blunt arrowhead corners).
    const SCALE_WIDEST: f64 = 0.34;
    let scale_width = effective_width(p);
    let scale_env = if t <= SCALE_WIDEST {
        (FRAC_PI_2 * t / SCALE_WIDEST).sin_fixed().powf_fixed(0.42)
    } else {
        let u = (t - SCALE_WIDEST) / (1.0 - SCALE_WIDEST);
        (FRAC_PI_2 * u).cos_fixed().powf_fixed(0.88)
    };
    let scale_hw = 0.5 * scale_width * scale_env;
    base_hw + s * (scale_hw - base_hw)
}

/// A closed shaft has no free edge. Fade the fold as the blade closes.
pub(super) fn roll(p: &ElementParams) -> f64 {
    p.margin_roll * (1. - 4. * p.section_roundness).max(0.) * (1. - p.scale_appress)
}

/// One vertex of the transverse section, as (x, z) in metres, at `u` across
/// the section from -1 to 1 with `half` the local half-width.
///
/// At roundness 0 the section is the flat strip a blade carries, cupped by
/// `cup`. At 1 it is the four-sided shaft a needle carries: the same strip
/// rolled into a closed loop whose two edges meet at the top, so the section
/// spans four sides and no vertex is spent on a seam that is not there.
/// Between them it is the roll itself, which is what lets a blade become a
/// needle with no switch frame. The loop runs clockwise in (x, z) from the
/// seam, which is the strip's own direction at either edge, so the wound face
/// points outward all the way round and forward at roundness 0.
pub(super) fn section(p: &ElementParams, half: f64, u: f64) -> (f64, f64) {
    let s = p.scale_appress;
    // Bend the outer half into a circular arc tangent to the inner blade.
    // Evaluate the cup at the displaced x, a shear that preserves the arc's
    // non-intersection. Half-angle form avoids cancellation near zero.
    let bend = roll(p);
    let (x, rise) = if bend != 0. && u.abs() > 0.5 {
        let length = u.abs() - 0.5;
        let angle = PI * bend * length;
        let (sin, cos) = angle.sin_cos_fixed();
        let chord = if angle == 0. {
            length
        } else {
            length * (sin / angle)
        };
        (u.signum() * (0.5 + chord * cos), chord * sin)
    } else {
        (u, 0.)
    };
    let flat = if bend != 0. {
        let keel = 0.24 * (1. - x * x) - 0.08 * x * x;
        (
            x * half,
            half * ((1. - s) * p.cup * x * x + s * keel + rise),
        )
    } else if s == 0.0 {
        (u * half, p.cup * half * u * u)
    } else {
        // Thin, gently arched clasping scale shell: smooth convex dorsal ridge
        // at u = 0 with softly tucked margins at u = +/-1.
        let keel_z = half * (0.24 * (1.0 - u * u) - 0.08 * u * u);
        (u * half, (1.0 - s) * (p.cup * half * u * u) + s * keel_z)
    };
    let (sin, cos) = (-FRAC_PI_2 - PI * u).sin_cos_fixed();
    // The four-sided section is the unit ball of |x| + |z|, sampled by angle.
    let diamond = half / (sin.abs() + cos.abs());
    let round = if s == 0.0 {
        (diamond * cos, diamond * sin)
    } else {
        // Smoothly round the faceted needle diamond into a thin, sleek, gently
        // keeled clasping scale lens (thin +Z dorsal ridge, flat -Z underside).
        let reach = diamond + s * (half - diamond);
        let z_scale = if sin >= 0.0 {
            1.0 - 0.68 * s
        } else {
            1.0 - 0.88 * s
        };
        (reach * cos, reach * sin * z_scale)
    };
    let r = p.section_roundness;
    (
        (1. - r) * flat.0 + r * round.0,
        (1. - r) * flat.1 + r * round.1,
    )
}

/// Split the last two triangles of a petal around the centre of its last
/// three-vertex section. The point remains the proxy for all coarser levels.
/// Each new edge sample corresponds to a point on the old straight margin
/// halfway between its arc and width fractions. The largest move bounds
/// the change on the triangles between samples too, by linear interpolation.
pub(super) fn notch(e: &mut super::Element, p: &ElementParams, depth: f64) {
    use crate::math::Vec3;
    debug_assert_eq!(p.cross_segments, 2);
    let anatomy = e.anatomy.as_ref().unwrap();
    let tip = anatomy.vertices.end - 1;
    let centre = (tip - 2) as u32;
    let point = e.positions[tip];
    let cleft = (p.connector_length + (1.0 - depth) * p.length) as f32;
    if cleft == point.y as f32 {
        return; // The stored tip and cleft are indistinguishable.
    }
    let round = (depth * 20.0).min(1.0);
    // On narrow petals even a representable cleft can lose two adjacent
    // samples after rotation into the floret's float32 frame. Keep the
    // three steps to the crest at least two float32 spacings apart.
    let half = e.positions[tip - 1].x;
    let spacing = f64::from(f32::EPSILON) * point.length();
    let span = (0.48 * round).max(6.0 * spacing / half);
    let mut error = 0.0_f64;
    let mut fan = Vec::new();
    let middle = e.positions.len() as u32;
    for side in [-1, 1] {
        let edge = (centre as i32 + side) as u32;
        let margin = e.positions[edge as usize];
        let mut prev = middle;
        // Three intervals from cleft to crest, five back to the margin.
        for i in 0..=8 {
            let (u, t, along) = if i <= 3 {
                let r = 1.0 - f64::from(i) / 3.0;
                (span * (1.0 - r), 1.0 - depth * r * r, 0.0)
            } else {
                let r = f64::from(i - 3) / 5.0;
                let drop = r * (1.0 - round + round * r);
                let end = (margin.y - p.connector_length) / p.length;
                (span + (1.0 - span) * r, 1.0 - (1.0 - end) * drop, r)
            };
            let next = if i == 8 {
                edge
            } else if i == 0 && side == 1 {
                middle
            } else {
                let index = e.positions.len() as u32;
                let z = p.cup * margin.x.abs() * u * u + p.curl * p.length * t * t;
                let at = Vec3::new(
                    margin.x * u,
                    p.connector_length + p.length * t,
                    point.lerp(margin, along).z * (1.0 - round) + round * z,
                );
                let proxy = point.lerp(margin, 0.5 * (along + u));
                let at = Vec3::new(at.x as f32 as f64, at.y as f32 as f64, at.z as f32 as f64);
                error = error.max(at.distance(proxy));
                e.positions.push(at);
                e.coords.extend([t as f32, u as f32]);
                index
            };
            if i > 0 {
                fan.extend(if side < 0 {
                    [centre, prev, next]
                } else {
                    [centre, next, prev]
                });
            }
            prev = next;
        }
    }
    for level in &mut e.levels {
        level.deviation += error;
    }
    let end = anatomy.indices.end;
    e.anatomy = None; // The fan no longer ends in a single transverse section.
    e.indices.splice(end - 6..end, fan);
    let start = e.level_indices.len() as u32;
    e.level_indices.extend_from_slice(&e.indices);
    e.levels.push(super::Level {
        indices: start..e.level_indices.len() as u32,
        deviation: 0.0,
    });
}

#[cfg(test)]
#[test]
#[cfg(feature = "geometry")]
fn blunt_tip_closes_with_finite_faces_and_a_single_boundary() {
    use std::collections::BTreeMap;
    for tip_sharpness in [0.02, 0.11, 0.19999999] {
        let p = ElementParams {
            tip_sharpness,
            length: 0.026,
            width: 0.0061,
            margin_roll: -0.74,
            cross_segments: 12,
            ..Default::default()
        };
        assert_eq!(half_width(&p, 1., 0.), 0.);
        if tip_sharpness == 0.02 {
            let mid_cap = 1. - 0.25 * p.width / p.length;
            assert!((half_width(&p, mid_cap, 0.) / p.width - 3_f64.sqrt() / 4.).abs() < 1e-10);
        }
        let blade = super::build_element(p).unwrap();
        let anatomy = blade.anatomy.as_ref().unwrap();
        let mut edges = BTreeMap::new();
        for face in blade.indices[anatomy.indices.clone()].chunks_exact(3) {
            let [a, b, c] = [face[0], face[1], face[2]].map(|i| blade.positions[i as usize]);
            let normal = (b - a).cross(c - a);
            assert!(normal.length() > 0. && normal.normalized().is_finite());
            for (i, j) in [(face[0], face[1]), (face[1], face[2]), (face[2], face[0])] {
                let e = edges.entry((i.min(j), i.max(j))).or_insert((0, 0));
                e.0 += 1;
                e.1 += if i < j { 1 } else { -1 };
            }
        }
        let mut boundary = 0;
        for &(count, winding) in edges.values() {
            if count == 1 {
                boundary += 1;
            } else {
                assert_eq!((count, winding), (2, 0));
            }
        }
        assert_eq!(boundary, 2 * p.axial_segments);
    }
}

#[test]
fn blunt_tip_supports_analytic_serrations() {
    let blade = ElementParams {
        length: 0.08,
        width: 0.05,
        widest_at: 0.45,
        tip_sharpness: 0.02,
        serration_count: 20.,
        serration_depth: 0.23,
        ..Default::default()
    };
    for t in [0.9, 0.96, 0.98] {
        let taper = (FRAC_PI_2 * (1. - t) / (1. - blade.widest_at))
            .sin_fixed()
            .powf_fixed(blade.tip_sharpness);
        assert!(half_width(&blade, t, carrier(&blade)) >= blade.width * 0.5 * taper);
    }
}
