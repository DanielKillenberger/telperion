//! Where the saw goes through a trunk (`forest-physical-felling`).
use super::{flat, shape, Fall, FellShape};

/// A palm whose trunk ends in the span from 2.0 to 2.2 m.
fn palm(height: f64) -> FellShape {
    FellShape {
        trunk_top: Some([2.0, 2.2]),
        ..shape(height)
    }
}

/// The tessellator has no wood to draw over a cut inside the trunk's last
/// span, so the saw goes through that span's top and nowhere else moves.
#[test]
fn a_cut_inside_the_trunks_last_span_is_made_at_its_top() {
    let sawn = |asked: f64| Fall::begin(palm(10.0), asked, [1.0, 0.0], &flat).cut_height();
    for (asked, cut) in [(0.6, 0.6), (2.0, 2.0), (2.01, 2.2), (2.19, 2.2), (2.2, 2.2)] {
        assert_eq!(sawn(asked), cut, "asked for {asked} m");
    }
    // Over the trunk nothing is sawn: the crown turns about the height asked.
    assert_eq!(sawn(2.4), 2.4);
}

/// A cut tree drawn a year older may bring its trunk's last span to the cut.
#[test]
fn a_refit_keeps_the_cut_out_of_the_grown_trunks_last_span() {
    let mut fall = Fall::begin(shape(10.0), 2.1, [1.0, 0.0], &flat);
    assert_eq!(fall.cut_height(), 2.1);
    fall.regrow(palm(10.0), &flat);
    assert_eq!(fall.cut_height(), 2.2);
    fall.regrow(shape(10.0), &flat);
    assert_eq!(fall.cut_height(), 2.2);
}
