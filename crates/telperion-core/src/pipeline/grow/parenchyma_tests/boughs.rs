use super::*;
use crate::surface::CambialSite;

fn measure(tag: &str, f: &Family) -> (usize, usize) {
    let seed = f.skeleton.seed;
    let start = std::time::Instant::now();
    let mut g = GrowthSession::begin(f.traits.to_traits(), ModelConstants::default(), seed.into());
    g.grow_to(f.age as u32);
    let elapsed = start.elapsed().as_millis();
    let a = g.arena();
    let mut shoots = 0u64;
    let mut crooks = 0;
    let mut lateral = vec![0u32; a.segs.len()];
    let mut fine = 0;
    let mut boughs = 0;
    let mut max_fan = 0;
    let mut turns = Vec::new();
    let mut knuckle = vec![false; a.segs.len()];
    for (i, s) in a.segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        shoots += a
            .seg_cohorts(i)
            .iter()
            .map(|c| u64::from(c.shoot_count))
            .sum::<u64>();
        let p = s.parent as usize;
        if p >= i || a.segs[p].order == 0 || radius(a, p) < 0.015 {
            continue;
        }
        if s.order == a.segs[p].order {
            boughs += 1;
            if super::super::rng::dot(s.heading_v3(), a.segs[p].heading_v3()) < 0.5_f64.cos() {
                crooks += 1;
                knuckle[i] = true;
                turns.push(swell(a, p));
            }
        } else if radius(a, i) < 0.25 * radius(a, p) {
            lateral[p] += 1;
            fine += 1;
        }
    }
    let clusters = lateral.iter().filter(|&&n| n >= 2).count();
    let mut joint = 0;
    for (i, &n) in lateral.iter().enumerate() {
        max_fan = max_fan.max(n);
        if n >= 2 && knuckle[i] {
            joint += 1;
        }
    }
    let mean_swell = turns.iter().sum::<f64>() / turns.len().max(1) as f64;
    eprintln!("ELBOW {tag} {seed} {max_fan} {joint} {mean_swell:.3}");
    let c = crate::mesh::drawn(f).unwrap().curve;
    let mut folds = 0;
    let mut lips = 0;
    for run in &c.runs {
        if run.root || run.count < 3 {
            continue;
        }
        let pts = &c.points[run.first as usize..][..run.count as usize];
        let sites = CambialSite::on(&c.sites, run.first);
        if !run.trunk
            && pts[1].radius > 0.08
            && (pts[0].radius <= pts[1].radius || pts[1].radius < pts[2].radius)
        {
            lips += 1;
            eprintln!("lip {tag} {seed} run {} {:?}", run.first, pts[1].centre);
        }
        for pair in pts.windows(2) {
            let [x, y] = [pair[0], pair[1]];
            if x.radius.max(y.radius) <= 0.08 {
                continue;
            }
            let angle = x
                .normal
                .cross(x.binormal)
                .dot(y.normal.cross(y.binormal))
                .clamp(-1., 1.)
                .acos();
            if angle * shoulders::reach(sites, x).max(shoulders::reach(sites, y))
                >= x.centre.distance(y.centre)
            {
                folds += 1;
                eprintln!(
                    "fold {tag} {seed} run {} {:?} radius {} angle {}",
                    run.first, x.centre, x.radius, angle
                );
            }
        }
    }
    eprintln!(
        "SAMPLE {tag} {seed} {elapsed} {shoots} {boughs} {crooks} {fine} {clusters} {folds} {lips}"
    );
    if tag != "olive" {
        assert_eq!((folds, lips), (0, 0), "{tag} {seed}");
    }
    (crooks, clusters)
}

#[test]
#[ignore = "Measure the paired RTX gallery controls on both revisions"]
fn bough_measurements() {
    for seed in [1, 7, 13, 42] {
        measure("madagascar", &baobab(seed, false));
        let mut f = baobab(seed, true);
        measure("african", &f);
        if seed == 42 {
            f.age = 12.;
            for v in [0., 0.25, 1., 2.5, 6., 9., 12.] {
                f.traits.wood.storage_parenchyma = v;
                measure(&format!("walk{v}"), &f);
            }
        }

        let mut f = Preset::OregonWhiteOak.parameters();
        f.skeleton.seed = seed;
        f.age = 45.0;
        f.traits.form.height_scale = 10.0;
        f.traits.form.shoot_max_m = 0.45;
        f.traits.form.apical_control = 0.32;
        f.traits.form.sympodial_abort = 0.42;
        f.traits.form.sympodial_order_decay = 0.45;
        f.traits.form.crown_clear_frac = 0.05;
        f.traits.form.crown_clear_strength = 0.0;
        f.traits.form.wander_rad_per_m = 0.42;
        f.traits.form.wander_hi = 1.05;
        f.traits.wood.storage_parenchyma = 1.2;
        f.traits.wood.storage_focus = 0.35;
        f.traits.form.basitony = 0.70;
        measure("olive", &f);
        f.traits.form.basitony = 0.;
        measure("single", &f);
    }
}

#[test]
#[ignore = "Hash the full native mesh for all dormant presets"]
fn bough_dormant_sha() {
    use std::{
        io::{BufWriter, Write},
        process::{Command, Stdio},
    };
    for (i, preset) in ALL.into_iter().enumerate() {
        let f = preset.parameters();
        assert_eq!(f.traits.wood.storage_parenchyma, 0.);
        let m = crate::mesh::build(&f).unwrap();
        let mut sha = Command::new("sha256sum")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        {
            let mut w = BufWriter::new(sha.stdin.take().unwrap());
            write!(w, "{m:?}").unwrap();
            w.flush().unwrap();
        }
        let output = sha.wait_with_output().unwrap();
        assert!(output.status.success());
        eprintln!(
            "HASH {i} {}",
            String::from_utf8(output.stdout).unwrap().trim()
        );
    }
}

fn baobab(seed: u32, african: bool) -> Family {
    let mut f = super::super::umbellate_tests::baobab_family(seed, 0.92);
    f.traits.wood.storage_parenchyma = 12.;
    f.traits.wood.storage_focus = 0.92;
    f.traits.form.basitony = 0.;
    if !african {
        return f;
    }
    f.age = 29.;
    f.traits.wood.storage_focus = 0.5;
    let form = &mut f.traits.form;
    form.branch_readiness = 0.95;
    form.height_scale = 18.;
    form.apical_relax_height_m = 4.5;
    form.crown_clear_frac = 0.30;
    form.lateral_angle_target = 0.85;
    form.apical_control = 0.49;
    form.shoot_max_m = 0.85;
    f
}

#[test]
fn mature_boughs_turn_and_carry_clusters_of_fine_laterals() {
    let mut turns = 0;
    let mut fans = 0;
    for seed in [1, 7, 13, 42] {
        let (elbows, clusters) = measure("african", &baobab(seed, true));
        turns += elbows;
        fans += clusters;
    }
    assert!(turns > 0 && fans > 0, "{turns} turns, {fans} fans");
}
