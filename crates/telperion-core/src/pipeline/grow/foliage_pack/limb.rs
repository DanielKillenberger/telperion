//! A limb's leaf set out on its own twigs: how many shoots it takes, how the
//! twigs share them and how large they are, so that what is drawn is what the
//! grower counted there. No leaf moves to another limb, and none is left out.
use super::{key_mix, unit_f64, CarriedBearer, TAG_LEAF};
use crate::math::Vec3;
use crate::tree::Tree;

/// The shortest a needle shoot grows where a limb has fewer whole ones than
/// its twigs have room for, as a share of its length: a poor twig bears short
/// shoots before it stands bare.
const SHORT: f64 = 0.7;

/// How much larger a leaf grows in full shade than in full sun, and how much
/// smaller there.
pub(super) fn shade(sky: f64) -> f64 {
    1.1 - 0.2 * sky.clamp(0., 1.)
}

/// How far past a piece's end, in shoots, a seat still counts as its own. Even
/// shares put a seat exactly on an end, where rounding would choose the twig.
const TIE: f64 = 1e-3;

/// The share of a limb's leaf that may be missing.
const MISS: f64 = 2e-3;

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
    pub weight: f64,
    /// The span of its limb that stands of it, if any does, and what share.
    pub span: Option<usize>,
    pub stands: f64,
    /// Where on that span it begins and ends, as shares of it.
    pub along: [f64; 2],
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
    /// How far lone leaves stand in pairs at one place, from 0 to 1.
    pub pair: f64,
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

    /// Where the seat `slot` of `count` stands along its limb, in shoots.
    /// Lone leaves come to stand in pairs towards the end of their stretch;
    /// a shoot carries its pairs itself and keeps its place.
    pub fn station(&self, slot: usize, count: usize) -> f64 {
        let alone = slot as f64 + 0.5;
        if self.axis > 0. || self.pair <= 0. || (slot ^ 1) >= count {
            return alone;
        }
        let place = ((slot / 2) as f64 + 0.88) / count.div_ceil(2) as f64;
        alone + self.pair * (place * count as f64 - alone)
    }

    /// Sets out the leaf of `b` on `pieces`, one for each length that bore it:
    /// how many shoots, and the size of them before each one's own.
    pub fn set_out(&self, b: &CarriedBearer, pieces: &mut Vec<Piece>) -> (usize, f64) {
        pieces.clear();
        let piece = |wood: f64, middle: Vec3, weight: f64| {
            let hold = match self.axis > 0. {
                true => wood / (self.axis * self.unit),
                false => f64::INFINITY,
            };
            // A limb in the sun has more shoots, and smaller ones.
            let shade = match self.tree.has_sky_visibility() {
                true => shade(self.tree.sample_sky_visibility(middle)),
                false => 1.,
            };
            Piece {
                wood,
                hold,
                shade,
                weight,
                span: None,
                stands: 1.,
                along: [0., 1.],
                first: 0,
                last: 0,
                from: 0.,
                to: 0.,
            }
        };
        let drawn = |at: usize| {
            let [start, end] = b.spans[at].endpoints(self.tree);
            let drawn = piece(
                start.distance(end),
                start.lerp(end, 0.5),
                b.spans[at].weight,
            );
            let span = Some(at);
            Piece { span, ..drawn }
        };
        match b.whole() {
            None => pieces.extend((0..b.spans.len()).map(drawn)),
            Some(whole) => {
                let foot = self.tree.nodes[whole.foot as usize].position;
                pieces.extend(whole.lengths.iter().map(|l| match l.span {
                    Some(at) if l.stands == 1. && l.along == [0., 1.] => Piece {
                        weight: l.weight,
                        ..drawn(at as usize)
                    },
                    span => Piece {
                        span: span.map(|at| at as usize),
                        stands: l.stands,
                        along: l.along,
                        ..piece(l.wood * self.unit, foot + l.middle * self.unit, l.weight)
                    },
                }));
            }
        }
        // A piece shorter than a shoot is that much less of a place for one.
        let (mut living, mut length, mut room) = (0., 0., 0.);
        for p in pieces.iter() {
            living += p.weight * p.hold.min(1.);
            length += p.weight * p.hold.min(1.) * p.wood;
            room += p.weight * p.hold;
        }
        if living <= 1e-12 || length <= 0. || b.eff_leaf <= 0. {
            return (0, 0.);
        }
        // Every length of living twig bears one before any bears two, and one
        // too short for a whole shoot counts by its length. What is over
        // stands by length. How much is over turns on the shoots' size, and
        // that on where they stand.
        let share = |p: &Piece, over: f64| {
            let by_length = 1. - over + over * p.wood * living / length;
            p.weight * p.hold.min(1.) * (1. - self.tile + self.tile * by_length)
        };
        let (mut over, mut whole, mut free) = (0., 0., 0.);
        for _ in 0..3 {
            let (mut sum, mut area) = (0., 0.);
            free = 0.;
            for p in pieces.iter() {
                let w = share(p, over);
                sum += w;
                area += w * mean_area(p.hold, p.shade, self.vary);
                free += w * mean_area(f64::INFINITY, p.shade, self.vary);
            }
            whole = b.eff_leaf * sum / (self.one * area);
            free /= sum;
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
        let mut count = (whole - TIE).ceil().max((short + TIE).floor()).max(1.);
        over = over.max((1. - living / count) * self.tile);
        let mut sum = 0.;
        for p in pieces.iter_mut() {
            p.from = sum;
            sum += share(p, over);
            p.to = sum;
        }
        // No shoot grows past its species' own size to make up for one that
        // a short twig holds back: the limb takes more until its leaf is drawn.
        let leaf = b.eff_leaf / self.one;
        loop {
            for p in pieces.iter_mut() {
                (p.from, p.to) = (p.from * count / sum, p.to * count / sum);
            }
            sum = count;
            self.seat(count as usize, pieces);
            match self.size(b.seg_key, leaf, free, pieces) {
                Ok(size) => return (count as usize, size),
                Err(has) => count += (count * (leaf / has - 1.) / 2.).floor().clamp(1., count),
            }
        }
    }

    /// Gives each piece the seats that stand on it.
    pub(super) fn seat(&self, count: usize, pieces: &mut [Piece]) {
        let mut slot = 0;
        for p in pieces.iter_mut() {
            p.first = slot;
            while slot < count && self.station(slot, count) <= p.to + TIE {
                slot += 1;
            }
            p.last = slot;
        }
    }

    /// The size at which the shoots standing on `pieces` have `leaf` of
    /// their whole area together, those a short piece holds back included;
    /// what they have of it at full size, where that is not enough. `mean` is
    /// the leaf of the species' own shoot in this light.
    fn size(&self, limb: u64, leaf: f64, mean: f64, pieces: &[Piece]) -> Result<f64, f64> {
        // What is drawn at a squared size, and how fast it grows with that.
        let drawn = |square: f64| {
            let (mut has, mut free) = (0., 0.);
            for p in pieces {
                for slot in p.first..p.last {
                    let stray = self.stray(key_mix(limb, TAG_LEAF, slot as u64, 0));
                    let own = (p.shade * stray).powi(2);
                    let held = p.hold * p.hold <= square * own;
                    has += if held { p.hold * p.hold } else { square * own };
                    free += if held { 0. } else { own };
                }
            }
            (has, free)
        };
        // No shoot makes up for one that is held back: their mean, were none,
        // stays that of their species.
        let mut square = 0.;
        let (mut has, mut free) = drawn(square);
        let count: usize = pieces.iter().map(|p| p.last - p.first).sum();
        let full = (1. + MISS) * mean * count as f64 / free;
        // Ever more shoots are held back as they grow, so each step from below
        // falls short of the size or meets it, and none passes it.
        while has < leaf * (1. - MISS) {
            square += (leaf - has) / free;
            if !(square < full) {
                return Err(drawn(full).0);
            }
            (has, free) = drawn(square);
        }
        Ok(square.sqrt())
    }
}
