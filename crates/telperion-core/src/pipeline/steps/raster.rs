//! Which samples of a view a triangle or a stroke covers, and how near it is
//! at each.

/// A place in a view, and how near to the eye it is, all in samples.
pub(super) type Point = [f64; 3];

/// The samples of word `w` whose bits are set.
pub(super) fn each(w: usize, mut bits: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        let x = (bits != 0).then(|| w * 64 + bits.trailing_zeros() as usize);
        bits &= bits.wrapping_sub(1);
        x
    })
}

/// How near the plane through the first three `corners` is at a sample, and
/// at most as near as the nearest of them.
pub(super) fn nearness(corners: &[Point]) -> impl Fn(usize, usize) -> f32 {
    let [a, b, c] = [corners[0], corners[1], corners[2]];
    let [p, q] = [b, c].map(|b| [b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    let area = p[0] * q[1] - p[1] * q[0];
    let slope = match area.abs() > 1e-12 {
        true => [p[2] * q[1] - p[1] * q[2], p[0] * q[2] - p[2] * q[0]].map(|s| s / area),
        false => [0.0; 2],
    };
    let most = a[2].max(b[2]).max(c[2]);
    move |x, y| {
        let off = [x as f64 + 0.5 - a[0], y as f64 + 0.5 - a[1]];
        (a[2] + slope[0] * off[0] + slope[1] * off[1]).min(most) as f32
    }
}

/// How near a sample is to each corner of the triangle it lies in, one in all.
pub(super) fn nearest([a, b, c]: &[Point; 3], x: usize, y: usize) -> [f64; 3] {
    let to = |p: &Point| [p[0] - (x as f64 + 0.5), p[1] - (y as f64 + 0.5)];
    let [a, b, c] = [a, b, c].map(to);
    let across = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
    let near = [across(b, c), across(c, a), across(a, b)];
    near.map(|n| n / near.iter().sum::<f64>())
}

/// The samples whose centres lie from `a` to `b`, on the grid; none where no
/// centre does.
pub(super) fn span(a: f64, b: f64, side: usize) -> Option<(usize, usize)> {
    let first = (a - 0.5).ceil().max(0.0);
    let last = (b - 0.5).floor().min(side as f64 - 1.0);
    (first <= last).then_some((first as usize, last as usize))
}

/// The bits of word `w` from sample `x0` to `x1`.
pub(super) fn bits(w: usize, x0: usize, x1: usize) -> u64 {
    let from = u64::MAX << (x0.max(w * 64) - w * 64);
    from & (u64::MAX >> (63 - (x1.min(w * 64 + 63) - w * 64)))
}

/// Calls `cover` with each row, word and bits of it whose samples' centres, of
/// `side` a side, lie in the convex polygon `corners`.
pub(super) fn fill(corners: &[Point], side: usize, mut cover: impl FnMut(usize, usize, u64)) {
    let ends = |k: usize| {
        let along = corners.iter().map(|c| c[k]);
        along.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
    };
    // Most of a far crown's triangles lie between two samples.
    let (left, right) = ends(0);
    let (low, high) = ends(1);
    let (Some(_), Some((y0, y1))) = (span(left, right, side), span(low, high, side)) else {
        return;
    };
    for y in y0..=y1 {
        let at = y as f64 + 0.5;
        let (mut left, mut right) = (f64::MAX, f64::MIN);
        for (i, a) in corners.iter().enumerate() {
            let b = &corners[(i + 1) % corners.len()];
            if (a[1] - at) * (b[1] - at) <= 0.0 && a[1] != b[1] {
                let x = a[0] + (b[0] - a[0]) * (at - a[1]) / (b[1] - a[1]);
                (left, right) = (left.min(x), right.max(x));
            }
        }
        if let Some((x0, x1)) = span(left, right, side) {
            for w in x0 / 64..=x1 / 64 {
                cover(y, w, bits(w, x0, x1));
            }
        }
    }
}
