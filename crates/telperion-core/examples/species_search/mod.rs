//! A plain, seeded search over a few rows. It proposes a point, is told how
//! far the tree that grew there misses, and at the end names a few points
//! that differ. It grows nothing and knows no file, clock, thread or command
//! line: a caller may stop after any try and go on later, and one seed gives
//! one search. `tune` wraps it, by path as it does the metrics.
#![allow(dead_code)]

/// Where the opening tries of one row stand between its ends.
const OPENING: [f64; 4] = [0., 1., 0.25, 0.75];

/// How far `value` lies outside `[low, high]`, in widths of the range;
/// zero inside. Where the range is a point the gap is told in the point's
/// own magnitude, and as it stands where that point is zero.
pub fn distance(value: f64, [low, high]: [f64; 2]) -> f64 {
    let gap = (low - value).max(value - high).max(0.0);
    let scale = [high - low, low.abs()].into_iter().find(|s| *s > 0.0);
    gap / scale.unwrap_or(1.0)
}

/// One row's part of the search.
#[derive(Debug, Clone)]
pub struct Span {
    pub low: f64,
    pub high: f64,
    /// Whether the row counts, so only whole values stand on it; its ends
    /// are whole then.
    pub whole: bool,
    /// Where the row stands today.
    pub today: f64,
}

impl Span {
    fn at(&self, share: f64) -> f64 {
        let value = self.low + (self.high - self.low) * share;
        if self.whole {
            value.round()
        } else {
            value.clamp(self.low, self.high)
        }
    }
}

pub struct Search {
    spans: Vec<Span>,
    seed: u64,
    /// The tries that move one row alone: its index and value.
    opening: Vec<(usize, f64)>,
}

/// A seeded number in `[0, 1)` for each row (SplitMix64).
fn start(seed: u64, row: usize) -> f64 {
    let step = 0x9e37_79b9_7f4a_7c15_u64;
    let mut z = seed.wrapping_add(step.wrapping_mul(row as u64 + 1));
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    (z >> 12) as f64 / (1u64 << 52) as f64
}

impl Search {
    pub fn new(spans: Vec<Span>, seed: u64) -> Self {
        let mut opening = Vec::new();
        for (row, span) in spans.iter().enumerate() {
            for share in OPENING {
                let value = span.at(share);
                if !opening.contains(&(row, value)) {
                    opening.push((row, value));
                }
            }
        }
        Self {
            spans,
            seed,
            opening,
        }
    }

    /// The tries before the rows move together: each row alone, at both its
    /// ends and at two values between, today's own value included, for the
    /// proof of a gap has to name it.
    pub fn alone(&self) -> &[(usize, f64)] {
        &self.opening
    }

    /// Whether opening try `n` stands at an end of its row's range.
    pub fn at_end(&self, n: usize) -> bool {
        let (row, value) = self.opening[n];
        value == self.spans[row].low || value == self.spans[row].high
    }

    /// Try `n`: a value for every row. After the opening, the points of an
    /// additive recurrence, which fills the rows' ranges evenly wherever it
    /// stops.
    pub fn point(&self, n: usize) -> Vec<f64> {
        // A row whose range leaves today's value out stands at its nearest end.
        let nearest = |s: &Span| s.today.clamp(s.low, s.high);
        let mut at: Vec<f64> = self.spans.iter().map(nearest).collect();
        if let Some(&(row, value)) = self.opening.get(n) {
            at[row] = value;
            return at;
        }
        let turn = (n - self.opening.len() + 1) as f64;
        // The root of x^(rows + 1) = x + 1, whose powers fill that many
        // ranges best.
        let power = 1. / (self.spans.len() as f64 + 1.);
        let root = (0..40).fold(1.5_f64, |x, _| (1. + x).powf(power));
        for (row, span) in self.spans.iter().enumerate() {
            let stride = root.powi(-(row as i32 + 1));
            at[row] = span.at((start(self.seed, row) + turn * stride).fract());
        }
        at
    }

    /// How far apart two points stand, each row in widths of its range; one
    /// whose range is a single value parts none.
    fn apart(&self, a: &[f64], b: &[f64]) -> f64 {
        let row = |(i, s): (usize, &Span)| ((a[i] - b[i]) / (s.high - s.low)).powi(2);
        let spans = self.spans.iter().enumerate();
        spans
            .filter(|(_, s)| s.high > s.low)
            .map(row)
            .sum::<f64>()
            .sqrt()
    }

    /// Up to `count` tries that differ, and how many were passed over because
    /// they look like today's tree or one already chosen. A pool is used up
    /// before the next is opened; in each, the try farthest from today and
    /// from those chosen goes first. With `lead`, the very first is the head
    /// of the first pool. `alike` is asked about one try and those chosen.
    pub fn choose<E>(
        &self,
        pools: &[Vec<usize>],
        lead: bool,
        count: usize,
        mut alike: impl FnMut(usize, &[usize]) -> Result<bool, E>,
    ) -> Result<(Vec<usize>, usize), E> {
        let mut taken = vec![self.spans.iter().map(|s| s.today).collect::<Vec<_>>()];
        let (mut chosen, mut same) = (Vec::new(), 0);
        for pool in pools {
            let mut left = pool.clone();
            while chosen.len() < count && !left.is_empty() {
                let far = |n: usize| {
                    let at = self.point(n);
                    let gaps = taken.iter().map(|t| self.apart(&at, t));
                    gaps.fold(f64::INFINITY, f64::min)
                };
                // The first of equals, so the order of the pool decides.
                let mut next = 0;
                for at in 1..left.len() {
                    if far(left[at]) > far(left[next]) && !(lead && chosen.is_empty()) {
                        next = at;
                    }
                }
                let n = left.remove(next);
                if alike(n, &chosen)? {
                    same += 1;
                    continue;
                }
                taken.push(self.point(n));
                chosen.push(n);
            }
        }
        Ok((chosen, same))
    }
}

/// The `count` tries that miss their targets least, the nearest first;
/// `misses` has none where a build was refused.
pub fn nearest(misses: &[Option<f64>], count: usize) -> Vec<usize> {
    let mut grown: Vec<(f64, usize)> = (misses.iter().enumerate())
        .filter_map(|(n, miss)| Some(((*miss)?, n)))
        .collect();
    grown.sort_by(|a, b| a.0.total_cmp(&b.0));
    grown.into_iter().take(count).map(|(_, n)| n).collect()
}
