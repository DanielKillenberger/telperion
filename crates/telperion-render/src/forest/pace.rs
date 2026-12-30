//! What one picture may change, from the time it stands for.
//!
//! Counted in pictures, a fade and an upload ran at the speed of the machine:
//! twice as fast at 120 pictures a second as at 60, and slowest where the
//! pictures already were.

/// Seconds a near tree's detail takes to come in or go.
const FADE_S: f64 = 0.6;
/// Shortest a picture counts for, so a coarse clock never stops a fade, and
/// longest one does after a quick one, so a pause never makes detail step.
const COUNTS_S: (f64, f64) = (0.001, 0.1);
/// Bytes of near trees' detail written to the card in a second.
const BYTES_PER_S: f64 = 120.0 * 1024.0 * 1024.0;
/// Most of them in one picture.
const BYTES_PER_FRAME: f64 = 4.0 * 1024.0 * 1024.0;

/// The page's clock, a picture at a time.
#[derive(Debug, Default)]
pub(crate) struct Pace {
    drawn_at: Option<f64>,
    took: Option<f64>,
}

impl Pace {
    /// The share a tree's detail may change by and the bytes that may be
    /// written in the picture drawn at `now` seconds.
    pub(crate) fn step(&mut self, now: f64) -> (f32, usize) {
        let first = 1.0 / 60.0;
        let took = self.drawn_at.map_or(first, |at| (now - at).max(0.0));
        let last = self.took.unwrap_or(took);
        // The shorter of two: one slow picture brings no larger load, which
        // would make the next one slow as well.
        let calm = took.min(last);
        (self.drawn_at, self.took) = (Some(now), Some(took));
        let bytes = (calm.max(COUNTS_S.0) * BYTES_PER_S).min(BYTES_PER_FRAME);
        // Among slow pictures each counts for all of its time.
        let most = if last > COUNTS_S.1 {
            FADE_S
        } else {
            COUNTS_S.1
        };
        let counts = took.clamp(COUNTS_S.0, most);
        ((counts / FADE_S) as f32, bytes as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pictures a full fade takes and bytes written in a second.
    fn at(per_second: f64) -> (f64, f64) {
        let mut pace = Pace::default();
        pace.step(0.0);
        pace.step(1.0 / per_second);
        let (rate, bytes) = pace.step(2.0 / per_second);
        (1.0 / f64::from(rate), bytes as f64 * per_second)
    }

    #[test]
    fn a_fade_and_an_upload_take_as_long_at_any_number_of_pictures_a_second() {
        for per_second in [30.0, 60.0, 144.0] {
            let (pictures, bytes) = at(per_second);
            assert!((pictures / per_second - FADE_S).abs() < 1e-3);
            assert!((bytes / BYTES_PER_S - 1.0).abs() < 1e-3, "{per_second}");
        }
    }

    #[test]
    fn a_fade_takes_as_long_where_every_picture_is_slow() {
        let (pictures, bytes) = at(5.0);
        assert!((pictures / 5.0 - FADE_S).abs() < 1e-3, "{pictures}");
        assert!(bytes <= BYTES_PER_FRAME * 5.0);
        let mut pace = Pace::default();
        pace.step(0.0);
        pace.step(0.15);
        let uneven = [0.3, 0.6, 0.75].map(|now| pace.step(now).0);
        assert!((uneven.iter().sum::<f32>() - 1.0).abs() < 1e-3);
    }

    #[test]
    fn one_slow_picture_is_not_followed_by_a_larger_load() {
        let mut pace = Pace::default();
        let usual = (0..5).map(|i| pace.step(f64::from(i) / 60.0)).last();
        let usual = usual.unwrap().1;
        let (rate, after_slow) = pace.step(4.0 / 60.0 + 3.0);
        assert!(after_slow <= usual + 1, "{after_slow} after {usual}");
        assert!(f64::from(rate) <= COUNTS_S.1 / FADE_S + 1e-6);
        // Pictures that all are slow are still loaded no more than the most.
        assert!(pace.step(8.0).1 <= BYTES_PER_FRAME as usize);
    }
}
