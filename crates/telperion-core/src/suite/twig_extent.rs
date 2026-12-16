//! fn-183: the direct build's rosette crown asks the crown outline nothing
//! and leaves no twig layer under a palm's apical rosette.
use telperion_core::{envelope::queries, params, pipeline, tree::NodeKind};

#[test]
fn an_apex_that_bears_a_rosette_grows_no_twig_and_asks_no_planned_axes() {
    let family = params::by_identity("date-palm").unwrap();
    assert!(
        family.canopy.rosette_fronds > 0.0,
        "the palm stands no rosette"
    );
    let _ = queries::take();
    let built = pipeline::build(&family, pipeline::Request::default()).unwrap();
    let counts = queries::take().unwrap();
    assert_eq!(counts.planned_axes, 0, "the palm planned a twig axis");
    let twigs = built
        .skeleton
        .tree
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Twig)
        .count();
    assert_eq!(twigs, 0, "the palm grew twigs under its apical rosette");
}
