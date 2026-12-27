//! One check over a fixed list of trees. A change to how trees grow moves every
//! tree, so one tree passes or fails by chance; over many, chance and harm part.
//!
//! A test calls `over_seeds` and holds the survey to two figures measured once,
//! on the trees of 26 Dec 2026: `fewest`, the count that chance alone would
//! fall short of one time in a hundred at the rate then seen over 24 seeds, and
//! `most`, about twice the worst of those 24. The list is always the seeds from
//! 1 up, 24 of them or fewer where a tree is dear, so none is picked for passing.
//!
//! Some checks were set on 27 Dec 2026 against the grower before the trunk lost
//! its hidden rules: a tree's limit stays, and as many trees may miss it as that
//! grower's own rate on the same seeds leaves by chance but one time in twenty.
//! Each says how often such a rate alone would turn it red (a false red).

/// How the trees came out, in the unit of the measure; less is better.
pub struct Survey {
    pub mean: f64,
    pub worst: f64,
    /// How many trees keep the bar by themselves.
    pub kept: usize,
    report: String,
}

/// The bar of a measure that has to stay under 1.
pub const UNDER_ONE: f64 = 1f64.next_down();

/// The largest of `parts`. One that is no number is as bad as can be.
pub fn worst_of(parts: impl IntoIterator<Item = f64>) -> f64 {
    let parts = parts.into_iter();
    let known = parts.map(|part| if part.is_nan() { f64::INFINITY } else { part });
    known.fold(f64::MIN, f64::max)
}

/// `measure` of the tree of each seed from 1 to `count`, held to `bar`.
pub fn over_seeds(name: &str, count: u32, bar: f64, mut measure: impl FnMut(u32) -> f64) -> Survey {
    let trees: Vec<_> = (1..=count)
        .map(|seed| (seed, worst_of([measure(seed)])))
        .collect();
    let mean = trees.iter().map(|t| t.1).sum::<f64>() / f64::from(count);
    let worst = worst_of(trees.iter().map(|t| t.1));
    let missed: Vec<_> = trees.iter().filter(|t| t.1 > bar).collect();
    let kept = trees.len() - missed.len();
    let report = format!(
        "{name}: {kept} of {count} trees keep {bar:?}, mean {mean:.4}, worst {worst:.4}, \
         missed by {missed:.4?}"
    );
    println!("{report}");
    Survey {
        mean,
        worst,
        kept,
        report,
    }
}

impl Survey {
    /// `fewest` trees or more keep the bar, and none is off by more than `most`.
    pub fn holds(&self, fewest: usize, most: f64) {
        assert!(
            self.kept >= fewest && self.worst <= most,
            "{}: more than chance, which leaves {fewest} and {most}",
            self.report
        );
    }
}

#[test]
fn a_survey_counts_the_trees_that_keep_the_bar() {
    let got = over_seeds("four trees", 4, 2.0, f64::from);
    assert_eq!((got.mean, got.worst, got.kept), (2.5, 4.0, 2));
    got.holds(2, 4.0);
    for (fewest, most) in [(3, 4.0), (2, 3.9)] {
        assert!(std::panic::catch_unwind(|| got.holds(fewest, most)).is_err());
    }
    let strict = over_seeds("one at the bar", 2, UNDER_ONE, |seed| f64::from(seed - 1));
    assert_eq!(strict.kept, 1);
    let none = over_seeds("no number", 2, 2.0, |_| f64::NAN);
    assert_eq!((none.worst, none.kept), (f64::INFINITY, 0));
}
