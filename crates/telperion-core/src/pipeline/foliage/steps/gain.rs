//! The search for the gain in width at which a step hides what it should.

/// The narrowest and the widest gain tried.
const ENDS: (f64, f64) = (0.25, 8.0);
/// Halvings of the span between them: the answer is good to under a hundredth.
const HALVINGS: u32 = 9;
const CELLS: u32 = 1 << HALVINGS;
/// Guesses before the search falls back to halving.
const GUESSES: u32 = 8;
/// How what is hidden grows with the gain, until two tries have told.
const SLOPE: f64 = 0.7;
/// Wider blades cover each other more, so a step by the last slope falls
/// short: this much farther passes the place and closes it in.
const FARTHER: f64 = 1.5;

/// The gain at which `hidden`, which rises with it, passes `sought`: the
/// middle of the cell that halving the span nine times ends in. Guessing
/// from what was found so far ends in the same cell after half the tries.
pub(super) fn passing(sought: f64, mut hidden: impl FnMut(f64) -> f64) -> f64 {
    let sought = sought.ln();
    let span = (ENDS.1 / ENDS.0).ln();
    // Each end's cell, and how far off what is sought it was found, if tried.
    let (mut low, mut high) = ((0, None), (CELLS, None));
    let mut last: Option<(u32, f64)> = None;
    let mut next = f64::from(CELLS) * (1. / ENDS.0).ln() / span;
    let mut tries = 0;
    while high.0 - low.0 > 1 {
        let cell = match tries < GUESSES {
            true => (next as u32).clamp(low.0 + 1, high.0 - 1),
            false => (low.0 + high.0) / 2,
        };
        tries += 1;
        let off = hidden(gain(cell, HALVINGS)).ln() - sought;
        // An end that stays while the other moves counts half as far off, or
        // the guesses creep towards it (the Illinois rule).
        let again = last.is_some_and(|(_, l)| (l < 0.) == (off < 0.));
        let halve = |end: Option<f64>| end.map(|o| if again { 0.5 * o } else { o });
        if off < 0. {
            (low, high.1) = ((cell, Some(off)), halve(high.1));
        } else {
            (high, low.1) = ((cell, Some(off)), halve(low.1));
        }
        next = match (low.1, high.1, last) {
            (Some(under), Some(over), _) => {
                let share = under / (under - over);
                f64::from(low.0) + f64::from(high.0 - low.0) * share
            }
            (.., Some((from, was))) if (off - was) * (f64::from(cell) - f64::from(from)) > 0. => {
                let slope = (off - was) / (f64::from(cell) - f64::from(from));
                f64::from(cell) - FARTHER * off / slope
            }
            _ => f64::from(cell) - off * f64::from(CELLS) / (SLOPE * span),
        };
        last = Some((cell, off));
    }
    gain(2 * low.0 + 1, HALVINGS + 1)
}

/// The gain at an inner edge of the `2^halvings` cells, by the halvings that
/// lead to it.
fn gain(edge: u32, halvings: u32) -> f64 {
    let (mut low, mut high) = ENDS;
    let (mut from, mut to) = (0, 1 << halvings);
    loop {
        let (middle, at) = (f64::sqrt(low * high), (from + to) / 2);
        match edge.cmp(&at) {
            std::cmp::Ordering::Equal => return middle,
            std::cmp::Ordering::Less => (high, to) = (middle, at),
            std::cmp::Ordering::Greater => (low, from) = (middle, at),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The nine halvings the guesses stand for.
    fn halved(sought: f64, hidden: impl Fn(f64) -> f64) -> f64 {
        let (mut low, mut high) = ENDS;
        for _ in 0..HALVINGS {
            let gain = f64::sqrt(low * high);
            match hidden(gain) < sought {
                true => low = gain,
                false => high = gain,
            }
        }
        f64::sqrt(low * high)
    }

    #[test]
    fn guessing_ends_where_halving_does_in_half_the_tries() {
        let (mut tries, mut searches) = (0, 0);
        // Blades that cover each other more the wider they are, in whole cells.
        for crowd in [0.1, 1., 4.] {
            let hidden = |g: f64| ((1. - (-crowd * g).exp()) * 9000.).round();
            for sought in (1..90).map(|k| f64::from(k) * 100.) {
                let found = passing(sought, |g| {
                    tries += 1;
                    hidden(g)
                });
                assert_eq!(found, halved(sought, hidden), "{crowd} {sought}");
                searches += 1;
            }
        }
        assert!(tries <= 5 * searches, "{tries} tries in {searches}");
    }

    #[test]
    fn a_share_no_gain_reaches_ends_at_the_widest() {
        assert_eq!(passing(2., |_| 1.), halved(2., |_| 1.));
        assert_eq!(passing(1., |_| 2.), halved(1., |_| 2.));
        assert_eq!(passing(1., |_| 0.), halved(1., |_| 0.));
    }
}
