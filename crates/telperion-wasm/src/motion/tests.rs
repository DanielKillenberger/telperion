//! The binding's motion: the limb ids beside the buffers they index, the
//! poses under wind and a push, and what is refused.
use super::*;
use crate::generate::{generate, Output};
use serde_json::{json, Value};
use telperion_core::params;

fn built(id: &str, outputs: Value) -> Output {
    let family = params::metadata(&params::by_identity(id).unwrap());
    let request = json!({"family": family, "outputs": outputs});
    generate(request).unwrap_or_else(|e| panic!("{id}: {e}")).0
}

fn moving(id: &str) -> Motion {
    built(id, json!({"motion": true})).motion.expect("motion")
}

fn packed(contacts: &[[f32; 7]]) -> Vec<u8> {
    let floats = contacts.iter().flatten();
    floats.flat_map(|v| v.to_le_bytes()).collect()
}

/// A sphere 80 % out along the longest bough of order 1, pushing across it.
fn push_on_a_bough(m: &Motion) -> [f32; 7] {
    let orders = m.links.chunks_exact(2).map(|l| l[1]);
    let (_, p) = orders
        .zip(m.poses())
        .filter(|(order, _)| *order == 1)
        .min_by(|a, b| a.1.base_rest[3].total_cmp(&b.1.base_rest[3]))
        .expect("a bough");
    let at = |k: usize| p.base_rest[k] + 0.8 * p.dir[k] / p.base_rest[3];
    [at(0), at(1), at(2), 0.5, -p.dir[2], 0.0, p.dir[0]]
}

#[test]
fn motion_names_a_limb_for_every_wood_vertex_leaf_and_floret() {
    let outputs = json!({"surface": true, "foliage": true, "motion": true});
    let out = built("telperion", outputs);
    let m = out.motion.as_ref().expect("motion");
    let limbs = m.poses().len();
    assert!(limbs > 8, "{limbs} limbs");
    assert_eq!(m.links.len(), 2 * limbs);
    assert_eq!(&m.links[..2], [u32::MAX, 0], "the trunk leads");
    let wood = out.surface.as_ref().expect("wood");
    assert_eq!(m.wood.len(), wood.chunks.len());
    let mut lowest = (f32::INFINITY, u32::MAX);
    for (ids, chunk) in m.wood.iter().zip(&wood.chunks) {
        assert_eq!(ids.len(), chunk.positions.len() / 3);
        for (&id, p) in ids.iter().zip(chunk.positions.chunks_exact(3)) {
            assert!((id as usize) < limbs, "wood limb {id} of {limbs}");
            if p[1] < lowest.0 {
                lowest = (p[1], id);
            }
        }
    }
    assert_eq!(lowest.1, 0, "the wood at the ground is the trunk's");
    let florets = out.organ.as_ref().expect("telperion flowers");
    for (name, ids, count) in [
        ("leaf", &m.foliage, out.instances.len()),
        ("floret", &m.organ, florets.len()),
    ] {
        assert!(count > 0, "{name}s");
        assert_eq!(ids.len(), count, "one limb a {name}");
        assert!(ids.iter().all(|&id| (id as usize) < limbs), "{name} limbs");
        let mut bearing = vec![false; limbs];
        ids.iter().for_each(|&id| bearing[id as usize] = true);
        let bearing = bearing.iter().filter(|&&b| b).count();
        assert!(
            bearing > limbs / 8,
            "{bearing} of {limbs} limbs bear {name}s"
        );
    }
}

#[test]
fn motion_changes_no_buffer_a_build_without_it_hands_out() {
    let plain = built(
        "oregon-white-oak",
        json!({"surface": true, "foliage": true}),
    );
    let outputs = json!({"surface": true, "foliage": true, "motion": true});
    let moving = built("oregon-white-oak", outputs);
    assert!(plain.motion.is_none(), "motion is opt-in");
    assert_eq!(plain.surface, moving.surface, "the same wood");
    assert_eq!(plain.instances, moving.instances, "the same leaves");
    assert_eq!(plain.element_positions, moving.element_positions);
    let alone = built("oregon-white-oak", json!({"motion": true}));
    let (alone, moving) = (alone.motion.unwrap(), moving.motion.unwrap());
    assert_eq!(alone.poses(), moving.poses(), "the same limbs with no wood");
    assert!(alone.wood.is_empty() && alone.foliage.is_empty());
}

#[test]
fn wind_and_a_push_move_the_limbs_and_calm_returns_them_to_exact_rest() {
    let mut m = moving("oregon-white-oak");
    let rest = m.poses().to_vec();
    assert!(m.settled());
    m.advance(0.5).unwrap();
    assert_eq!(m.poses(), rest, "calm, nothing steps");

    m.set_wind(0.7, 45.0, 0.35).unwrap();
    let mut t = 0.0;
    for _ in 0..120 {
        t += 1.0 / 60.0;
        m.advance(t).unwrap();
    }
    assert!(!m.settled() && m.poses() != rest, "wind sways the limbs");
    m.set_wind(0.0, 45.0, 0.35).unwrap();
    assert!(m.settled(), "wind dropped to calm leaves no wind pose");
    assert_eq!(m.poses(), rest);

    m.set_contacts(&packed(&[push_on_a_bough(&m)])).unwrap();
    for _ in 0..60 {
        t += 1.0 / 60.0;
        m.advance(t).unwrap();
    }
    assert!(
        !m.settled() && m.poses() != rest,
        "the push bends the bough"
    );
    m.set_contacts(&[]).unwrap();
    for _ in 0..6_000 {
        if m.settled() {
            break;
        }
        t += 1.0 / 60.0;
        m.advance(t).unwrap();
    }
    assert!(m.settled(), "released, the bough settles");
    assert_eq!(m.poses(), rest, "at exactly its rest poses");
}

#[test]
fn invalid_wind_contacts_and_time_are_refused_by_name_and_what_was_set_stays() {
    fn refused(r: Result<()>, member: &str) -> bool {
        matches!(r, Err(Error::InvalidValue { field, .. }) if field == member)
    }
    let mut m = moving("oregon-white-oak");
    // A share one f64 step past its range rounds into it as an f32; it is
    // refused as the caller wrote it.
    let past = [1.0 + f64::EPSILON, -f64::MIN_POSITIVE];
    for strength in [-0.1, 1.5, f64::NAN].into_iter().chain(past) {
        assert!(refused(m.set_wind(strength, 0.0, 0.5), "wind.strength"));
    }
    for direction in [f64::INFINITY, f64::NAN, 1e300] {
        assert!(refused(m.set_wind(0.5, direction, 0.5), "wind.direction"));
    }
    for gust in [2.0].into_iter().chain(past) {
        assert!(refused(m.set_wind(0.5, 0.0, gust), "wind.gust"));
    }
    assert!(refused(m.advance(f32::NAN), "motion time"));
    assert_eq!(m.wind, [0.0; 3], "a refused wind sets nothing");

    let push = push_on_a_bough(&m);
    let radius = |r: f32| [push[0], push[1], push[2], r, push[4], push[5], push[6]];
    m.set_contacts(&packed(&[push])).unwrap();
    assert!(refused(
        m.set_contacts(&packed(&[push, radius(0.0)])),
        "contact.radius"
    ));
    let mut centre = push;
    centre[0] = f32::NAN;
    assert!(refused(
        m.set_contacts(&packed(&[centre])),
        "contact.centre"
    ));
    let mut endless = push;
    endless[5] = f32::INFINITY;
    assert!(refused(m.set_contacts(&packed(&[endless])), "contact.push"));
    assert!(refused(
        m.set_contacts(&packed(&[push])[..27]),
        "packed contacts"
    ));
    let rest = m.poses().to_vec();
    m.advance(1.0 / 60.0).unwrap();
    assert!(
        m.poses() != rest,
        "the contact held before the refusals still pushes"
    );
}

#[test]
fn a_motion_flag_that_is_not_a_boolean_is_refused_by_name() {
    let family = params::metadata(&params::by_identity("oregon-white-oak").unwrap());
    let request = json!({"family": family, "outputs": {"motion": 1}});
    let refused = generate(request).err().map(|e| e.to_string());
    let named = "invalid input: output selection: motion takes true or false";
    assert_eq!(refused.as_deref(), Some(named));
}
