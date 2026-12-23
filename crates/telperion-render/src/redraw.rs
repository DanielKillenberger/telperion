//! When the page draws a frame (fn-246): only when something in the picture
//! changed - the camera, the tree, the view, the canvas's size or the
//! scene - and never while the last frame's work is on the device. A change
//! asked for while a frame is in flight waits for the next attempt rather
//! than being lost, and is let go only when a frame that shows it is
//! submitted whole.
#[derive(Debug)]
pub(crate) struct Redraw {
    pending: bool,
}

impl Default for Redraw {
    /// A new canvas has drawn nothing yet.
    fn default() -> Self {
        Self { pending: true }
    }
}

impl Redraw {
    /// Whether a redraw is still pending.
    pub(crate) fn pending(&self) -> bool {
        self.pending
    }

    /// Something in the picture changed.
    pub(crate) fn ask(&mut self) {
        self.pending = true;
    }

    /// Whether this attempt draws: something is pending, or the last frame
    /// failed and has to be drawn again, and nothing is in flight.
    pub(crate) fn due(&self, in_flight: bool, failed: bool) -> bool {
        !in_flight && (self.pending || failed)
    }

    /// A frame was submitted. It settles what was pending unless it could
    /// not draw all of it (the wood's programs still compiling), in which
    /// case the next attempt draws again.
    pub(crate) fn submitted(&mut self, whole: bool) {
        self.pending = !whole;
    }
}

/// Who moves presentation time, the seconds the light's cycle and the dew
/// are drawn at. Wind keeps a clock of its own beside it, so a held instant
/// of light stays held while the leaves go on moving.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) enum Clock {
    /// The page's own monotonic clock, read when a frame is drawn while
    /// light or wind animates: a single tree's light runs by itself.
    #[default]
    Automatic,
    /// The seconds the page last stated, held until it states others.
    Controlled(f64),
}

impl Clock {
    /// Whether moving light asks for a frame by itself. Under control it
    /// does not: a frame is due when the page states another time.
    pub(crate) fn runs(self) -> bool {
        self == Self::Automatic
    }

    /// The presentation seconds the frame about to be drawn takes. `now_ms`
    /// is the page's clock, read only while something animates.
    pub(crate) fn seconds(self, now_ms: Option<f64>) -> Option<f64> {
        match self {
            Self::Automatic => now_ms.map(|ms| ms * 0.001),
            Self::Controlled(seconds) => Some(seconds),
        }
    }
}

/// Wind's own clock. It runs while something moves the trees and stands while
/// nothing does, or a later gust replays old emitters.
#[derive(Debug, Default)]
pub(crate) struct WindClock {
    last_ms: Option<f64>,
    seconds: f64,
}

impl WindClock {
    /// The wind's time at the page's `now_ms`: what passed since the last call
    /// counts once, however many frames were skipped in between.
    pub(crate) fn run(&mut self, now_ms: f64) -> f32 {
        if let Some(last) = self.last_ms.replace(now_ms) {
            self.seconds += (now_ms - last) * 0.001;
        }
        self.seconds as f32
    }

    /// Stops it. The time it stands at, if it was running.
    pub(crate) fn stop(&mut self) -> Option<f32> {
        self.last_ms.take().map(|_| self.seconds as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::{Clock, Redraw, WindClock};

    #[test]
    fn wind_counts_a_skipped_frame_once_and_a_pause_not_at_all() {
        let mut wind = WindClock::default();
        assert_eq!(wind.stop(), None, "it never ran");
        assert_eq!(wind.run(1_000.0), 0.0, "it starts where it stood");
        assert_eq!(wind.run(1_016.0), 0.016);
        // The frame at 1,032 was skipped, so nothing asked then.
        assert_eq!(wind.run(1_048.0), 0.048);
        assert_eq!(wind.stop(), Some(0.048));
        assert_eq!(wind.stop(), None, "it stops once");
        assert_eq!(wind.run(9_000.0), 0.048, "the pause moved nothing");
        assert_eq!(wind.run(9_016.0), 0.064);
    }

    #[test]
    fn a_controlled_clock_holds_its_instant_while_wind_animates() {
        let held = Clock::Controlled(7.0);
        assert!(!held.runs(), "held light asked for frames by itself");
        // A calm frame and a windy one, a second apart on the page's clock.
        for now_ms in [None, Some(41_000.0), Some(42_000.0)] {
            assert_eq!(held.seconds(now_ms), Some(7.0));
        }
        // A seek backwards is as good as one forwards.
        assert_eq!(Clock::Controlled(-3.5).seconds(Some(9.0)), Some(-3.5));
    }

    #[test]
    fn an_automatic_clock_follows_the_page_only_while_something_animates() {
        let clock = Clock::default();
        assert!(clock.runs());
        assert_eq!(clock.seconds(None), None, "a still picture was re-timed");
        assert_eq!(clock.seconds(Some(2_500.0)), Some(2.5));
    }

    /// Draws when due and reports whether it did, the way `frame` does.
    fn attempt(redraw: &mut Redraw, in_flight: bool, whole: bool) -> bool {
        let due = redraw.due(in_flight, false);
        if due {
            redraw.submitted(whole);
        }
        due
    }

    #[test]
    fn an_idle_canvas_draws_once_and_then_nothing() {
        let mut redraw = Redraw::default();
        assert!(redraw.pending(), "a new canvas starts pending");
        assert!(
            attempt(&mut redraw, false, true),
            "the first frame was not drawn"
        );
        assert!(!redraw.pending(), "a whole submit clears pending");
        for _ in 0..3 {
            assert!(
                !attempt(&mut redraw, false, true),
                "an unchanged picture was redrawn"
            );
        }
    }

    #[test]
    fn a_resize_or_a_ground_only_scene_edit_draws_one_frame() {
        let mut redraw = Redraw::default();
        attempt(&mut redraw, false, true);
        for _change in ["resize", "ground colour"] {
            redraw.ask();
            assert!(attempt(&mut redraw, false, true));
            assert!(!attempt(&mut redraw, false, true));
        }
    }

    #[test]
    fn a_camera_move_during_a_frame_in_flight_is_drawn_after_it() {
        let mut redraw = Redraw::default();
        attempt(&mut redraw, false, true);
        redraw.ask();
        assert!(
            !attempt(&mut redraw, true, true),
            "drew over a frame in flight"
        );
        assert!(!attempt(&mut redraw, true, true));
        assert!(attempt(&mut redraw, false, true), "the move was lost");
        assert!(!attempt(&mut redraw, false, true));
    }

    #[test]
    fn a_partial_or_failed_frame_is_drawn_again() {
        let mut redraw = Redraw::default();
        assert!(attempt(&mut redraw, false, false));
        assert!(
            attempt(&mut redraw, false, true),
            "a frame without its wood settled"
        );
        assert!(!redraw.due(false, false));
        assert!(
            redraw.due(false, true),
            "a failed frame was not drawn again"
        );
        assert!(!redraw.due(true, true));
    }
}
