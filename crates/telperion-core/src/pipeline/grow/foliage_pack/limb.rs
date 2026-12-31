//! A limb's leaf set out on its own twigs: how many shoots it takes, how the
//! twigs share them and how large they are. A limb bears whole leaves and by
//! its own chance one more, so what is drawn is what the grower counted on the
//! mean of many limbs, not on each: one with a quarter of a leaf is bare in
//! about seven of ten cases, and in some of the others its leaf is part-grown.
//! No leaf moves to another limb.
use super::{key_mix, unit_f64, CarriedBearer, TAG_LEAF};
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

/// How much a limb's leaf grows, in whole shoots, while its last shoot grows
/// from nothing to its size.
const GROWS: f64 = 0.1;

/// How far the growth of a limb's next shoot has reached along the draws, with
/// the share `over` of one shoot's leaf for it. It is bent so that on the mean
/// of all draws `over` has grown.
fn reach(over: f64) -> f64 {
    let bend = 2. * GROWS * (1. - GROWS);
    let end = GROWS * GROWS / bend;
    if over < end {
        (bend * over).sqrt()
    } else if over > 1. - end {
        1. - (bend * (1. - over)).sqrt()
    } else {
        over * (1. - GROWS) + GROWS / 2.
    }
}

/// What a limb bears that has `amount` whole shoots of leaf and the chance
/// `draw`: its whole ones, and of one more the share that has grown.
pub(super) fn borne(amount: f64, draw: f64) -> f64 {
    let past = reach(amount.fract()) - (1. - GROWS) * draw;
    amount.floor() + (past / GROWS).clamp(0., 1.)
}

/// How the mean over all draws is made up of what a limb has before its next
/// shoot begins, with half of it grown and with all of it.
fn odds(over: f64) -> [f64; 3] {
    let reach = reach(over);
    let begun = (reach / (1. - GROWS)).min(1.);
    let grown = ((reach - GROWS) / (1. - GROWS)).max(0.);
    let grows = begun - grown;
    // Half grown on the mean, but where few have begun or few have not.
    let past = 2. * (over - grown) - grows;
    let half = grows - past.abs();
    [1. - begun + (-past).max(0.), half, grown + past.max(0.)]
}

/// How many shoots `borne` of them are, the one still growing among them, and
/// the share of its leaf that the last has.
pub(super) fn seats(borne: f64) -> (usize, f64) {
    let count = borne.ceil();
    (count as usize, borne + 1. - count)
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
    pub weight: f64,
    /// The span of its limb that stands of it, if any does, and what share.
    pub span: Option<usize>,
    pub stands: f64,
    /// Where on that span it begins and ends, as shares of it.
    pub along: [f64; 2],
    /// The limb's shoots, in order, that stand on it.
    pub first: usize,
    pub last: usize,
    /// How many stand on it on the mean of many such limbs.
    pub bears: f64,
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

    /// Where the seat `slot` of the `borne` shoots stands along its limb, in
    /// shoots; the last takes the room its share of a leaf needs. Lone leaves
    /// come to stand in pairs towards the end of their stretch; a shoot
    /// carries its pairs itself and keeps its place.
    pub fn station(&self, slot: usize, borne: f64) -> f64 {
        let has = |slot: usize| (borne - slot as f64).clamp(0., 1.);
        let alone = slot as f64 + has(slot) / 2.;
        if self.axis > 0. {
            return alone;
        }
        // The first of a pair moves to its place as the second grows, which
        // stands across from it from the start.
        let first = (slot & !1) as f64;
        let lone = first + has(slot & !1) / 2.;
        let place = lone + has(slot | 1) * (first + 1.76 - lone);
        (alone + self.pair * (place - alone)).min(borne)
    }

    /// Sets out the leaf of `b` on `pieces`, one for each length that bore it:
    /// how many shoots (`seats`), and the size of them before each one's own.
    pub fn set_out(&self, b: &CarriedBearer, pieces: &mut Vec<Piece>) -> (f64, f64) {
        pieces.clear();
        // A limb in the sun has more shoots, and smaller ones.
        let shade = shade(b.light);
        let piece = |wood: f64, weight: f64| {
            let hold = match self.axis > 0. {
                true => wood / (self.axis * self.unit),
                false => f64::INFINITY,
            };
            Piece {
                wood,
                hold,
                weight,
                span: None,
                stands: 1.,
                along: [0., 1.],
                first: 0,
                last: 0,
                bears: 0.,
                from: 0.,
                to: 0.,
            }
        };
        let drawn = |at: usize| {
            let [start, end] = b.spans[at].endpoints(self.tree);
            let drawn = piece(start.distance(end), b.spans[at].weight);
            let span = Some(at);
            Piece { span, ..drawn }
        };
        match b.whole() {
            None => pieces.extend((0..b.spans.len()).map(drawn)),
            Some(whole) => {
                pieces.extend(whole.lengths.iter().map(|l| match l.span {
                    Some(at) if l.stands == 1. && l.along == [0., 1.] => Piece {
                        weight: l.weight,
                        ..drawn(at as usize)
                    },
                    span => Piece {
                        span: span.map(|at| at as usize),
                        stands: l.stands,
                        along: l.along,
                        ..piece(l.wood * self.unit, l.weight)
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
            return (0., 0.);
        }
        // Every length of living twig bears one before any bears two, and one
        // too short for a whole shoot counts by its length. What is over
        // stands by length. How much is over turns on the shoots' size, and
        // that on where they stand.
        let share = |p: &Piece, over: f64| {
            let by_length = 1. - over + over * p.wood * living / length;
            p.weight * p.hold.min(1.) * (1. - self.tile + self.tile * by_length)
        };
        let (mut over, mut whole) = (0., 0.);
        for _ in 0..3 {
            let (mut sum, mut area) = (0., 0.);
            for p in pieces.iter() {
                let w = share(p, over);
                sum += w;
                area += w * mean_area(p.hold, shade, self.vary);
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
        let mut lay = |borne: f64, pieces: &mut [Piece]| {
            let over = over.max((1. - living / borne) * self.tile);
            let mut sum = 0.;
            for p in pieces.iter_mut() {
                p.from = sum;
                sum += share(p, over);
                p.to = sum;
            }
            for p in pieces.iter_mut() {
                (p.from, p.to) = (p.from * borne / sum, p.to * borne / sum);
            }
            self.seat(borne, pieces);
        };
        let leaf = b.eff_leaf / self.one;
        let (amount, size) = self.fill([leaf, shade], [whole, short], pieces, &mut lay);
        let borne = borne(amount, unit_f64(key_mix(b.seg_key, TAG_LEAF, 31, 37)));
        if borne <= 0. {
            return (0., 0.);
        }
        lay(borne, pieces);
        (borne, size)
    }

    /// How many shoots have `leaf` of their whole area together where they
    /// come to stand, and at what size: about `whole` of their species' size,
    /// or `short` ones where those are more. None grows past its species' own
    /// size to make up for one that a short twig holds back.
    fn fill(
        &self,
        [leaf, shade]: [f64; 2],
        [whole, short]: [f64; 2],
        pieces: &mut [Piece],
        lay: &mut impl FnMut(f64, &mut [Piece]),
    ) -> (f64, f64) {
        // What so many shoots have at full size where they stand. Each piece
        // keeps how many of them it bears, the part-grown by its share.
        let mut has = |borne: f64, odds: f64, pieces: &mut [Piece]| {
            if borne <= 0. {
                return 0.;
            }
            lay(borne, pieces);
            let (count, last) = seats(borne);
            let mut full = 0.;
            for p in pieces.iter_mut().filter(|p| p.last > p.first) {
                let short = if p.last == count { 1. - last } else { 0. };
                let on = (p.last - p.first) as f64 - short;
                p.bears += odds * on;
                full += on * mean_area(p.hold, shade, self.vary);
            }
            full
        };
        let mean = |over: f64, of: [f64; 3]| -> f64 {
            odds(over)
                .iter()
                .zip(of)
                .map(|(odds, has)| odds * has)
                .sum()
        };
        let amount = whole.max(short);
        let (mut low, mut over) = (amount.floor(), amount.fract());
        let [none, part, grown] = odds(over);
        let mut of = [(0., none), (0.5, part), (1., grown)]
            .map(|(more, odds)| has(low + more, odds, pieces));
        if short > whole && mean(over, of) > leaf {
            return (amount, self.shorter([leaf, shade], pieces));
        }
        while of[0] > leaf && low > 0. {
            low -= 1.;
            of = [has(low, 0., pieces), has(low + 0.5, 0., pieces), of[0]];
        }
        while of[2] < leaf {
            low += 1.;
            of = [of[2], has(low + 0.5, 0., pieces), has(low + 1., 0., pieces)];
        }
        let step = (of[2] - of[0]).max(1e-12);
        over = ((leaf - of[0]) / step).clamp(0., 1.);
        for _ in 0..4 {
            over = (over + (leaf - mean(over, of)) / step).clamp(0., 1.);
        }
        (low + over, 1.)
    }

    /// The size at which the shoots on `pieces` have `leaf`, those a short
    /// piece holds back included. At full size they have more.
    fn shorter(&self, [leaf, shade]: [f64; 2], pieces: &[Piece]) -> f64 {
        let mut size = 1_f64;
        // Fewer are held back the shorter they are, so each step comes nearer
        // and none goes past.
        for _ in 0..8 {
            let has = |p: &Piece| p.bears * mean_area(p.hold, shade * size, self.vary);
            size *= (leaf / pieces.iter().map(has).sum::<f64>()).sqrt();
        }
        size
    }

    /// Gives each piece the seats that stand on it.
    pub(super) fn seat(&self, borne: f64, pieces: &mut [Piece]) {
        let (count, _) = seats(borne);
        let mut slot = 0;
        for p in pieces.iter_mut() {
            p.first = slot;
            while slot < count && self.station(slot, borne) <= p.to + TIE {
                slot += 1;
            }
            p.last = slot;
        }
    }
}
