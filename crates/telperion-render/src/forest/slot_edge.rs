//! Where the near trees' slots end, and how far a tree stands inside that.
//!
//! Only `max_heroes` trees hold their full detail. In a dense stand the last
//! of them is large on screen, so detail that followed its size alone came in
//! at once as a tree took a slot. Here it also follows the tree's distance to
//! the first one left without a slot: none there, all of it `BAND` nearer.

/// Share of the edge's distance over which a tree's detail comes in.
const BAND: f64 = 0.3;
/// Part of that, next to the edge, where there is none yet, so a slot is free to
/// change hands there: only a tree without detail gives its slot up at once.
const CLEAR: f64 = 0.02;
/// Share of its distance a tree with a slot is ranked nearer by, so two trees
/// about as far do not take the last slot from each other picture by picture.
pub(super) const HOLD: f64 = 0.95;
/// How fast the edge moves away from the eye, a share of how fast it comes
/// nearer: over some four seconds where a fade takes 0.6. A tree that leaves
/// the view frees a slot, and at full speed every large tree near the edge
/// changed with it. Nearer it has to come in time for a tree that wants one.
const OUTWARD: f64 = 0.15;

/// The edge as one over its distance in metres, which is nought while every
/// tree that asks has a slot, so the edge comes from and leaves for infinity
/// without a step.
#[derive(Debug, Default)]
pub(super) struct SlotEdge {
    at: f64,
    /// Where the last picture's trees put it, if there was one.
    wanted: Option<f64>,
}

impl SlotEdge {
    /// Moves by `rate` of the way, the share a tree's detail may change by in
    /// this picture, to where the trees of the last one put it. From now on it
    /// moves toward the first of the trees `asking`, by distance, for which
    /// none of `slots` is left: the time a slow picture took is not spent on a
    /// change that comes after it. In the first picture it is there at once.
    /// Away from the eye it moves at `OUTWARD` of that.
    pub(super) fn follow(&mut self, mut asking: Vec<f64>, slots: usize, rate: f32) {
        let wanted = match slots < asking.len() {
            true => {
                let first = asking.select_nth_unstable_by(slots, f64::total_cmp).1;
                first.max(1.0).recip()
            }
            false => 0.0,
        };
        self.at = match self.wanted.replace(wanted) {
            Some(last) => {
                let speed = if last < self.at { OUTWARD } else { 1.0 };
                self.at + (last - self.at) * f64::from(rate).clamp(0.0, 1.0) * speed
            }
            None => wanted,
        };
    }

    /// The most of its detail a tree `distance` metres away may show.
    pub(super) fn share(&self, distance: f64) -> f32 {
        let t = ((1.0 - CLEAR - distance * self.at) / (BAND - CLEAR)).clamp(0.0, 1.0) as f32;
        t * t * (3.0 - 2.0 * t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 1.0 / 36.0;

    #[test]
    fn a_tree_has_all_its_detail_while_every_tree_that_asks_has_a_slot() {
        let mut edge = SlotEdge::default();
        edge.follow(vec![10., 40., 90.], 3, 1.0);
        assert!([10., 40., 90., 1e4].iter().all(|&d| edge.share(d) == 1.0));
        edge.follow(vec![90., 40., 10.], 2, 1.0);
        // However long that picture took, the change begins with the next.
        assert_eq!(edge.share(90.), 1.0);
        edge.follow(vec![90., 40., 10.], 2, 1.0);
        assert_eq!(edge.share(90.), 0.0);
        assert_eq!(edge.share(61.), 1.0);
        assert!(edge.share(90. * (1. - BAND)) > 1.0 - 1e-6);
        assert!((0.3..0.7).contains(&edge.share(76.)));
    }

    #[test]
    fn the_first_picture_finds_the_edge_in_its_place() {
        let mut edge = SlotEdge::default();
        edge.follow(vec![90., 40., 10.], 2, RATE);
        assert_eq!((edge.share(90.), edge.share(61.)), (0.0, 1.0));
    }

    /// The last slot is fought over: one more tree asks, a nearer one comes,
    /// both leave. No tree's share steps as that happens.
    #[test]
    fn no_share_jumps_when_another_tree_takes_or_leaves_the_last_slot() {
        let mut edge = SlotEdge::default();
        let stands = [
            vec![20., 38.],
            vec![20., 38., 42.],
            vec![20., 25., 38., 42.],
            vec![20.],
        ];
        let mut most = 0f32;
        let mut settled = Vec::new();
        for stand in stands {
            for _ in 0..1200 {
                let before = edge.share(38.);
                edge.follow(stand.clone(), 2, RATE);
                most = most.max((edge.share(38.) - before).abs());
            }
            settled.push(edge.share(38.));
        }
        assert!(settled[0] == 1.0 && settled[1] < 0.3, "{settled:?}");
        assert!(settled[2] == 0.0 && settled[3] == 1.0, "{settled:?}");
        assert!(most < 0.15, "a share moved by {most} in one picture");
    }

    /// Two trees a metre and more nearer than the first without a slot: one of
    /// 16 beside the view leaves it, and the next to ask stands 5 m further off.
    #[test]
    fn a_tree_that_leaves_the_view_changes_no_other_by_much() {
        let stand = |left: &[f64]| [left, &[37.5, 48.2, 53.6]].concat();
        let mut edge = SlotEdge::default();
        edge.follow(stand(&[27.]), 2, RATE);
        let before = edge.share(37.5);
        // A quarter of a second.
        for _ in 0..15 {
            edge.follow(stand(&[]), 2, RATE);
        }
        let gained = edge.share(37.5) - before;
        assert!((0.0..0.03).contains(&gained), "{gained} of its detail");
        // One that asks is not kept waiting.
        for _ in 0..72 {
            edge.follow(stand(&[27.]), 2, RATE);
        }
        assert!((edge.share(37.5) - before).abs() < 0.01);
    }
}
