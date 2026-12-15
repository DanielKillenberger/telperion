//! One point between two families. Every parameter of a family is a number, so
//! a blend is per-field linear interpolation at one seed: no field is a switch,
//! every point between two valid rows is itself a valid family, and a
//! transition between two presets has no frame where the tree changes kind.
use crate::{
    bias::SupernaturalParams,
    catalogue::{linear, walk},
    presets::{space::Space, Family},
    Error, Result,
};

/// The family at `t` between `a` and `b`, where 0 is `a` and 1 is `b`, both
/// returned unchanged. The two rows are read at one seed — the result carries
/// `a`'s, and the caller sets the seed it wants on both before it asks.
///
/// Angles take the shortest path between their two bearings. Counts are
/// rounded last, and the leaf's counts are rounded the way its own rule
/// demands: lobes down and sections up, so a margin that is legal at both ends
/// is legal in between. A supernatural field that is off carries no amplitude,
/// which is how the bias itself reads it, so a family that switches the terms
/// on ramps up from nothing.
pub fn families(a: &Family, b: &Family, t: f64) -> Result<Family> {
    if !t.is_finite() || !(0.0..=1.0).contains(&t) {
        return Err(Error::InvalidInput("blend parameter"));
    }
    mixed(a, b, t)
}

/// The weighted centroid of `points` at `shares`.
pub fn centroid(points: &[(&Family, f64)]) -> Result<Family> {
    let total: f64 = points.iter().map(|(_, w)| w).sum();
    let bad = |w: &f64| !w.is_finite() || *w < 0.0;
    if points.iter().any(|(_, w)| bad(w)) || !(total > 0.0 && total.is_finite()) {
        return Err(Error::InvalidInput("blend weights"));
    }
    // Shares, so weights near the largest double weigh as their ratios do.
    let shares: Vec<(&Family, f64)> = points.iter().map(|&(p, w)| (p, w / total)).collect();
    let (first, rest) = shares.split_first().expect("a positive total has a point");
    let (mut mean, mut seen) = (first.0.clone(), first.1);
    for &(point, share) in rest {
        seen += share;
        if seen > 0.0 {
            mean = mixed(&mean, point, share / seen)?;
        }
    }
    mean.traits.form.apical_relax_height_m = apical_relax_height_centroid(&shares);
    mean.traits.form.stem_fork_height_m = led(&shares, stem_fork_height);
    mean.traits.form.stem_fork_spread_m = led(&shares, stem_fork_spread);
    mean.traits.form.trunk_swell_at = led(&shares, trunk_swell_at);
    Ok(mean)
}

/// Every row `t` of the way from `a` to `b`, before the size is matched.
fn mixed(a: &Family, b: &Family, t: f64) -> Result<Family> {
    if t == 0.0 {
        return Ok(a.clone());
    }
    if t == 1.0 {
        return Ok(b.clone());
    }
    let mut f = a.clone();
    // Every row whose entry names its own walk moves by it; the rest are
    // coupled to each other and walk below.
    walk(a, b, t, &mut f);
    // A card is the blade with no anatomy at all, and it carries neither lobes
    // nor roundness: a walk from a card to a leaf is a leaf.
    f.element.card = a.element.card && b.element.card;
    f.skeleton.bias.supernatural = supernatural(
        a.skeleton.bias.supernatural,
        b.skeleton.bias.supernatural,
        t,
    );
    let (ga, gb) = (
        a.skeleton.resolved_growth(a.skeleton.attractors)?,
        b.skeleton.resolved_growth(b.skeleton.attractors)?,
    );
    let (oa, ob) = (a.skeleton.growth, b.skeleton.growth);
    let g = &mut f.skeleton.growth;
    let set = |from: Option<f64>, to: Option<f64>, ra, rb| overridden(from, to, ra, rb, t);
    g.influence_radius = set(
        oa.influence_radius,
        ob.influence_radius,
        ga.influence_radius,
        gb.influence_radius,
    );
    g.kill_distance = set(
        oa.kill_distance,
        ob.kill_distance,
        ga.kill_distance,
        gb.kill_distance,
    );
    g.step_distance = set(
        oa.step_distance,
        ob.step_distance,
        ga.step_distance,
        gb.step_distance,
    );
    g.trunk_height = set(
        oa.trunk_height,
        ob.trunk_height,
        ga.trunk_height,
        gb.trunk_height,
    );
    g.max_turn_per_step = set(
        oa.max_turn_per_step,
        ob.max_turn_per_step,
        ga.max_turn_per_step,
        gb.max_turn_per_step,
    );
    g.max_nodes = (oa.max_nodes.is_some() || ob.max_nodes.is_some())
        .then(|| linear(ga.max_nodes as f64, gb.max_nodes as f64, t).round() as usize);
    f.space = Space;
    f.supernatural = crate::supernatural::blend(a, b, t);
    f.traits.form.apical_relax_height_m = apical_relax_height(a, b, t);
    let ends = [(a, 1.0 - t), (b, t)];
    f.traits.form.stem_fork_height_m = led(&ends, stem_fork_height);
    f.traits.form.stem_fork_spread_m = led(&ends, stem_fork_spread);
    f.traits.form.trunk_swell_at = led(&ends, trunk_swell_at);
    Ok(f)
}

/// The height stems fork at and how strongly they fork there.
fn stem_fork_height(f: &Family) -> (f64, f64) {
    let form = &f.traits.form;
    (form.stem_fork_height_m, form.stem_fork)
}

/// How far about its height a fork reaches and how strongly stems fork.
fn stem_fork_spread(f: &Family) -> (f64, f64) {
    let form = &f.traits.form;
    (form.stem_fork_spread_m, form.stem_fork)
}

/// Where a bole's swelling peaks and how far the bole swells.
fn trunk_swell_at(f: &Family) -> (f64, f64) {
    let form = &f.traits.form;
    (form.trunk_swell_at, form.trunk_swell)
}

/// A row that lies dormant until another wakes it, between `points` at
/// their shares: each point's value counts by how far its waking row is on,
/// so a dormant point's value, which draws nothing, pulls nothing. Where no
/// point is awake the values mix by their shares alone, and stay dormant.
/// `row` reads a point's value and how far it is awake.
fn led(points: &[(&Family, f64)], row: impl Fn(&Family) -> (f64, f64)) -> f64 {
    // A mean lies between the values it weighs, and so inside the row's
    // range: its rounding is held to them.
    let mix = |weigh: &dyn Fn(f64, f64) -> f64| -> Option<f64> {
        let (mut sum, mut total) = (0.0, 0.0);
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for &(p, share) in points {
            let (value, awake) = row(p);
            let w = weigh(share, awake);
            if w > 0.0 {
                (sum, total) = (sum + w * value, total + w);
                (low, high) = (low.min(value), high.max(value));
            }
        }
        (total > 0.0).then(|| (sum / total).clamp(low, high))
    };
    mix(&|share, awake| share * awake)
        .or_else(|| mix(&|share, _| share))
        .unwrap_or(f64::NAN)
}

fn apical_relax_height_hi() -> f64 {
    crate::catalogue::entry("/traits/form/apicalRelaxHeightM")
        .expect("apicalRelaxHeightM catalogue entry")
        .info()
        .bounds
        .high
}

fn effective_apical_relax_height(f: &Family, hi: f64) -> f64 {
    let r = f.traits.form.apical_relax_height_m;
    if r > 0.0 {
        r
    } else {
        f.traits.form.height_scale.min(hi)
    }
}

/// At zero `apical_relax_height_m` falls back to `height_scale`, so a mixed
/// endpoint interpolates effective relaxation heights (bounded by the row's
/// upper limit) rather than jumping from `height_scale` down near zero.
fn apical_relax_height(a: &Family, b: &Family, t: f64) -> f64 {
    let (ra, rb) = (
        a.traits.form.apical_relax_height_m,
        b.traits.form.apical_relax_height_m,
    );
    if ra == 0.0 && rb == 0.0 {
        0.0
    } else {
        let hi = apical_relax_height_hi();
        linear(
            effective_apical_relax_height(a, hi),
            effective_apical_relax_height(b, hi),
            t,
        )
        .min(hi)
    }
}

/// Permutation-invariant centroid for `apical_relax_height_m`: stays dormant at
/// zero when every positive-weight point is dormant, otherwise averages each
/// positive-weight point's effective relaxation height directly.
fn apical_relax_height_centroid(shares: &[(&Family, f64)]) -> f64 {
    let any_active = shares
        .iter()
        .any(|&(p, s)| s > 0.0 && p.traits.form.apical_relax_height_m > 0.0);
    if any_active {
        let hi = apical_relax_height_hi();
        let sum: f64 = shares
            .iter()
            .filter(|&&(_, s)| s > 0.0)
            .map(|&(p, s)| s * effective_apical_relax_height(p, hi))
            .sum();
        sum.min(hi)
    } else {
        0.0
    }
}

/// A growth override neither row states is left to the envelope, as it was on
/// both; one either row states walks between the two resolved distances, so the
/// walk is continuous where one row overrides and the other does not.
fn overridden(from: Option<f64>, to: Option<f64>, a: f64, b: f64, t: f64) -> Option<f64> {
    (from.is_some() || to.is_some()).then(|| linear(a, b, t))
}

/// A field that is off has no amplitude — the bias reads a disabled row as the
/// zero one — so the walk interpolates what each side actually applies, and the
/// terms rise from nothing rather than arriving at one frame.
fn supernatural(a: SupernaturalParams, b: SupernaturalParams, t: f64) -> SupernaturalParams {
    let applied = |p: SupernaturalParams| {
        if p.enabled {
            p
        } else {
            SupernaturalParams::NONE
        }
    };
    let (from, to) = (applied(a), applied(b));
    SupernaturalParams {
        enabled: a.enabled || b.enabled,
        writhe_amplitude: linear(from.writhe_amplitude, to.writhe_amplitude, t),
        writhe_wavelength: linear(from.writhe_wavelength, to.writhe_wavelength, t),
        max_writhe_magnitude: linear(a.max_writhe_magnitude, b.max_writhe_magnitude, t),
        spiral_rate: linear(from.spiral_rate, to.spiral_rate, t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::catalogue::degrees;

    #[test]
    fn a_walk_rounds_each_kind_of_number_the_way_its_rule_demands() {
        assert_eq!(linear(2.0, 4.0, 0.25), 2.5);
        // The shorter arc across the wrap, not the long way round, and a walk
        // between two positive bearings stays positive.
        assert_eq!(degrees(10.0, 350.0, 0.5), 0.0);
        assert_eq!(degrees(350.0, 10.0, 0.5), 360.0);
        assert_eq!(degrees(55.0, 88.0, 0.5), 71.5);
        // Counts round to the nearest, lobes down and sections up, on the
        // rows that carry them.
        let (mut a, mut b) = (Family::default(), Family::default());
        (
            a.skeleton.habit.laterals_per_station,
            b.skeleton.habit.laterals_per_station,
        ) = (1, 4);
        (a.element.lobe_count, b.element.lobe_count) = (0, 5);
        (a.element.axial_segments, b.element.axial_segments) = (20, 40);
        (a.skeleton.attractors, b.skeleton.attractors) = (0, 1000);
        let at = |t| families(&a, &b, t).unwrap();
        assert_eq!(
            (
                at(0.5).skeleton.habit.laterals_per_station,
                at(0.1).skeleton.habit.laterals_per_station
            ),
            (3, 1)
        );
        assert_eq!(
            (at(0.99).element.lobe_count, at(0.01).element.axial_segments),
            (4, 21)
        );
        assert_eq!(at(0.4).skeleton.attractors, 400);
        // An override neither row states stays the envelope's to answer.
        assert_eq!(overridden(None, None, 1.0, 2.0, 0.5), None);
        assert_eq!(overridden(None, Some(2.0), 1.0, 2.0, 0.5), Some(1.5));
    }

    #[test]
    fn a_walk_between_two_material_rows_stays_a_row_a_leaf_can_be_drawn_from() {
        // Both ends of a range interpolate linearly, so a point between two
        // valid rows is valid: no walk needs re-validating, and none of it has
        // a frame where the leaves have no colour to take.
        let mut from = crate::presets::Preset::OregonWhiteOak.parameters();
        let mut to = crate::presets::Preset::NorwaySpruce.parameters();
        // The two rows' ranges are deliberately unequal at both ends, which is
        // what a walk between them has to survive.
        (from.material.hue_range_low, from.material.hue_range_high) = (-0.4, 0.1);
        (to.material.hue_range_low, to.material.hue_range_high) = (-0.05, 0.45);
        for step in 0..=10 {
            let t = f64::from(step) / 10.0;
            let walked = families(&from, &to, t).unwrap().material;
            assert_eq!(walked.validate(), Ok(()), "the row at {t} is not a row");
        }
        let half = families(&from, &to, 0.5).unwrap().material;
        assert!(
            (half.bark_red - (from.material.bark_red + to.material.bark_red) / 2.0).abs() < 1e-12
        );
        assert!(
            (half.interior_darkening
                - (from.material.interior_darkening + to.material.interior_darkening) / 2.0)
                .abs()
                < 1e-12
        );
    }

    #[test]
    fn a_field_that_is_off_walks_up_from_nothing() {
        let off = SupernaturalParams {
            enabled: false,
            writhe_amplitude: 9.0,
            writhe_wavelength: 9.0,
            spiral_rate: 9.0,
            max_writhe_magnitude: 0.9,
        };
        let on = SupernaturalParams {
            enabled: true,
            writhe_amplitude: 0.1,
            writhe_wavelength: 0.5,
            spiral_rate: 2.0,
            max_writhe_magnitude: 0.9,
        };
        let half = supernatural(off, on, 0.5);
        assert!(half.enabled);
        assert_eq!(half.writhe_amplitude, 0.05);
        assert_eq!(half.spiral_rate, 1.0);
        assert_eq!(supernatural(off, off, 0.5), SupernaturalParams::NONE);
    }

    /// A walk from one stem to forking stems, or from a plain bole to a
    /// swollen one, holds the awake end's fork height and peak from its
    /// first step, and a centroid reads the same whatever order its points
    /// come in.
    #[test]
    fn rows_a_dormant_end_cannot_draw_follow_the_end_that_is_awake() {
        let make = |fork: f64, height: f64, swell: f64, at: f64| {
            let mut f = crate::presets::Preset::SilverBirch.parameters();
            let form = &mut f.traits.form;
            form.stem_fork = fork;
            form.stem_fork_height_m = height;
            form.trunk_swell = swell;
            form.trunk_swell_at = at;
            f
        };
        let plain = make(0.0, 0.0, 0.0, 0.45);
        let mut clump = make(0.8, 1.5, 2.0, 0.30);
        clump.traits.form.stem_fork_spread_m = 0.7;
        for t in [1e-9, 0.25, 0.5, 0.999] {
            let f = families(&plain, &clump, t).unwrap().traits.form;
            assert!(f64::abs(f.stem_fork - 0.8 * t) < 1e-12);
            assert!(f64::abs(f.trunk_swell - 2.0 * t) < 1e-12);
            assert!(f64::abs(f.stem_fork_height_m - 1.5) < 1e-12, "{t}");
            assert!(f64::abs(f.stem_fork_spread_m - 0.7) < 1e-12, "{t}");
            assert!(f64::abs(f.trunk_swell_at - 0.30) < 1e-12, "{t}");
        }
        let ends = [(0.0, &plain), (1.0, &clump)];
        for (t, end) in ends {
            let f = families(&plain, &clump, t).unwrap();
            assert_eq!(f.traits.form, end.traits.form);
        }
        // Two awake ends weigh by how far each is awake: forks of 0.2 and 0.4
        // at 1 m and 4 m, and swells 1 and 3 at 0.2 and 0.6.
        let (a, b) = (make(0.2, 1.0, 1.0, 0.2), make(0.4, 4.0, 3.0, 0.6));
        let f = families(&a, &b, 0.5).unwrap().traits.form;
        assert!(f64::abs(f.stem_fork_height_m - 3.0) < 1e-12);
        assert!(f64::abs(f.trunk_swell_at - 0.5) < 1e-12);
        // Two dormant ends mix by their shares and stay dormant.
        let (a, b) = (make(0.0, 2.0, 0.0, 0.2), make(0.0, 4.0, 0.0, 0.6));
        let f = families(&a, &b, 0.25).unwrap().traits.form;
        assert!(f64::abs(f.stem_fork_height_m - 2.5) < 1e-12);
        assert!(f64::abs(f.trunk_swell_at - 0.3) < 1e-12);
        assert_eq!((f.stem_fork, f.trunk_swell), (0.0, 0.0));
        // A lone awake end at its row's bound stays on it, and in range:
        // the mean's rounding once left it an ulp outside.
        for (at, t) in [(0.85, 0.01), (0.1, 0.09)] {
            let f = families(&plain, &make(0.0, 0.0, 1.0, at), t).unwrap();
            assert_eq!(f.traits.form.trunk_swell_at, at);
            f.validate().unwrap();
        }
        let mut wide = make(1.0, 20.0, 0.0, 0.45);
        wide.traits.form.stem_fork_spread_m = 12.0;
        let f = families(&plain, &wide, 0.07).unwrap();
        assert_eq!(f.traits.form.stem_fork_height_m, 20.0);
        assert_eq!(f.traits.form.stem_fork_spread_m, 12.0);
        f.validate().unwrap();
        let c = make(0.5, 6.0, 0.5, 0.8);
        let perms = [
            [&plain, &clump, &c],
            [&plain, &c, &clump],
            [&clump, &plain, &c],
            [&clump, &c, &plain],
            [&c, &plain, &clump],
            [&c, &clump, &plain],
        ];
        for perm in perms {
            let out = centroid(&[(perm[0], 1.0), (perm[1], 2.0), (perm[2], 1.0)]).unwrap();
            assert!(out.validate().is_ok());
            let weight = |p: &Family| if std::ptr::eq(p, perm[1]) { 2.0 } else { 1.0 };
            let (wp, wc) = (weight(&clump), weight(&c));
            let f = out.traits.form;
            let height = (wp * 0.8 * 1.5 + wc * 0.5 * 6.0) / (wp * 0.8 + wc * 0.5);
            let at = (wp * 2.0 * 0.30 + wc * 0.5 * 0.8) / (wp * 2.0 + wc * 0.5);
            assert!(f64::abs(f.stem_fork_height_m - height) < 1e-12);
            assert!(f64::abs(f.trunk_swell_at - at) < 1e-12);
        }
    }

    #[test]
    fn apical_relax_height_centroid_is_permutation_invariant() {
        let make = |height_scale: f64, relax_h: f64| {
            let mut f = crate::presets::Preset::OregonWhiteOak.parameters();
            f.traits.form.height_scale = height_scale;
            f.traits.form.apical_relax_height_m = relax_h;
            f
        };
        let a = make(180.0, 0.0);
        let b = make(20.0, 0.0);
        let c = make(20.0, 10.0);
        // Effective relaxation heights: min(180, 60)=60, min(20, 60)=20, 10 -> mean 30.0.
        let perms = [
            [&a, &b, &c],
            [&a, &c, &b],
            [&b, &a, &c],
            [&b, &c, &a],
            [&c, &a, &b],
            [&c, &b, &a],
        ];
        for perm in perms {
            let out = centroid(&[(perm[0], 1.0), (perm[1], 1.0), (perm[2], 1.0)]).unwrap();
            assert!(out.validate().is_ok());
            assert!(
                (out.traits.form.apical_relax_height_m - 30.0).abs() < 1e-12,
                "got {}",
                out.traits.form.apical_relax_height_m
            );
        }
        // All-dormant positive weights stay dormant even with a zero-weight active point.
        let dormant = centroid(&[(&a, 1.0), (&b, 1.0), (&c, 0.0)]).unwrap();
        assert_eq!(dormant.traits.form.apical_relax_height_m, 0.0);
    }
}
