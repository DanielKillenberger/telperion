//! Relative niche weights and local crown competition in the valley.
use super::{creek_x, fbm, smoothstep, LandscapeTree, Site, Stand, MIN_GAP};

/// Broad drifts create connected woodland with openings in the high
/// meadow cover. Thin the outer slopes gradually across the skyline band.
pub(super) fn retention(s: Site, x: f64, z: f64, young: bool) -> f64 {
    let d = (x - creek_x(z)).abs();
    let grove = smoothstep(0.29, 0.64, fbm(x / 43.0, z / 43.0, 3, 149));
    let gallery = 1.0 - smoothstep(10.0, 22.0, d);
    let edge = 4.0 * s.meadow * (1.0 - s.meadow);
    let opening = if young { 0.75 * edge } else { 0.0 };
    let woods = (0.12 + 0.88 * grove) * (1.0 - 0.87 * s.meadow);
    let r = x.hypot(z);
    let flank = smoothstep(110.0, super::FOREST_RADIUS, r);
    let visible = 1.0 - smoothstep(135.0, 220.0, d);
    let headland = smoothstep(100.0, 190.0, z.abs()) * (1.0 - smoothstep(20.0, 120.0, d));
    // The gorge has three times the mean stem density of the skyline.
    // Match their local densities at the join by easing off the gorge
    // and concentrating the skyline on the near, visible shoulders.
    let density = if r < super::FOREST_RADIUS {
        1.0 - 0.74 * flank
    } else {
        1.0 - 0.59 * smoothstep(super::FOREST_RADIUS, 260.0, r)
    };
    let density = density * (1.0 - 0.54 * flank * (1.0 - visible));
    let soil = (1.0 - s.rock) * (1.0 - 0.7 * smoothstep(0.08, 0.26, s.slope));
    let cover = woods.max(0.55 * gallery).max(opening).max(0.9 * headland);
    (cover * density * soil).clamp(0.0, 1.0)
}

/// Positive X and Z slopes receive more long-term sun. Using the horizontal
/// normal directly fades the aspect preference away on level ground.
pub(super) fn niche(s: Site, x: f64, z: f64, roll: f64) -> Stand {
    let sun = (0.5 + 0.9 * s.normal[0] + 1.4 * s.normal[2]).clamp(0.0, 1.0);
    let ridge = smoothstep(8.0, 18.0, s.height);
    let bank = 1.0 - smoothstep(12.0, 32.0, (x - creek_x(z)).abs());
    let edge = 4.0 * s.meadow * (1.0 - s.meadow);
    let patch = smoothstep(0.25, 0.75, fbm(x / 47.0, z / 47.0, 2, 71));
    let shelter = 1.0 - s.exposure;
    let deep = 1.0 - smoothstep(0.03, 0.20, s.slope);
    let knoll = (0.10 + 1.4 * sun * sun + 0.45 * edge) * (1.0 - 0.8 * s.moisture) * deep;
    let glade = (0.08 + bank * s.moisture + 0.5 * edge + 0.8 * (1.0 - deep))
        * (0.45 + sun)
        * (0.45 + 1.4 * patch);
    let shade = (0.15 + s.moisture) * (1.5 - sun) * shelter * deep * (1.45 - patch);
    let evergreen = ridge * (1.0 + s.exposure + 0.6 * (1.0 - sun));
    let broad = (1.0 - 0.95 * ridge) * (knoll + glade + shade);
    if roll * (evergreen + broad) < evergreen {
        return Stand::Ridge;
    }
    let choice = (roll * (evergreen + broad) - evergreen) / (1.0 - 0.95 * ridge);
    if choice < knoll {
        Stand::Knoll
    } else if choice < knoll + glade {
        Stand::Glade
    } else {
        Stand::Shade
    }
}

/// Mature peers compete for the same light. A shade-tolerant recruit can
/// establish under an older crown. Light-demanding recruits stay at its rim.
pub(super) fn separation(a: &LandscapeTree, b: &LandscapeTree) -> f64 {
    let (older, younger) = if (a.age, a.seed) >= (b.age, b.seed) {
        (a, b)
    } else {
        (b, a)
    };
    let veteran = smoothstep(52.0, 68.0, older.age);
    let competition = if younger.age > 25.0 {
        0.72 + 0.19 * veteran
    } else if younger.stand == Stand::Shade {
        0.43 + 0.12 * veteran
    } else {
        0.50 + 0.27 * older.canopy_density() + 0.12 * veteran
    };
    MIN_GAP.max(competition * (older.crown_radius_m() + younger.crown_radius_m()))
}
