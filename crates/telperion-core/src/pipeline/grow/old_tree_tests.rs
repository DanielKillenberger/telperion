//! Longitudinal checks on the same annual session, in grower metres (+Z up).
use super::super::{GrowthSession, ModelConstants};
use crate::presets::Preset;

fn session(p: Preset, seed: u64) -> GrowthSession {
    GrowthSession::begin(
        p.parameters().traits.to_traits(),
        ModelConstants::default(),
        seed,
    )
}

fn measure(g: &GrowthSession) -> (f64, f64, f64, usize, usize, usize, f64) {
    let a = g.arena();
    let pose = g.try_sag().unwrap();
    let n = a.segs.len();
    let mut leafy = vec![false; n];
    let mut length = vec![0.; n];
    let mut end: Vec<_> = (0..n).collect();
    let mut h = 0f64;
    let mut low = f64::INFINITY;
    let mut crown = 0f64;
    let mut pitches = Vec::new();
    let mut pooled = 0;
    let mut clearance = f64::INFINITY;
    for (i, s) in a.segs.iter().enumerate().rev() {
        if !s.alive() {
            continue;
        }
        h = h.max(pose.tips[i][2]);
        low = low.min(pose.tips[i][2]);
        if s.order > 0 {
            let r = (s.section / std::f64::consts::PI).sqrt();
            let surface = pose.bases[i][2].min(pose.tips[i][2]) - r;
            assert!(surface > 0., "branch {i} intersects ground at {surface}");
        }
        leafy[i] |= a.seg_leaf_area(i) > 0.;
        if i == 0 {
            continue;
        }
        let p = s.parent as usize;
        leafy[p] |= leafy[i];
        length[i] += s.length;
        if a.segs[p].order == s.order {
            end[p] = end[i];
            length[p] = length[i];
        } else if s.order == 1 && leafy[i] && length[i] >= 1. {
            let [x, y, z] = pose.bases[i];
            let [u, v, w] = pose.tips[end[i]];
            crown = crown.max(z);
            pitches.push((w - z).atan2((u - x).hypot(v - y)).to_degrees());
            let surface = w - (a.segs[end[i]].section / std::f64::consts::PI).sqrt();
            clearance = clearance.min(surface);
            pooled += usize::from(surface <= 0.251);
        }
    }
    assert!(
        leafy[0] && low > 0.,
        "age {}: live foliage {}, minimum tip {low}",
        g.committed(),
        leafy[0]
    );
    if clearance.is_finite() {
        eprintln!("lowest primary surface {clearance:.5}");
    }
    pitches.sort_by(f64::total_cmp);
    let steep = pitches.iter().filter(|&&a| a < -60.).count();
    let median = pitches.get(pitches.len() / 2).copied().unwrap_or_default();
    (h, crown, median, steep, pitches.len(), pooled, low)
}

#[test]
fn spruce_stands() {
    let seed = 42;
    let mut g = session(Preset::NorwaySpruce, seed);
    for y in [80, 250] {
        g.grow_to(y);
        let (h, crown, pitch, steep, count, pooled, low) = measure(&g);
        eprintln!("spruce {seed}@{y} H {h:.3} crown {crown:.3} pitch {pitch:.2} steep {steep}/{count} pooled {pooled} min {low:.4}");
        if y == 80 {
            // Measured on the fuller spruce the owner accepted on 26 Dec 2026;
            // the rows before it stood 40.9 m tall.
            assert!((h / 33.566 - 1.).abs() < 0.1);
        } else {
            let pose = g.try_sag().unwrap();
            let radius_above = |z: f64| {
                pose.tips
                    .iter()
                    .enumerate()
                    .filter(|(i, t)| g.arena().segs[*i].alive() && t[2] >= z)
                    .map(|(_, t)| t[0].hypot(t[1]))
                    .fold(0., f64::max)
            };
            let radius = radius_above(0.);
            let upper = radius_above(0.8 * h);
            eprintln!("spruce {seed}@{y} radius {radius:.3} upper {upper:.3}");
            // Seeds 1 to 8 reach 10.0, 8.2, 9.1, 7.2, 7.3, 8.9, 8.2 and 7.4 m
            // out, some 48 m tall: a slender cone still.
            assert!((4.0..=10.5).contains(&radius) && upper < radius);
        }
        assert!(crown >= 0.85 * h && pitch > -45. && steep * 2 < count);
        // An open spruce's lowest limbs sweep the ground: one or two, no skirt of them.
        assert!(
            pooled * 50 < count,
            "{pooled} of {count} limbs lie on the ground"
        );
    }
    let grown = g.into_grown();
    assert!(grown.max_eps_stock < 1e-11 && grown.max_eps_flow < 1e-11);
}

#[test]
fn palm_stands() {
    let mut g = session(Preset::DatePalm, 42);
    for y in [80, 160, 200, 250] {
        g.grow_to(y);
        let (h, ..) = measure(&g);
        let p = g.try_sag().unwrap();
        let top = p.tips.last().unwrap();
        eprintln!("palm {y}: H {h:.3} tip {top:?}");
        if y == 80 {
            assert!((h / 29.416 - 1.).abs() < 0.1);
        }
        assert!(top[2] > top[0].hypot(top[1]) && h > 25.);
    }
}

#[test]
fn broadleaf_and_synthetic_crowns() {
    // Height and highest leafy primary at age 80, the mean of seeds 1 to 8.
    // Measured again once trees bent by their load: at the mean of 16 seeds a
    // birch is then 2 % taller, an oak 13 %, a beech 3 % lower, Laurelin 10 % and
    // Telperion 9 % taller. And once more when they grew among their neighbours,
    // each species fitted anew by its photographs.
    for (preset, base, crown) in [
        (Preset::SilverBirch, 22.082, 20.435),
        (Preset::OregonWhiteOak, 15.652, 13.540),
        (Preset::EuropeanBeech, 15.049, 13.709),
        (Preset::Ordinary, 15.633, 13.644),
        (Preset::Telperion, 12.227, 9.745),
        (Preset::Laurelin, 12.329, 10.056),
    ] {
        let (mut high, mut top) = (0., 0.);
        for seed in 1..=8 {
            let mut g = session(preset, seed);
            g.grow_to(80);
            let metrics = measure(&g);
            assert!(metrics.4 > 0);
            high += metrics.0 / 8.;
            top += metrics.1 / 8.;
            if seed == 1 && matches!(preset, Preset::EuropeanBeech) {
                g.grow_to(250);
                let old = measure(&g);
                eprintln!("{preset:?} 250: {old:.3?}");
                assert!(old.0 > metrics.0 && old.4 > 0);
            }
        }
        eprintln!("{preset:?} 80: {high:.3} {top:.3}");
        assert!((high / base - 1.).abs() < 0.1);
        assert!((top / crown - 1.).abs() < 0.2);
    }
}

fn mature_crown(preset: Preset) {
    let mut g = session(preset, 42);
    g.grow_to(250);
    let metrics = measure(&g);
    eprintln!("{preset:?} 250: {metrics:.3?}");
    assert!(metrics.4 > 0);
}

#[test]
fn oak_crown() {
    mature_crown(Preset::OregonWhiteOak);
}

#[test]
fn birch_crown() {
    mature_crown(Preset::SilverBirch);
}

#[test]
fn shade_retires_lower_apices_even_with_existing_leaves() {
    use super::super::pass2::{run_pass2a_summer, run_pass2b_turnover};
    use super::LightField;

    let mut g = session(Preset::NorwaySpruce, 42);
    g.grow_to(12);
    let tr = g.traits();
    let mc = ModelConstants::default();
    let h = g
        .arena()
        .segs
        .iter()
        .map(|s| s.tip_v3()[2])
        .fold(0., f64::max);
    let r = tr.r_ls(h, &mc);
    let n = tr.n_sap(13, &mc);
    let tips: Vec<_> = g
        .arena()
        .segs
        .iter()
        .enumerate()
        .filter(|(i, s)| {
            s.alive()
                && s.order > 0
                && s.terminal_alive()
                && s.tip_v3()[2] < h * 0.5
                && g.arena().seg_leaf_area(*i) > 0.
        })
        .map(|(i, _)| i)
        .collect();
    let survivors = |light: &LightField| {
        let mut a = g.arena().clone();
        let summer = run_pass2a_summer(&mut a, light, r, n, tr, &mc);
        run_pass2b_turnover(&mut a, &summer, light, r, n, 13, tr, &mc);
        tips.iter().filter(|&&i| a.segs[i].terminal_alive()).count()
    };
    let deposits: Vec<_> = tips
        .iter()
        .map(|&i| (g.arena().segs[i].tip_v3(), 100.))
        .collect();
    assert!(survivors(&LightField::build(&[], tr.extinction_k)) > 0);
    assert_eq!(survivors(&LightField::build(&deposits, tr.extinction_k)), 0);
}

#[test]
fn descending_branch_skips_contact_when_its_fine_tip_is_clear() {
    let g = session(Preset::NorwaySpruce, 42);
    let mut tr = *g.traits();
    tr.rho_green = 0.;
    tr.leaf_wet_kg_m2 = 0.;
    let mut a = g.arena().clone();
    let mut check = |offset: f64| {
        let s = &mut a.segs[0];
        s.order = 1;
        s.section = std::f64::consts::PI * 0.005f64.powi(2);
        s.length = 0.2;
        let tip_z = 0.255 + tr.fine_shoot_len_m + offset;
        s.base = [0., 0., (tip_z + 0.999 * s.length) as f32];
        s.heading = [(1. - 0.999f32.powi(2)).sqrt(), 0., -0.999];
        s.tip = [s.heading[0] * s.length as f32, 0., tip_z as f32];
        super::super::sag::sag_tree(&a, &tr).tips[0]
    };
    let above = check(1e-6);
    let below = check(-1e-6);
    assert!((below[0] - above[0]).abs() < 1e-6);
}

#[test]
fn differentiation_and_annual_state_survive_blends_and_pauses() {
    let a = Preset::EuropeanBeech.parameters();
    let b = Preset::NorwaySpruce.parameters();
    let mc = ModelConstants::default();
    for t in [0., 0.25, 0.5, 0.75, 1.] {
        let tr = crate::blend::families(&a, &b, t)
            .unwrap()
            .traits
            .to_traits();
        let leader = tr.differentiation(0, &mc);
        let lateral = tr.differentiation(1, &mc);
        assert_eq!(tr.planarity_at(leader), 0.);
        assert!((tr.whorl_at(leader) - t * b.traits.form.whorl_strength).abs() < 1e-9);
        assert!(tr.whorl_at(lateral) < 1e-9);
        let mut one = GrowthSession::begin(tr, mc, 42);
        one.grow_to(24);
        let mut paused = GrowthSession::begin(tr, mc, 42);
        paused.grow_to(12);
        paused.grow_to(24);
        assert_eq!(one.try_sag().unwrap().tips, paused.try_sag().unwrap().tips);
        let snap = paused.into_grown();
        assert!(snap.max_eps_stock < 1e-11 && snap.max_eps_flow < 1e-11);
    }
}

/// A level limb one metre long, `r` metres thick and bearing nothing but
/// itself, and the pitch it stands at once `radii` have been laid in turn. A
/// hand may push it to the pitch `pushed` after its first year.
fn pushed_after(tr: &super::super::traits::Traits, radii: &[f64], pushed: Option<f64>) -> f64 {
    use super::super::sag::{bend_year, SagScratch};
    let mut a = session(Preset::NorwaySpruce, 42).arena().clone();
    let s = &mut a.segs[0];
    s.order = 1;
    s.length = 1.;
    s.base = [0., 0., 5.];
    s.tip = [1., 0., 5.];
    s.heading = [1., 0., 0.];
    s.side = [0., 1., 0.];
    let (mut borne, mut scratch) = (Vec::new(), SagScratch::default());
    for (year, r) in radii.iter().enumerate() {
        if let (1, Some(dip)) = (year, pushed) {
            let (s, dip) = (&mut a.segs[0], dip as f32);
            s.heading = [dip.cos(), 0., dip.sin()];
            s.tip = [dip.cos(), 0., 5. + dip.sin()];
        }
        a.segs[0].section = std::f64::consts::PI * r * r;
        bend_year(&mut a, tr, &mut borne, &mut scratch).unwrap();
    }
    let s = &a.segs[0];
    f64::from(s.tip[2] - s.base[2]).atan2(f64::from(s.tip[0]))
}

fn pitch_after(tr: &super::super::traits::Traits, radii: &[f64]) -> f64 {
    pushed_after(tr, radii, None)
}

#[test]
fn a_limb_keeps_the_bend_its_thinner_wood_took() {
    let mut tr = *session(Preset::NorwaySpruce, 42).traits();
    (tr.reaction_strain, tr.primary_radius_m) = (0., 0.001);
    let young = pitch_after(&tr, &[0.003]);
    assert!(young < -0.1, "a thin shoot sinks: {young}");
    // The same shoot, five times as stiff once it is half as thick again,
    // does not rise: what the year added sinks it further.
    let old = pitch_after(&tr, &[0.003, 0.0045]);
    assert!(old < young, "{old} {young}");
    let stiff = pitch_after(&tr, &[0.0045]);
    assert!(
        stiff > 0.5 * old,
        "wood thick from the start holds: {stiff} {old}"
    );
    // An unchanged load moves nothing more.
    let still = pitch_after(&tr, &[0.003; 6]);
    assert!((still - young).abs() < 0.02, "{still} {young}");
}

#[test]
fn a_widening_limb_turns_back_to_the_pitch_it_was_laid_at_and_a_starved_one_does_not() {
    let mut tr = *session(Preset::NorwaySpruce, 42).traits();
    (tr.rho_green, tr.leaf_wet_kg_m2) = (0., 0.);
    // Laid level, then pushed half a radian down or up.
    for pushed in [-0.5, 0.5] {
        let back = pushed_after(&tr, &[0.002, 0.004], Some(pushed));
        assert!(back.abs() < 0.9 * 0.5 && back * pushed > 0., "{back}");
        assert!((pushed_after(&tr, &[0.002, 0.002], Some(pushed)) - pushed).abs() < 1e-6);
    }
    assert!(pushed_after(&tr, &[0.002, 0.004], None).abs() < 1e-6);
}

#[test]
fn overtaking_leader_shares_only_the_stem_below_its_insertion() {
    use super::super::pass2::run_pass2a_summer;
    let g = session(Preset::NorwaySpruce, 42);
    let tr = g.traits();
    let mc = ModelConstants::default();
    let mut a = g.arena().clone();
    let root = a.segs[0];
    for (station, height) in [(0.5, 4.), (0.9, 2.), (0.25, 2.)] {
        let mut branch = root;
        branch.parent = 0;
        branch.order = 1;
        let z = root.length * station;
        branch.base = [0., 0., z as f32];
        branch.tip = [0., 0., height as f32];
        branch.length = height - z;
        branch.path_len = height;
        branch.cohort_len = 0;
        a.segs.push(branch);
    }
    let n = tr.n_sap(2, &mc);
    let summer = run_pass2a_summer(&mut a, g.last_light(), tr.r_ls(4., &mc), n, tr, &mc);
    assert_eq!(summer.is_main, [true, true, false, false]);
    let full = tr.apical_control.powi(2) * summer.path_sap_tip[0] * tr.c_wood_cr() / n;
    assert!((summer.shared_renewal[2] / full - 0.5).abs() < 1e-12);
    assert!((summer.shared_renewal[3] / full - 0.25).abs() < 1e-12);
}
