//! Relative niche weights and local crown competition in the valley.
use super::{creek_x, fbm, site, smoothstep, LandscapeTree, Site, Stand, MIN_GAP};

/// The low flight alternately looks out over meadow on one bank and
/// into trees on the other. Keep the openings through both cohorts so a
/// wave of recruits cannot close the view between the showcase crowns.
fn density(across: f64, z: f64, r: f64) -> f64 {
    let d = across.abs();
    let vista = [(-28.0, 38.0), (30.0, 0.0), (-27.0, -34.0)]
        .into_iter()
        .map(|(bank, bend)| (across - bank).powi(2) + (z - bend).powi(2))
        .fold(f64::INFINITY, f64::min);
    let opening = smoothstep(18.0_f64.powi(2), 32.0_f64.powi(2), vista);
    // Leave the inner bank to the eight showcases along the glide.
    let approach = smoothstep(13.0, 20.0, d).max(smoothstep(65.0, 95.0, z.abs()));
    let flank = smoothstep(110.0, super::FOREST_RADIUS, r);
    let visible = 1.0 - smoothstep(135.0, 220.0, d);
    // The gorge has three times the mean stem density of the skyline.
    // Match their local densities at the join by easing off the gorge
    // and concentrating the skyline on the near, visible shoulders.
    let density = if r < super::FOREST_RADIUS {
        1.0 - 0.74 * flank
    } else {
        1.0 - 0.59 * smoothstep(super::FOREST_RADIUS, 260.0, r)
    };
    density * (1.0 - 0.54 * flank * (1.0 - visible)) * opening * approach
}

/// Broad groves alternate with sparse flanks. The
/// creek supports a richer gallery even where the meadow reaches it.
pub(super) fn retained_site(x: f64, z: f64, r: f64, young: bool, roll: f64) -> Option<Site> {
    let across = x - creek_x(z);
    let density = density(across, z, r);
    if roll >= density {
        return None;
    }
    let d = across.abs();
    let grove = smoothstep(0.46, 0.62, fbm(x / 48.0, z / 48.0, 3, 149));
    let woods = 0.006 + 0.994 * grove;
    let gallery = 1.0 - smoothstep(20.0, 44.0, d);
    let headland = smoothstep(100.0, 190.0, z.abs()) * (1.0 - smoothstep(20.0, 120.0, d));
    // Short-range dispersal already favours the best sites. Reject on the
    // maximum possible cover before sampling terrain height and normals.
    let cover = |meadow: f64| {
        let value = (woods * (1.0 - 0.96 * meadow))
            .max(0.95 * gallery)
            .max(0.85 * headland);
        if young {
            value.sqrt()
        } else {
            value
        }
    };
    if roll >= density * cover(0.0) {
        return None;
    }
    let s = site(x, z);
    let soil = (1.0 - s.rock) * (1.0 - 0.7 * smoothstep(0.08, 0.26, s.slope));
    (roll < density * soil * cover(s.meadow)).then_some(s)
}

/// Positive X and Z slopes receive more long-term sun. Using the horizontal
/// normal directly fades the aspect preference away on level ground.
pub(super) fn niche(s: Site, x: f64, z: f64, shade_cover: f64, roll: f64) -> Stand {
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
    let shade = shade * (1.0 + 4.0 * shade_cover);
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
