//! Details written a share at a time, and the next year of a near tree.
use std::sync::Arc;

use telperion_core::{mesh::GrowthSession, Detail, Family};

use super::tests::{forest, image, place};
use crate::{
    device::RenderError,
    forest::{
        wire::{encode_detail, shown_leaves, PacketBytes},
        ForestRenderer, ForestTier,
    },
};

const COARSE: Detail = Detail {
    min_wood_radius: 0.014,
    foliage_prefix: 0.3,
};
const SHARE: usize = 48 * 1024;

fn grown(age: f64) -> (Family, GrowthSession) {
    let mut family = Family::default();
    family.age = 60.0;
    let mut session = GrowthSession::begin(family.clone()).unwrap();
    session.grow_to(age).unwrap();
    (family, session)
}

/// The detail of the session's year as the page gets it from a worker.
fn packet(session: &GrowthSession, age: f64) -> PacketBytes {
    let coarse = session.drawn_with_detail(age, COARSE).unwrap();
    let base = shown_leaves(&coarse).unwrap();
    let bytes = encode_detail(&session.drawn(age).unwrap(), base).unwrap();
    PacketBytes::Here(bytes.into())
}

#[test]
fn a_detail_is_drawn_whole_in_the_picture_that_finished_it_and_not_before() {
    let (Some(mut at_once), Some(mut shared)) = (forest(), forest()) else {
        return;
    };
    let (family, session) = grown(12.0);
    let coarse = session.drawn_with_detail(12.0, COARSE).unwrap();
    let full = Arc::new(session.drawn(12.0).unwrap());
    shared.set_upload_budget(Some(SHARE));
    let mut before = Vec::new();
    for forest in [&mut at_once, &mut shared] {
        forest
            .add_tree_streaming(&coarse, &family, place(3))
            .unwrap();
        forest.policy.forced = Some(ForestTier::Hero);
        before = image(forest);
        forest.submit_hero_mesh(0, Arc::clone(&full)).unwrap();
    }
    let whole = image(&mut at_once);
    assert!(at_once.hero_pool.get(0).is_some() && whole != before);
    let size = at_once.hero_pool.last_upload_bytes() as usize;
    let mut pictures = 1;
    loop {
        let drawn = image(&mut shared);
        if shared.hero_pool.get(0).is_some() {
            assert!(
                drawn == whole,
                "the finished detail draws as one sent at once"
            );
            break;
        }
        assert!(drawn == before, "a half-written detail showed");
        pictures += 1;
    }
    assert_eq!(pictures, size.div_ceil(SHARE), "{size} bytes");
    assert!(!shared.has_pending_heroes());
}

#[test]
fn a_near_tree_stays_near_through_the_years_it_grows() {
    let Some(mut forest) = forest() else { return };
    let (family, mut session) = grown(12.0);
    let pack = |session: &GrowthSession, age: f64| {
        let coarse = session.drawn_with_detail(age, COARSE).unwrap();
        ForestRenderer::pack_tree(&coarse, false).unwrap()
    };
    let first = pack(&session, 12.0);
    forest.add_packed_tree(&first, &family, place(3)).unwrap();
    forest.policy.forced = Some(ForestTier::Hero);
    forest
        .submit_hero_packet(0, packet(&session, 12.0))
        .unwrap();
    image(&mut forest);
    forest.set_upload_budget(Some(SHARE));
    for year in 13..=15 {
        let age = f64::from(year);
        session.grow_to(age).unwrap();
        let (next, detail) = (pack(&session, age), packet(&session, age));
        let mut waited = 0;
        while !forest.stage_next(0, detail.clone()).unwrap() {
            image(&mut forest);
            assert_eq!(forest.last_stats().hero_trees, 1, "year {year}");
            waited += 1;
        }
        assert!(waited > 1, "written over {waited} pictures");
        forest.update_packed_tree(0, &next, None).unwrap();
        image(&mut forest);
        assert_eq!(forest.last_stats().hero_trees, 1, "year {year}");
        assert!(!forest.has_pending_heroes());
    }
    // A year whose detail no buffer holds is refused by name at once.
    session.grow_to(16.0).unwrap();
    forest.hero_pool.set_storage_limit_for_test(Some(1_024));
    let refused = forest.stage_next(0, packet(&session, 16.0));
    assert!(matches!(refused, Err(RenderError::Oversize { .. })));
    forest.hero_pool.set_storage_limit_for_test(None);
    // A caller with the full mesh at hand gives both in one call.
    let full = session.drawn(16.0).unwrap();
    let next = pack(&session, 16.0);
    forest.update_packed_tree(0, &next, Some(&full)).unwrap();
    image(&mut forest);
    assert_eq!(forest.last_stats().hero_trees, 1);
    // A year that comes without its detail draws as `Mid`.
    let last = pack(&session, 16.0);
    forest.update_packed_tree(0, &last, None).unwrap();
    image(&mut forest);
    assert_eq!(forest.last_stats().mid_trees, 1);
    assert!(forest.stage_next(0, packet(&session, 16.0)).unwrap());
}

#[test]
fn a_detail_that_shares_other_leaves_than_the_tree_shows_is_refused() {
    let Some(mut forest) = forest() else { return };
    let (family, session) = grown(12.0);
    let coarse = session.drawn_with_detail(12.0, COARSE).unwrap();
    forest
        .add_tree_streaming(&coarse, &family, place(3))
        .unwrap();
    let full = session.drawn(12.0).unwrap();
    let base = shown_leaves(&coarse).unwrap() + 1;
    let bytes = encode_detail(&full, base).unwrap();
    let refused = forest.submit_hero_packet(0, PacketBytes::Here(bytes.into()));
    assert!(matches!(refused, Err(RenderError::InvalidInput(_))));
    assert!(!forest.has_pending_heroes());
    let nobody = forest.submit_hero_packet(1, packet(&session, 12.0));
    assert!(matches!(nobody, Err(RenderError::InvalidInput(_))));
}
