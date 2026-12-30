//! The numeric outline of one foliage element: how wide it is at each station
//! along its axis, and what its transverse section looks like there. Both are
//! continuous in the element's own traits, so the lobed blade and the
//! four-sided needle are two rows of one table and every point between them is
//! an element in its own right.
use super::{element::ElementParams, margin};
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
    (10. * teeth.max(lobes).max(fan).max(10. * basal(p).max(drip(p)))).min(1.) * open(p)
}

/// How flat the blade still is: 1 for a strip, 0 from half round on, where a
/// margin is no longer cut.
pub(super) fn open(p: &ElementParams) -> f64 {
    (1. - 2. * p.section_roundness).max(0.)
}

/// How much of the blade's length lies behind its stalk's end: `cordation`, as
/// far as the leaf is a flat free blade.
pub(super) fn basal(p: &ElementParams) -> f64 {
    p.cordation * (1. - p.scale_appress) * open(p)
}

/// How much of the blade's length its drip tip takes: `acumination`, as far as
/// the leaf is a flat free blade.
fn drip(p: &ElementParams) -> f64 {
    p.acumination * (1. - p.scale_appress) * open(p)
}

/// The rows that say where the margin is cut (`AnatomyGeometry::outline`).
/// Lobes, rays and teeth fade as `scale_appress` rises: an appressed scale
/// has an entire margin.
pub(super) fn cut(p: &ElementParams) -> [f32; 12] {
    let keep = if p.scale_appress == 0.0 {
        1.
    } else {
        1. - p.scale_appress
    };
    [
        p.widest_at,
        p.base_fullness,
        p.tip_sharpness,
        p.lobe_count as f64,
        p.lobe_depth * keep,
        p.palmate * keep,
        p.serration_depth * keep,
        p.serration_count,
        p.main_veins,
        p.lobe_bluntness,
        basal(p),
        drip(p),
    ]
    .map(|v| v as f32)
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
        // At the very tip the cosine's own error can fall below zero.
        (FRAC_PI_2 * (t - p.widest_at) / (1. - p.widest_at))
            .cos_fixed()
            .max(0.)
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
    let basal = basal(p);
    let grown = basal > 0. && t < basal.max(p.widest_at) || drip(p) > 0. && t > p.widest_at;
    let wide = if grown {
        let leaf = margin::outline(p.section_roundness, cut(p));
        f64::from(margin::blade_envelope(t as f32, &leaf))
    } else {
        envelope
    };
    let axial = (1.07 * wide + 0.025).min(1.);
    // Blunt rays need it wide nearly to the tip.
    let fan = ((4.6 + 5.4 * p.lobe_bluntness) * (1. - t)).min(1.);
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
        (FRAC_PI_2 * u).cos_fixed().max(0.).powf_fixed(0.88)
    };
    let scale_hw = 0.5 * scale_width * scale_env;
    base_hw + s * (scale_hw - base_hw)
}

/// A closed shaft has no free edge. Fade the fold as the blade closes.
pub(super) fn roll(p: &ElementParams) -> f64 {
    p.margin_roll * (1. - 4. * p.section_roundness).max(0.) * (1. - p.scale_appress)
}

/// How far a section's edges run on past the seam where a closed one's meet,
/// as a share of the half loop: 0 to 0.5. Two columns are three points, too
/// few to close a loop; rolled shut they are one sheet laid back on itself.
/// From half round they open by degree. 0 for every other section.
pub(in crate::pipeline) fn past_seam(columns: usize, roundness: f64) -> f64 {
    if columns == 2 && roundness > 0.5 {
        roundness - 0.5
    } else {
        0.
    }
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
///
/// Two columns run on past the seam (`past_seam`), until at 1 they are the
/// shaft's two sides with its keel between them, an open half shaft facing
/// forward as the blade does.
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
    let past = past_seam(p.cross_segments as usize, p.section_roundness);
    let (sin, cos) = (-FRAC_PI_2 - PI * u * (1. + past)).sin_cos_fixed();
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
