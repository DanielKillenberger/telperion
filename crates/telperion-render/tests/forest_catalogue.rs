//! Every shipped family in a forest. `conformance` sends each catalogue family
//! through the one-tree renderer; this sends each through `ForestRenderer`, so
//! a species added to the catalogue is proven to place and draw beside others
//! with no forest code naming it.
use telperion_core::{math::Vec3, mesh, params};
use telperion_render::{hero_pose, ForestRenderer, TreePlacement, GROUND_REACH, STILL_FORMAT};

mod common;
use common::gpu;

/// Old enough that every family flowers that will, young enough to stay small.
const AGE: f64 = 16.0;

#[test]
fn every_shipped_family_places_and_draws_in_a_forest() {
    let Some(gpu) = gpu() else { return };
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    for &(_, id, _, _) in params::CATALOGUE {
        let mut family = params::by_identity(id).expect("the catalogue names a family it has");
        family.age = AGE;
        let tree = mesh::drawn(&family).expect("the core built the tree");
        forest.clear();
        let place = TreePlacement::new(Vec3::new(3.0, 0.0, -2.0), 0.7);
        forest
            .add_tree(&tree, &family, place)
            .unwrap_or_else(|err| panic!("{id} was refused by the forest: {err:?}"));
        let camera = hero_pose(place.world_bounds(tree.bounds), 1.0, GROUND_REACH);
        let still = forest
            .render(&camera, 128, 128)
            .unwrap_or_else(|err| panic!("{id} did not render in the forest: {err:?}"));
        assert!(
            forest.frame_error().is_none(),
            "{id} raised a GPU error: {:?}",
            forest.frame_error()
        );
        assert!(
            still.has_subject(),
            "{id} came out as flat background: nothing of it was drawn"
        );
        assert!(
            still.stats.instances > 0,
            "{id} drew its wood and none of its crown"
        );
    }
}
