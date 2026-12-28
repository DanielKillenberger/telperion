//! A limb's leaf set out on its own twigs: how many shoots it takes, how the
//! twigs share them and how large they are, so that what is drawn is what the
//! grower counted there. No leaf moves to another limb, and none is left out.
use super::{key_mix, unit_f64, CarriedBearer, TAG_LEAF};
use crate::tree::Tree;

/// The shortest a needle shoot grows where a limb has fewer whole ones than
/// its twigs have room for, as a share of its length: a poor twig bears short
/// shoots before it stands bare.
const SHORT: f64 = 0.7;

/// The longest a shoot grows to make up what its limb's others have no room
/// for, as a share of its length.
const LONG: f64 = 1.25;

/// How much larger a leaf grows in full shade than in full sun, and how much
/// smaller there.
pub(super) fn shade(sky: f64) -> f64 {
    1.1 - 0.2 * sky.clamp(0., 1.)
}

/// How far past a piece's end, in shoots, a seat still counts as its own. Even
/// shares put a seat exactly on an end, where rounding would choose the twig.
const TIE: f64 = 1e-3;

/// The stratum centres up to and including `at`, before loss or thinning.
fn through(at: f64, step: f64) -> usize {
    (at / step + 0.5 + TIE).floor() as usize
}

/// The piece on which the seat at `at` shoots along the limb stands.
pub(super) fn under(pieces: &[Piece], at: f64) -> usize {
    let past = pieces.partition_point(|p| p.to + TIE < at);
    past.min(pieces.len() - 1)
}

/// One length of twig that bears leaf.
#[derive(Clone, Copy)]
pub(super) struct Piece {
    /// Its length in the world, in metres.
    pub wood: f64,
    /// The largest scale at which a shoot's axis still stands on it.
    pub hold: f64,
    pub shade: f64,
    /// The limb's shoots, in order, that stand on it.
    pub first: usize,
    pub last: usize,
    /// Where its share of the limb begins and ends, in shoots.
    pub from: f64,
    pub to: f64,
}

/// What a limb's leaf is set out by, the same for the whole crown.
pub(super) struct Law<'a> {
    pub tree: &'a Tree,
    /// The crown's scale: world metres over grown ones.
    pub unit: f64,
    /// The leaf area of one shoot at a scale of one, in square metres.
    pub one: f64,
    /// A shoot's axis at a scale of one, in metres; zero for a lone leaf.
    pub axis: f64,
    /// 0 for a broad leaf, 1 for a needle.
    pub tile: f64,
    /// How far a leaf's size strays from the mean, as a share of it.
    pub vary: f64,
}

/// The mean square of the least of `hold` and `size` strayed by `vary`.
fn mean_area(hold: f64, size: f64, vary: f64) -> f64 {
    let (low, high) = (1. - vary, 1. + vary);
    let fits = hold / size;
    if fits >= high {
        size * size * (1. + vary * vary / 3.)
    } else if fits <= low {
        hold * hold
    } else {
        let free = size * size * (fits.powi(3) - low.powi(3)) / 3.;
        (free + hold * hold * (high - fits)) / (2. * vary)
    }
}

impl Law<'_> {
    /// How far the shoot of key `k` strays from its limb's size.
    pub fn stray(&self, k: u64) -> f64 {
        1. + self.vary * (2. * unit_f64(key_mix(k, 10, 11, 12)) - 1.)
    }

    /// Sets out the leaf of `b` on `pieces`, one for each of its spans:
    /// how many shoots, and the size of them before each one's own.
    pub fn set_out(&self, b: &CarriedBearer, pieces: &mut Vec<Piece>) -> (usize, f64) {
        pieces.clear();
        for span in &b.spans {
            let [start, end] = span.endpoints(self.tree);
            let wood = start.distance(end);
            let hold = match self.axis > 0. {
                true => wood / (self.axis * self.unit),
                false => f64::INFINITY,
            };
            // A limb in the sun has more shoots, and smaller ones.
            let shade = match self.tree.has_sky_visibility() {
                true => shade(self.tree.sample_sky_visibility(start.lerp(end, 0.5))),
                false => 1.,
            };
            pieces.push(Piece {
                wood,
                hold,
                shade,
                first: 0,
                last: 0,
                from: 0.,
                to: 0.,
            });
        }
        // A piece shorter than a shoot is that much less of a place for one.
        let (mut living, mut length, mut room) = (0., 0., 0.);
        for (p, span) in pieces.iter().zip(&b.spans) {
            living += span.weight * p.hold.min(1.);
            length += span.weight * p.hold.min(1.) * p.wood;
            room += span.weight * p.hold;
        }
        if living <= 1e-12 || length <= 0. || b.eff_leaf <= 0. {
            return (0, 0.);
        }
        // Every living twig bears one before any bears two; what is over
        // stands by length. How much is over turns on the shoots' size, and
        // that on where they stand.
        let share = |p: &Piece, weight: f64, over: f64| {
            let by_length = 1. - over + over * p.wood * living / length;
            weight * p.hold.min(1.) * (1. - self.tile + self.tile * by_length)
        };
        let (mut over, mut whole) = (0., 0.);
        for _ in 0..3 {
            let (mut sum, mut area) = (0., 0.);
            for (p, span) in pieces.iter().zip(&b.spans) {
                let w = share(p, span.weight, over);
                sum += w;
                area += w * mean_area(p.hold, p.shade, self.vary);
            }
            whole = b.eff_leaf * sum / (self.one * area);
            over = (1. - living / whole).max(0.);
        }
        // Shoots a share shorter clothe the same leaf over that much more
        // twig, till every living one bears and none has bare wood between.
        // A lone leaf has no length to clothe with.
        let clothed = match self.axis > 0. {
            true => (room * room / whole).max(living),
            false => living,
        };
        let short = self.tile * clothed.min(whole / (SHORT * SHORT));
        let mut count = whole.max(short).round().max(1.);
        over = over.max((1. - living / count) * self.tile);
        let mut sum = 0.;
        for (p, span) in pieces.iter_mut().zip(&b.spans) {
            p.from = sum;
            sum += share(p, span.weight, over);
            p.to = sum;
        }
        // Shoots a short twig holds back leave more to the rest than they
        // can grow: the limb takes one more.
        let leaf = b.eff_leaf / self.one;
        let mut size = self.seat(b.seg_key, pieces, sum / count, leaf);
        while size > LONG && count < 4. * whole + 4. {
            count += 1.;
            size = self.seat(b.seg_key, pieces, sum / count, leaf);
        }
        for p in pieces.iter_mut() {
            (p.from, p.to) = (p.from * count / sum, p.to * count / sum);
        }
        (count as usize, size)
    }

    /// Seats a shoot every `step` of the limb, and the size they then have.
    fn seat(&self, limb: u64, pieces: &mut [Piece], step: f64, leaf: f64) -> f64 {
        for p in pieces.iter_mut() {
            (p.first, p.last) = (through(p.from, step), through(p.to, step));
        }
        self.size(limb, leaf, pieces)
    }

    /// The size at which the shoots standing on `pieces` have `leaf` of
    /// their whole area together, those a short piece holds back included.
    fn size(&self, limb: u64, leaf: f64, pieces: &[Piece]) -> f64 {
        let mut size = 1.;
        for _ in 0..16 {
            let area = |p: &Piece| {
                let own = (p.first..p.last).map(|slot| {
                    let stray = self.stray(key_mix(limb, TAG_LEAF, slot as u64, 0));
                    (size * p.shade * stray).min(p.hold).powi(2)
                });
                own.sum::<f64>()
            };
            let more = (leaf / pieces.iter().map(area).sum::<f64>()).sqrt();
            size = (size * more).min(4.);
            if (more - 1.).abs() < 1e-4 {
                break;
            }
        }
        size
    }
}
