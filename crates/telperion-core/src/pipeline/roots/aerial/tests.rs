use super::*;

fn root(time: f64, response: f64, slope: f64) -> RootRun {
    Initial {
        centre: Vec3::Y * 2.,
        origin: Vec3::Y * 2.,
        outward: Vec3::X,
        r: 0.09,
        presence: 1.,
        speed: 1.,
        time,
        clearance: 0.09,
        response,
        strength: 0.5,
        phase: 0.,
        support: 0.09,
    }
    .extend(
        RootBearer {
            node: 1,
            fraction: 0.4,
        },
        &|x, _| slope * x,
    )
    .unwrap()
    .unwrap()
}

#[test]
fn aerial_ground_contact_thickens_in_place() {
    for slope in [0., 0.15, -0.15] {
        let a = root(1., 0.6, slope);
        let b = root(5., 0.6, slope);
        let c = root(14., 0.6, slope);
        let tip = |r: &RootRun| *r.samples.last().unwrap();
        assert!(tip(&a).position.y > 0.5);
        assert!(tip(&b).position.y + tip(&b).radius < slope * tip(&b).position.x);
        assert_eq!(tip(&b).position, tip(&c).position);
        let foot = |r: &RootRun| {
            *r.samples
                .iter()
                .find(|p| (p.position.y - slope * p.position.x).abs() < 1e-6)
                .unwrap()
        };
        assert_eq!(foot(&b).position, foot(&c).position);
        assert!(foot(&c).radius > foot(&b).radius);
        assert!(
            a.samples[0].radius < b.samples[0].radius && b.samples[0].radius < c.samples[0].radius
        );
        assert!(tip(&c).position.x > 2. * tip(&root(14., 6., slope)).position.x);
        let mut radius = 0.;
        for step in 100..500 {
            let next = root(step as f64 * 0.01, 0.6, slope).samples[0].radius;
            assert!(next >= radius && next - radius < 0.005);
            radius = next;
        }
    }
}

#[cfg(feature = "geometry")]
#[test]
fn aerial_bearers_and_volume_follow_the_grown_tree() {
    use crate::{
        pipeline::{build, Request},
        presets::Preset,
    };
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 28.;
    family.traits.form.apical_control = 0.4;
    family.traits.roots.adventitious_rooting = 1.;
    family.traits.roots.aerial_persistence = 1.;
    family.traits.roots.root_gravitropism = 1.;
    let mut sites = Vec::new();
    // Of seeds 1 to 16, 2 have no aerial root with a fillet, seed 1 among them.
    for (seed, plate) in [(2, 0.), (7, 0.), (7, 1.)] {
        family.skeleton.seed = seed;
        family.traits.roots.plate = plate;
        let built = build(&family, Request::drawn()).unwrap();
        let tree = &built.skeleton.tree;
        let curve = built.outputs.curve.unwrap();
        assert_eq!(curve.collars.is_empty(), plate == 0.);
        assert!(
            roots_volume(&tree.roots, &|_, _| 0.)
                <= family.traits.wood.coarse_root_ratio * shoot_volume(tree) + 1e-10
        );
        let mut origins = Vec::new();
        let mut limb = false;
        let mut stem = false;
        for run in tree.roots.iter().filter(|r| r.bearer.is_some()) {
            let b = run.bearer.unwrap();
            let node = &tree.nodes[b.node as usize];
            let p = tree.nodes[node.parent.unwrap() as usize].position;
            let origin = run.samples[0].position;
            assert!(origin.distance(p + (node.position - p) * b.fraction) < 1e-9);
            assert!(run.collar.is_none() && run.parent.is_none());
            assert!(run.samples.windows(2).all(|w| w[1].along > w[0].along));
            limb |= !node.stem;
            stem |= node.stem;
            origins.push(origin);
        }
        assert!(limb && stem);
        let aerial: Vec<_> = curve.runs.iter().filter(|r| r.aerial).collect();
        assert_eq!(origins.len(), aerial.len());
        assert!(aerial.iter().any(|r| !curve.runs[r.parent as usize].trunk));
        assert!(aerial.iter().any(|r| curve.fillet(r.first).is_some()));
        assert!(aerial
            .iter()
            .all(|r| r.root && !curve.runs[r.parent as usize].root));
        sites.push(origins);
    }
    assert_ne!(sites[0], sites[1]);
    assert_eq!(sites[1], sites[2]);
}

#[cfg(feature = "geometry")]
#[test]
fn aerial_feet_remain_stationary_across_annual_creep() {
    use crate::{
        pipeline::{build, Request},
        presets::Preset,
    };
    let mut family = Preset::OregonWhiteOak.parameters();
    family.traits.roots.adventitious_rooting = 1.;
    family.traits.roots.aerial_persistence = 1.;
    family.traits.roots.plate = 0.;
    let mut feet = Vec::<Vec3>::new();
    for age in [22., 23., 24.] {
        family.age = age;
        let built = build(&family, Request::drawn()).unwrap();
        let tree = &built.skeleton.tree;
        let anchors = tree
            .roots
            .iter()
            .filter_map(|r| {
                let b = r.bearer?;
                let p = r.samples.last()?.position;
                (!tree.nodes[b.node as usize].stem && p.y < -0.05).then_some(p)
            })
            .collect::<Vec<_>>();
        if feet.is_empty() {
            feet = anchors;
        } else {
            feet.retain(|p| anchors.iter().any(|q| p.distance(*q) < 0.001));
        }
        assert!(!feet.is_empty(), "no persistent limb support at {age}");
    }
}

#[cfg(feature = "json")]
#[test]
fn aerial_defaults_preserve_preexisting_root_inputs() {
    let roots = RootTraits::default();
    let mut old = serde_json::to_value(roots).unwrap();
    let object = old.as_object_mut().unwrap();
    for key in [
        "adventitious_rooting",
        "aerial_persistence",
        "root_gravitropism",
    ] {
        assert!(object.remove(key).is_some());
    }
    assert_eq!(serde_json::from_value::<RootTraits>(old).unwrap(), roots);
}

#[cfg(feature = "geometry")]
#[test]
fn aerial_parameter_walks_recruit_and_turn_on_the_same_tree() {
    use crate::{
        pipeline::{build, Request},
        presets::Preset,
    };
    let mut f = Preset::EuropeanBeech.parameters();
    f.age = 19.;
    f.traits.roots.plate = 0.;
    let mut counts = Vec::new();
    let mut heights = Vec::new();
    let mut reaches = Vec::new();
    for step in 0..=10 {
        let value = step as f64 / 10.;
        for (i, (propensity, persistence, gravity)) in
            [(value, 0.6, 0.5), (1., value, 0.5), (1., 0.6, value)]
                .into_iter()
                .enumerate()
        {
            let roots = &mut f.traits.roots;
            roots.adventitious_rooting = propensity;
            roots.aerial_persistence = persistence;
            roots.root_gravitropism = gravity;
            let built = build(&f, Request::drawn()).unwrap();
            let runs = &built.skeleton.tree.roots;
            match i {
                0 => counts.push(runs.len()),
                1 => heights.push(
                    runs.iter()
                        .map(|r| r.samples[0].position.y)
                        .fold(0., f64::max),
                ),
                _ => reaches.push(
                    runs.iter()
                        .map(|r| {
                            let d = r.samples.last().unwrap().position - r.samples[0].position;
                            d.x.hypot(d.z)
                        })
                        .sum::<f64>(),
                ),
            }
        }
    }
    assert_eq!(counts[0], 0);
    assert!(counts[10] > 0 && counts.windows(2).all(|w| w[0] <= w[1]));
    assert!(heights[10] > heights[0]);
    assert!(reaches[0] > reaches[10]);
}

#[cfg(feature = "geometry")]
#[test]
fn aerial_stilts_enter_soil_only_once_after_establishment() {
    use crate::{
        pipeline::{build, Request},
        presets::Preset,
    };
    let mut f = Preset::DatePalm.parameters();
    f.age = 11.;
    f.traits.roots.adventitious_rooting = 1.;
    f.traits.roots.aerial_persistence = 0.52;
    f.traits.roots.root_gravitropism = 0.36;
    let b = build(&f, Request::drawn()).unwrap();
    let mut anchored = 0;
    for run in b.skeleton.tree.roots.iter().filter(|r| r.bearer.is_some()) {
        let mut below = false;
        for p in &run.samples {
            assert!(!below || p.position.y <= 0.);
            below = p.position.y <= 0.;
        }
        anchored += usize::from(below);
    }
    assert!(anchored > 0);
}
