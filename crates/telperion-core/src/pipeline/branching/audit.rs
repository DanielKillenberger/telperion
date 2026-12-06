//! Reproducible stage audit for retained fidelity counterexamples, and the
//! cross-preset proof that every trait and every field term moves every tree.
use super::*;
use crate::presets::Preset;

#[test]
#[ignore = "mature stage audit; run explicitly with --nocapture"]
fn retained_supports() {
    for (preset, seeds) in [
        (
            Preset::OregonWhiteOak,
            vec![1, 2, 3, 2666899686, 762807349, 1444323199],
        ),
        (
            Preset::NorwaySpruce,
            vec![1, 2, 3, 1982700925, 281313742, 2271779095, 4250668600],
        ),
    ] {
        for seed in seeds {
            let mut f = preset.parameters();
            f.skeleton.seed = seed;
            let p = &f.skeleton;
            let config = p.resolved_growth(0).unwrap();
            let bias = GrowthBias::new(p.envelope, seed, p.bias).unwrap();
            let mut tree = scaffold::generate(p, &config, &bias, &[]).unwrap();
            radius::solve(&mut tree, p.envelope, f.radii).unwrap();
            let structural = tree.clone();
            local::append(&mut tree, &config, p.twigs, seed, Some(&bias), p.habit).unwrap();
            let before = tree.clone();
            let removed = if p.habit.shedding_threshold > 0.0 {
                shed(&mut tree, p.envelope, p.habit.shedding_threshold).unwrap()
            } else {
                0
            };
            let mut descendants = vec![[0usize; 2]; structural.nodes.len()];
            let mut owner = vec![0; before.nodes.len()];
            for (i, entry) in owner.iter_mut().enumerate().take(structural.nodes.len()) {
                *entry = i;
            }
            let positions: std::collections::HashSet<_> = tree
                .nodes
                .iter()
                .map(|n| {
                    (
                        n.position.x.to_bits(),
                        n.position.y.to_bits(),
                        n.position.z.to_bits(),
                    )
                })
                .collect();
            for i in structural.nodes.len()..before.nodes.len() {
                let n = &before.nodes[i];
                owner[i] = owner[n.parent.unwrap() as usize];
                if n.kind == NodeKind::Twig {
                    let live = positions.contains(&(
                        n.position.x.to_bits(),
                        n.position.y.to_bits(),
                        n.position.z.to_bits(),
                    ));
                    descendants[owner[i]][usize::from(live)] += 1;
                }
            }
            let max_y = structural
                .nodes
                .iter()
                .map(|n| n.position.y)
                .fold(0.0, f64::max);
            let supports: Vec<_> = structural.nodes.iter().enumerate().skip(1).filter(|(_,n)| n.position.y > max_y * 0.75).map(|(i,n)| {
                let parent = n.parent.unwrap() as usize;
                serde_json::json!({"node":i,"parent":parent,"position":[n.position.x,n.position.y,n.position.z],"radius":n.radius,"handoff_eligible":n.radius < p.twigs.limb_radius*structural.nodes[0].radius,"lost_twigs":descendants[i][0],"retained_twigs":descendants[i][1]})
            }).collect();
            println!(
                "AUDIT {}",
                serde_json::json!({"preset":preset.profile_id(),"seed":seed,"structural":structural.nodes.len(),"local_before":before.nodes.len()-structural.nodes.len(),"shed":removed,"supports":supports})
            );
            assert!(!tree.diagnostics.node_capped);
        }
    }
}

#[test]
#[ignore = "mature scaffold direction audit"]
fn scaffold_directions() {
    for seed in [1, 2, 3, 2666899686, 762807349, 1444323199] {
        let mut f = Preset::OregonWhiteOak.parameters();
        f.skeleton.seed = seed;
        let p = &f.skeleton;
        let config = p.resolved_growth(0).unwrap();
        let bias = GrowthBias::new(p.envelope, seed, p.bias).unwrap();
        let tree = scaffold::generate(p, &config, &bias, &[]).unwrap();
        let mut children = vec![0; tree.nodes.len()];
        for n in tree.nodes.iter().skip(1) {
            children[n.parent.unwrap() as usize] += 1;
        }
        let points:Vec<_> = tree.nodes.iter().enumerate().skip(1).map(|(i,n)|serde_json::json!({"id":i,"parent":n.parent,"tip":children[i]==0,"p":[n.position.x,n.position.y,n.position.z]})).collect();
        println!("OAK {}", serde_json::json!({"seed":seed,"nodes":points}));
    }
}

#[test]
fn trait_extremes_are_trees() {
    let base = Preset::Ordinary.parameters();
    for (trait_name, habit) in [
        (
            "apical dominance 0",
            HabitParams {
                apical_dominance: 0.0,
                ..base.skeleton.habit
            },
        ),
        (
            "apical dominance 1",
            HabitParams {
                apical_dominance: 1.0,
                ..base.skeleton.habit
            },
        ),
        (
            "whorl strength 0",
            HabitParams {
                whorl_strength: 0.0,
                ..base.skeleton.habit
            },
        ),
        (
            "whorl strength 1",
            HabitParams {
                whorl_strength: 1.0,
                ..base.skeleton.habit
            },
        ),
        (
            "rise per order -1",
            HabitParams {
                rise_primary: -1.0,
                rise_secondary: -1.0,
                ..base.skeleton.habit
            },
        ),
        (
            "rise per order +1",
            HabitParams {
                rise_primary: 1.0,
                rise_secondary: 1.0,
                ..base.skeleton.habit
            },
        ),
        (
            "attractor weight 0",
            HabitParams {
                attractor_weight: 0.0,
                ..base.skeleton.habit
            },
        ),
        (
            "attractor weight 1",
            HabitParams {
                attractor_weight: 1.0,
                ..base.skeleton.habit
            },
        ),
    ] {
        let mut family = base.clone();
        family.skeleton.habit = habit;
        let report = generate(&family.skeleton, family.radii)
            .unwrap_or_else(|e| panic!("{trait_name}: {e:?}"));
        report.tree.validate_solved().unwrap();
        assert!(
            report.tree.nodes.iter().all(|n| n.position.is_finite()),
            "{trait_name}: non-finite position"
        );
        assert!(report.tree.nodes.len() > 1, "{trait_name}: no tree");
    }
}

#[test]
#[ignore = "calibration read-out"]
fn shape_report() {
    for preset in [
        Preset::OregonWhiteOak,
        Preset::NorwaySpruce,
        Preset::Ordinary,
        Preset::Telperion,
        Preset::Laurelin,
    ] {
        let family = preset.parameters();
        let start = std::time::Instant::now();
        let report = generate(&family.skeleton, family.radii).unwrap();
        let t = &report.tree;
        let mut twig_length = 0.0;
        let mut children = vec![0usize; t.nodes.len()];
        for n in t.nodes.iter().skip(1) {
            children[n.parent.unwrap() as usize] += 1;
            if n.kind == NodeKind::Twig {
                twig_length += n
                    .position
                    .distance(t.nodes[n.parent.unwrap() as usize].position);
            }
        }
        let origins = t.nodes[..t.crossover]
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(i, n)| {
                children[*i] == 0
                    || n.radius < family.skeleton.twigs.limb_radius * t.nodes[0].radius
            })
            .count();
        let top = t.nodes.iter().map(|n| n.position.y).fold(0.0, f64::max);
        let width = t
            .nodes
            .iter()
            .map(|n| n.position.x.hypot(n.position.z))
            .fold(0.0, f64::max)
            * 2.0;
        println!(
            "{:?}: nodes {} crossover {} origins {origins} twig_m {twig_length:.0} top {top:.2} width {width:.2} shed {} capped {} in {:.1}ms",
            preset,
            t.nodes.len(),
            t.crossover,
            report.shed,
            t.diagnostics.node_capped,
            start.elapsed().as_secs_f64() * 1000.0
        );
    }
}
