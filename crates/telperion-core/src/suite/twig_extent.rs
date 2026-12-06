//! fn-183: the twig layer grows without the crown as a wall. The direct
//! build's twigs run to the length their own rules give them, so the twig
//! layer asks the crown's outline nothing, on every shipped preset.
use telperion_core::{branching, envelope::queries, params, pipeline};

/// Where the canopy stands a rosette on every stem apex, no twig layer is
/// grown there to be cleared: nothing past the crossover hangs from an apex.
/// And the apex is no tip: it keeps the girth it had when twigs grew on it.
#[test]
fn an_apex_that_bears_a_rosette_grows_no_twig_and_keeps_its_girth() {
    let family = params::by_identity("date-palm").unwrap();
    assert!(
        family.canopy.rosette_fronds > 0.0,
        "the palm stands no rosette"
    );
    let (skeleton, radii) = (&family.skeleton, family.radii);
    let crowned = branching::crowned(skeleton, radii, true).unwrap().tree;
    let twigged = branching::crowned(skeleton, radii, false).unwrap().tree;
    let apices = crowned.stem_apices();
    assert!(!apices.is_empty());
    for n in &crowned.nodes[crowned.crossover..] {
        let parent = n.parent.unwrap() as usize;
        assert!(!apices.contains(&parent), "a twig grew on a crowned apex");
    }
    assert!(
        twigged.nodes.len() > twigged.crossover,
        "the palm grows a twig layer at its apex when it is not crowned"
    );
    for &apex in &apices {
        assert_eq!(
            crowned.nodes[apex].radius, twigged.nodes[apex].radius,
            "a crowned apex lost its girth"
        );
    }
    let _ = queries::take();
    pipeline::build(&family, pipeline::Request::default()).unwrap();
    let counts = queries::take().unwrap();
    assert_eq!(counts.planned_axes, 0, "the palm planned a twig axis");
}
