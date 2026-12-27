//! Probe only: how each limb stands, by its age.
use super::arena::Arena;
use super::environment_tests::{session, traits_of};
use super::rng::{norm, sub, V3};
use super::sag::SaggedPose;
use super::traits::Traits;
use crate::presets::Preset;

fn pitch(d: V3) -> f64 {
    d[2].atan2(d[0].hypot(d[1])).to_degrees()
}

/// Age, length, pitch at the base, of the chord and at the tip, and how far
/// its side shoots hang, of every limb off the trunk.
pub(super) fn limbs(arena: &Arena, pose: &SaggedPose, year: u32) -> Vec<[f64; 9]> {
    let segs = &arena.segs;
    let n = segs.len();
    let on = |i: usize| segs[i].alive() && segs[i].order == 1;
    let (mut root, mut far) = (vec![usize::MAX; n], vec![0.; n]);
    let mut tip = std::collections::BTreeMap::<usize, usize>::new();
    let mut hang = vec![(0., 0.); n];
    for i in 0..n {
        let p = segs[i].parent as usize;
        if !segs[i].alive() || segs[i].parent == u32::MAX || segs[i].order == 0 {
            continue;
        }
        root[i] = if segs[p].order == 0 { i } else { root[p] };
        far[i] = segs[i].length + if segs[p].order == 0 { 0. } else { far[p] };
        if on(i) {
            let t = tip.entry(root[i]).or_insert(i);
            if far[i] > far[*t] {
                *t = i;
            }
        } else if root[i] != usize::MAX {
            let h = &mut hang[root[i]];
            h.0 += pitch(sub(pose.tips[i], pose.bases[i])) * segs[i].length;
            h.1 += segs[i].length;
        }
    }
    let mut load = vec![0.; n];
    for i in (0..n).rev() {
        if segs[i].alive() {
            load[i] += 0.4 * arena.seg_leaf_area(i) + 960. * (arena.seg_fine_vol(i) + segs[i].section * segs[i].length);
            if segs[i].parent != u32::MAX {
                load[segs[i].parent as usize] += load[i];
            }
        }
    }
    let mut out = Vec::new();
    for (&r, &t) in &tip {
        let mut path = vec![t];
        while *path.last().unwrap() != r {
            path.push(segs[*path.last().unwrap()].parent as usize);
        }
        path.reverse();
        let base = pose.bases[r];
        let part = |mut it: Box<dyn Iterator<Item = &usize> + '_>, from_tip: bool| {
            let end = pose.tips[t];
            it.find(|&&i| {
                let d = if from_tip { norm(sub(end, pose.bases[i])) } else { norm(sub(pose.tips[i], base)) };
                d >= 0.4
            }).map(|&i| if from_tip { pitch(sub(end, pose.bases[i])) } else { pitch(sub(pose.tips[i], base)) })
        };
        let whole = pitch(sub(pose.tips[t], base));
        let first = part(Box::new(path.iter()), false).unwrap_or(whole);
        let last = part(Box::new(path.iter().rev()), true).unwrap_or(whole);
        let side = if hang[r].1 > 0. { hang[r].0 / hang[r].1 } else { f64::NAN };
        out.push([f64::from(year) - f64::from(segs[r].birth_year), far[t], first, whole, last, side, 1e3 * (segs[r].section / std::f64::consts::PI).sqrt(), 1e3 * (segs[t].section / std::f64::consts::PI).sqrt(), load[r]]);
    }
    out
}

/// `NAME:key=value,...;NAME:...` in `P_CASES`, over `P_SEEDS` and `P_AGES`.
#[test]
#[ignore]
fn posture() {
    let list = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
    let preset = match list("P_PRESET", "norway-spruce").as_str() {
        "oregon-white-oak" => Preset::OregonWhiteOak,
        "scots-pine" => Preset::ScotsPine,
        "european-beech" => Preset::EuropeanBeech,
        "weeping-willow" => Preset::WeepingWillow,
        _ => Preset::NorwaySpruce,
    };
    let ages: Vec<u32> = list("P_AGES", "12,25,40,80").split(',').map(|x| x.parse().unwrap()).collect();
    let seeds: Vec<u64> = list("P_SEEDS", "1,9,5").split(',').map(|x| x.parse().unwrap()).collect();
    let cases = list("P_CASES", "today:");
    let runs: Vec<(&str, Traits, u64)> = cases.split(';').flat_map(|c| {
        let (name, sets) = c.split_once(':').unwrap();
        let mut t = traits_of(preset);
        for kv in sets.split(',').filter(|s| !s.is_empty()) {
            let (k, v) = kv.split_once('=').unwrap();
            let v: f64 = v.parse().unwrap();
            match k {
                "share" => t.limb_moe_share = v,
                "creep" => t.creep_ratio = v,
                "strain" => t.reaction_strain = v,
                "leaf" => t.leaf_wet_kg_m2 *= v,
                "apical" => t.apical_control = v,
                "relax" => t.apical_relax = v,
                "relaxH" => t.apical_relax_height_m = v,
                "ready" => t.branch_readiness = v,
                "aim" => t.lateral_angle_target = v,
                "aimHi" => t.lateral_pitch_hi = v,
                "upturn" => t.bough_upturn = v,
                "droop" => (t.twig_droop_lo, t.twig_droop_hi) = (v, v),
                "tropism" => (t.tropism, t.tropism_hi) = (v, v),
                "tlo" => t.tropism = v,
                "thi" => t.tropism_hi = v,
                "ins" => t.insertion_rad = v,
                "lift" => t.limb_lift = v,
                _ => panic!("{k}"),
            }
        }
        seeds.iter().map(move |&s| (name, t, s)).collect::<Vec<_>>()
    }).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|sc| for _ in 0..6 { sc.spawn(|| loop {
        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(&(name, t, seed)) = runs.get(k) else { break };
        let mut g = session(t, seed);
        for &age in &ages {
            g.grow_to(age);
            let (arena, pose) = (g.arena(), g.try_sag().unwrap());
            let live = || (0..arena.segs.len()).filter(|&i| arena.segs[i].alive());
            let high = live().map(|i| pose.tips[i][2]).fold(0., f64::max);
            let span = |a: usize| live().map(|i| pose.tips[i][a]).fold(f64::MIN, f64::max) - live().map(|i| pose.tips[i][a]).fold(f64::MAX, f64::min);
            let leaf: f64 = live().map(|i| arena.seg_leaf_area(i)).sum();
            let shoots: u64 = live().map(|i| arena.seg_cohorts(i).iter().map(|c| u64::from(c.shoot_count)).sum::<u64>()).sum();
            let wide = 0.5 * (span(0) + span(1));
            // Where the leaf sits: root limb age, height share, distance from the trunk, light, area, order.
            let mut limb = vec![usize::MAX; arena.segs.len()];
            for i in 0..arena.segs.len() {
                let q = &arena.segs[i];
                if q.parent != u32::MAX && q.order > 0 {
                    let p = q.parent as usize;
                    limb[i] = if arena.segs[p].order == 0 { i } else { limb[p] };
                }
                let area = arena.seg_leaf_area(i);
                if std::env::var("P_LEAFMAP").is_ok() && q.alive() && area > 0. {
                    let t = pose.tips[i];
                    let born = if limb[i] == usize::MAX { age } else { u32::from(arena.segs[limb[i]].birth_year) };
                    println!("LEAF\t{name}\t{age}\t{seed}\t{}\t{:.3}\t{:.3}\t{:.4}\t{area:.4}\t{}", age - born, t[2] / high, t[0].hypot(t[1]), g.last_light().sample(t), q.order);
                }
            }
            out.lock().unwrap().push((k / seeds.len(), age, format!("{name}\t{age}\t{seed}\t{high:.2}\t{wide:.2}\t{leaf:.0}\t{shoots}\t{:?}", limbs(arena, &pose, age))));
        }
    }); });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|a| (a.0, a.1));
    for (_, _, l) in out { println!("ROW\t{l}"); }
}
