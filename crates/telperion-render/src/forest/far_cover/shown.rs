//! What hides the sky in a picture: how much of it, how bright and of what
//! colour.
use crate::Still;
use std::rc::Rc;

type Picture = Vec<[f64; 3]>;

pub(super) fn linear(still: &Still) -> Picture {
    // A byte has 256 values and a picture six million bytes.
    let light: [f64; 256] = std::array::from_fn(|byte| match byte as f64 / 255.0 {
        v if v <= 0.04045 => v / 12.92,
        v => ((v + 0.055) / 1.055).powf(2.4),
    });
    let pixels = still.rgba.chunks_exact(4);
    pixels
        .map(|p| [0, 1, 2].map(|c| light[usize::from(p[c])]))
        .collect()
}

/// What a forest looks like, and the same in black: where nothing sways,
/// `WindActivity` paints every leaf and twig all but black.
pub(super) struct Seen {
    /// Its width and height in pixels.
    pub(super) size: [u32; 2],
    pub(super) lit: Picture,
    pub(super) black: Rc<Picture>,
    /// The black one of the very petals `lit` shows, if `black` shows finer.
    pub(super) petals: Option<Rc<Picture>>,
}

impl Seen {
    fn each(&self, size: [u32; 2], of: impl Fn(&Picture) -> Picture) -> Self {
        Self {
            size,
            lit: of(&self.lit),
            black: Rc::new(of(&self.black)),
            petals: self.petals.as_ref().map(|petals| Rc::new(of(petals))),
        }
    }

    /// The square in its middle, so many pixels a side.
    pub(super) fn middle(&self, side: u32) -> Self {
        let [wide, high] = self.size.map(|v| v as usize);
        let (square, side) = ([side; 2], side as usize);
        assert!(side <= high.min(wide));
        self.each(square, |picture| {
            let rows = picture.chunks_exact(wide).skip((high - side) / 2);
            let row = |row: &[[f64; 3]]| row[(wide - side) / 2..][..side].to_vec();
            rows.take(side).flat_map(row).collect()
        })
    }

    /// A square picture `by` times smaller, `side` pixels a side: each the
    /// mean of those in its place.
    pub(super) fn smaller(&self, by: usize, side: usize) -> Self {
        self.each([side as u32; 2], |picture| {
            let mut out = vec![[0.0; 3]; side * side];
            for (y, row) in picture.chunks_exact(by * side).enumerate() {
                for (x, pixel) in row.iter().enumerate() {
                    let at = &mut out[y / by * side + x / by];
                    (0..3).for_each(|c| at[c] += pixel[c] / (by * by) as f64);
                }
            }
            out
        })
    }

    /// How much of the sky at pixel `i` what `lit` shows hides.
    fn lost(&self, empty: &Seen, i: usize) -> f64 {
        let black = self.petals.as_ref().unwrap_or(&self.black);
        (1.0 - black[i][1] / empty.black[i][1]).clamp(0.0, 1.0)
    }
}

/// The pixels of `empty` that show the sky.
fn sky(empty: &Seen) -> impl Iterator<Item = usize> + '_ {
    (0..empty.lit.len()).filter(|&i| empty.lit[i][2] > empty.lit[i][1])
}

/// What hides the sky in a picture.
pub(super) struct Shown {
    /// How much of the sky it hides, in pixels.
    pub(super) hides: f64,
    /// How bright it is where it hides all, so that every picture counts
    /// nearly the same pixels: one of four samples hides three quarters or all, and one
    /// brought down from many anything between, with bright sky in it.
    pub(super) light: f64,
    /// Its mean colour.
    pub(super) colour: [f64; 3],
}

impl Shown {
    pub(super) fn of(empty: &Seen, seen: &Seen) -> Self {
        let (mut hides, mut light, mut full) = (0.0, 0.0, 0);
        let (mut colour, mut taken) = ([0.0; 3], 0.0);
        for i in sky(empty) {
            hides += (1.0 - seen.black[i][1] / empty.black[i][1]).max(0.0);
            let lost = seen.lost(empty, i);
            if lost > 0.95 {
                light += seen.lit[i].iter().sum::<f64>();
                full += 1;
            }
            taken += lost;
            for c in 0..3 {
                colour[c] += seen.lit[i][c] - empty.lit[i][c] * (1.0 - lost);
            }
        }
        Self {
            hides,
            light: light / f64::from(full.max(1)),
            colour: colour.map(|sum| sum / taken),
        }
    }

    /// The same whatever the distance it is seen from.
    pub(super) fn spread(&self, distance: f64) -> f64 {
        self.hides * distance * distance
    }

    /// Each for that of `full`.
    pub(super) fn beside(&self, full: &Shown) -> Self {
        Self {
            hides: self.hides / full.hides,
            light: self.light / full.light,
            colour: [0, 1, 2].map(|c| self.colour[c] / full.colour[c]),
        }
    }
}
