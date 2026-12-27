use super::super::{
    math::{Quat, V3},
    LimbPose, WindSolver,
};
use super::Contact;
use crate::{mesh, presets::Preset, Error};

fn oak() -> mesh::TreeMesh {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 20.0;
    mesh::drawn(&oak).expect("oak drawn")
}

fn solver(built: &mesh::TreeMesh) -> WindSolver {
    let mut s = WindSolver::default();
    s.set_tree(&built.curve, built.motion, built.bounds, None, None);
    s
}

fn narrow(a: [f64; 3]) -> [f32; 3] {
    a.map(|v| v as f32)
}

/// One pose's twenty floats, in the order a shader reads them.
fn floats(p: &LimbPose) -> impl Iterator<Item = f32> {
    [p.base_rest, p.base_world, p.base_quat, p.dir, p.bend]
        .into_iter()
        .flatten()
}

fn bytes(s: &WindSolver) -> Vec<u32> {
    s.poses()
        .iter()
        .flat_map(floats)
        .map(f32::to_bits)
        .collect()
}

/// World position of limb `i`'s tip as its pose draws it.
fn tip(s: &WindSolver, i: usize) -> V3 {
    let (l, p) = (&s.limbs[i], &s.poses[i]);
    let quat = Quat(
        p.base_quat[0],
        p.base_quat[1],
        p.base_quat[2],
        p.base_quat[3],
    );
    let bend = V3(p.bend[0], p.bend[1], p.bend[2]);
    let chord = Quat::from_rotvec(bend.scale(0.5)).rotate(l.dir.scale(1.0 / l.inv_len));
    V3(p.base_world[0], p.base_world[1], p.base_world[2]).add(quat.rotate(chord))
}

/// The longest first-order bough that carries a simulated child, a contact
/// sphere at 80 % of its length, and a push across it.
fn bough_and_contact(s: &WindSolver) -> (usize, usize, Contact) {
    let (i, child) = (1..s.limbs.len())
        .filter(|&i| s.poses[i].dir[3] == 0.65)
        .filter_map(|i| {
            let child = (0..s.limbs.len()).find(|&c| s.limbs[c].parent == i as u32)?;
            Some((i, child))
        })
        .max_by(|a, b| s.limbs[b.0].inv_len.total_cmp(&s.limbs[a.0].inv_len))
        .expect("the oak has a bough with a simulated child");
    let l = &s.limbs[i];
    let at = l.pivot.add(l.dir.scale(0.8 / l.inv_len));
    let across = l.dir.cross(V3::Y);
    let across = across.scale(1.0 / across.len());
    let contact = Contact::new([at.0, at.1, at.2], 0.35, [across.0, across.1, across.2])
        .expect("valid contact");
    (i, child, contact)
}

#[test]
fn no_contacts_and_unreached_contacts_leave_every_pose_bit_identical() {
    let built = oak();
    let far = Contact::new([900.0, 5.0, -900.0], 2.0, [3.0, 0.0, 0.0]).unwrap();
    for lag in [0.0, 0.37] {
        let (mut plain, mut empty, mut unreached) =
            (solver(&built), solver(&built), solver(&built));
        for k in 1..=240 {
            let t = k as f32 / 60.0;
            empty.set_contacts(&[]);
            unreached.set_contacts(&[far]);
            for s in [&mut plain, &mut empty, &mut unreached] {
                s.advance_lagged(t, lag, 0.75, 0.6, 0.5);
            }
        }
        assert!(bytes(&plain).iter().any(|&b| b != 0));
        assert_eq!(bytes(&plain), bytes(&empty), "empty contacts, lag {lag}");
        assert_eq!(
            bytes(&plain),
            bytes(&unreached),
            "unreached contact, lag {lag}"
        );
    }
}

#[test]
fn a_calm_tree_with_no_contact_on_it_stays_at_its_rest_poses() {
    let built = oak();
    let mut s = solver(&built);
    let rest = bytes(&s);
    let far = Contact::new([900.0, 5.0, -900.0], 2.0, [3.0, 0.0, 0.0]).unwrap();
    for k in 1..=120 {
        if k > 60 {
            s.set_contacts(&[far]);
        }
        s.advance(k as f32 / 60.0, 0.0, 0.0, 0.0);
    }
    assert_eq!(bytes(&s), rest);
    assert!(!s.active, "a calm tree no contact reaches never steps");
}

#[test]
fn wind_dropping_to_calm_resets_the_limbs_unless_a_contact_is_moving_them() {
    let built = oak();
    let rest = bytes(&solver(&built));
    let far = Contact::new([900.0, 5.0, -900.0], 2.0, [3.0, 0.0, 0.0]).unwrap();
    let (mut unreached, mut pushed) = (solver(&built), solver(&built));
    let (_, _, at) = bough_and_contact(&pushed);
    // A body-sized sphere, so the bough the wind leans stays inside it.
    let near = Contact::new(narrow(at.centre), 0.8, narrow(at.push)).unwrap();
    unreached.set_contacts(&[far]);
    pushed.set_contacts(&[near]);
    for k in 1..=120 {
        let t = k as f32 / 60.0;
        unreached.advance(t, 0.6, 0.4, 0.5);
        pushed.advance(t, 0.6, 0.4, 0.5);
    }
    assert!(
        unreached.calm(),
        "a contact that reaches nothing keeps no pose"
    );
    assert_eq!(bytes(&unreached), rest);
    unreached.advance(2.5, 0.0, 0.0, 0.0);
    assert_eq!(bytes(&unreached), rest, "and the calm tree stays at rest");

    let swayed = bytes(&pushed);
    assert!(!pushed.calm(), "a held push is not snapped to rest");
    assert_eq!(bytes(&pushed), swayed);
    pushed.set_contacts(&[]);
    let mut t = 2.0;
    while pushed.touched() && t < 60.0 {
        t += 1.0 / 60.0;
        pushed.advance(t, 0.0, 0.0, 0.0);
    }
    assert_eq!(bytes(&pushed), rest, "released in calm, it settles to rest");
}

#[test]
fn a_push_bends_the_limb_it_reaches_its_children_follow_and_it_springs_back_to_rest() {
    let built = oak();
    let mut s = solver(&built);
    let rest = bytes(&s);
    let (i, child, mut contact) = bough_and_contact(&s);
    let push = V3(
        contact.push[0] as f32,
        contact.push[1] as f32,
        contact.push[2] as f32,
    );
    let rest_tip = tip(&s, i);
    let rest_child = s.limbs[child].pivot;

    // As hard as the Studio's brush presses.
    contact.push = contact.push.map(|p| 8.0 * p);
    s.set_contacts(&[contact]);
    let mut t = 0.0;
    for _ in 0..90 {
        t += 1.0 / 60.0;
        s.advance(t, 0.0, 0.0, 0.0);
    }
    let moved = tip(&s, i).sub(rest_tip);
    assert!(
        moved.dot(push) > 0.05,
        "tip moves along the push, moved {moved:?}"
    );
    assert!(
        moved.dot(push) > 0.8 * moved.len(),
        "mostly along the push, moved {moved:?}"
    );
    let child_moved = V3(
        s.poses[child].base_world[0],
        s.poses[child].base_world[1],
        s.poses[child].base_world[2],
    )
    .sub(rest_child);
    assert!(
        child_moved.dot(push) > 0.0,
        "the child's collar rides on the bough"
    );
    assert!(
        s.poses[0].bend == [0.0; 4],
        "the trunk the sphere misses is not bent"
    );

    // Released, the bough swings back through rest (an underdamped spring)
    // and its swing decays.
    s.set_contacts(&[]);
    let mut along = Vec::new();
    for _ in 0..600 {
        t += 1.0 / 60.0;
        s.advance(t, 0.0, 0.0, 0.0);
        along.push(tip(&s, i).sub(rest_tip).dot(push));
    }
    assert!(
        along.iter().any(|&a| a < -1e-3),
        "the bough overshoots rest"
    );
    let peak = |w: &[f32]| w.iter().fold(0.0f32, |m, a| m.max(a.abs()));
    assert!(
        peak(&along[480..600]) < 0.25 * peak(&along[0..120]),
        "its swing decays"
    );

    // Settled, the tree is back at exactly its rest poses and dormant.
    for _ in 0..12_000 {
        if !s.touched() {
            break;
        }
        t += 1.0 / 60.0;
        s.advance(t, 0.0, 0.0, 0.0);
    }
    assert!(!s.touched() && !s.active, "the motion settles");
    assert_eq!(bytes(&s), rest);
}

#[test]
fn a_contact_in_wind_adds_to_the_sway_and_releases_to_it() {
    let built = oak();
    let (mut pushed, mut plain) = (solver(&built), solver(&built));
    let (i, _, at) = bough_and_contact(&pushed);
    // A body-sized sphere: the wind leans the bough about 0.4 m out of rest,
    // and the bough stays inside it.
    let push = narrow(at.push).map(|v| 1.9 * v);
    let contact = Contact::new(narrow(at.centre), 0.8, push).unwrap();
    let mut t = 0.0;
    // Ten seconds after release: the longer a bough, the slower it swings, and
    // those of an oak of 20 years are up to 6 m long.
    for k in 0..780 {
        t += 1.0 / 60.0;
        let held = if (60..180).contains(&k) {
            vec![contact]
        } else {
            Vec::new()
        };
        pushed.set_contacts(&held);
        pushed.advance(t, 0.4, 1.2, 0.5);
        plain.advance(t, 0.4, 1.2, 0.5);
        if k == 179 {
            let gap = tip(&pushed, i).sub(tip(&plain, i)).len();
            assert!(gap > 0.05, "the push shows, gap {gap}");
        }
    }
    assert!(
        !pushed.touched(),
        "released in wind, nothing keeps it touched"
    );
    let gap = tip(&pushed, i).sub(tip(&plain, i)).len();
    assert!(
        gap < 0.02,
        "ten seconds after release the bough sways with the wind, gap {gap}"
    );
}

#[test]
fn an_enormous_push_stays_within_the_limb_bend_limit() {
    let built = oak();
    let mut s = solver(&built);
    let (_, _, c) = bough_and_contact(&s);
    s.set_contacts(&[Contact::new(narrow(c.centre), 3.0, [1e30, -1e30, 1e30]).unwrap()]);
    for k in 1..=120 {
        s.advance(k as f32 / 60.0, 0.9, 0.0, 1.0);
    }
    for l in &s.limbs {
        assert!(l.bend.len() <= l.max_rad * 1.25 + 1e-5, "bend {:?}", l.bend);
    }
    assert!(s.poses().iter().flat_map(floats).all(f32::is_finite));
}

#[test]
fn invalid_contacts_are_refused_by_name() {
    fn refused<T>(r: crate::Result<T>, member: &str) -> bool {
        matches!(r, Err(Error::InvalidValue { field, .. }) if field == member)
    }
    let nan = Contact::new([f32::NAN, 0.0, 0.0], 1.0, [0.0; 3]);
    assert!(refused(nan, "contact.centre"));
    let endless = Contact::new([0.0; 3], 1.0, [0.0, f32::INFINITY, 0.0]);
    assert!(refused(endless, "contact.push"));
    for radius in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(
            refused(
                Contact::new([0.0; 3], radius, [1.0, 0.0, 0.0]),
                "contact.radius"
            ),
            "radius {radius}"
        );
    }
    assert!(refused(Contact::unpack(&[0.0; 6]), "packed contacts"));
    let second_is_nan = [
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
        0.0,
        0.0,
        0.0,
        f32::NAN,
        0.0,
        1.0,
        0.0,
        0.0,
        0.0,
    ];
    assert!(refused(Contact::unpack(&second_is_nan), "contact.centre"));
    let two = Contact::unpack(&[
        1.0, 2.0, 3.0, 0.5, 4.0, 5.0, 6.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0,
    ]);
    assert_eq!(
        two.unwrap(),
        vec![
            Contact::new([1.0, 2.0, 3.0], 0.5, [4.0, 5.0, 6.0]).unwrap(),
            Contact::new([0.0; 3], 1.0, [0.0; 3]).unwrap(),
        ]
    );
    assert!(Contact::unpack(&[]).unwrap().is_empty());
}

#[test]
fn contacts_on_one_limb_add_their_moments() {
    let built = oak();
    let (mut whole, mut halves, mut opposed) = (solver(&built), solver(&built), solver(&built));
    let (i, _, contact) = bough_and_contact(&whole);
    let (centre, push) = (narrow(contact.centre), narrow(contact.push));
    let half = Contact::new(centre, contact.radius, push.map(|v| 0.5 * v)).unwrap();
    let back = Contact::new(centre, contact.radius, push.map(|v| -v)).unwrap();
    whole.set_contacts(&[contact]);
    halves.set_contacts(&[half, half]);
    opposed.set_contacts(&[contact, back]);
    for k in 1..=90 {
        let t = k as f32 / 60.0;
        for s in [&mut whole, &mut halves, &mut opposed] {
            s.advance(t, 0.0, 0.0, 0.0);
        }
    }
    assert!(whole.limbs[i].bend.len() > 0.01, "the push bends the bough");
    assert_eq!(
        bytes(&whole),
        bytes(&halves),
        "two halves of a push are the push"
    );
    assert!(
        opposed.limbs.iter().all(|l| l.bend.len() == 0.0),
        "a push and its opposite at one place bend nothing"
    );
}
