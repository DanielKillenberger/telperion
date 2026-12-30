//! The small blades a continued leaflet bears in two ranks: each the leaf
//! element's own outline drawn as rows of two margin points, its teeth cut
//! into them, and held to its neighbours on the rank as far as
//! `leafletJoin` says. Every blade of a leaflet has the same rows, so each
//! coarser step names a few of the finest one's vertices.
use super::{
    collapsed, divided, gap, lobed,
    lobes::{off_outline, Lobes},
    station,
};
use crate::{
    math::{sort_by, Transcendental, Vec3},
    pipeline::foliage::{
        leaflet::{gained, laid, room, spaced, strength},
        outline, CanopyParams, Element, ElementParams,
    },
};
use std::ops::Range;

/// What a tooth of full depth cuts from the half width beside it, and how
/// far along its own length its point stands.
const TOOTH: f64 = 0.25;
const POINT: f64 = 0.7;
/// What a whole third division cuts from the half width between two lobes,
/// how much of a lobe's length its notch takes, and where its point stands.
const LOBE: f64 = 0.8;
const NOTCH: f64 = 0.3;
const LOBE_POINT: f64 = 0.8;
/// Rows nearer than this draw one: a sliver no view resolves.
const APART: f64 = 0.015;
/// Where a blade with a broad foot has its full width.
const FOOT: f64 = 0.06;
/// How far across its blade a web's foot is read as.
const FOOTING: f64 = 0.1;
/// How far a margin's surface coordinate goes on a seam, which is no free
/// edge (`joined::seam::SEAM`).
const SEAM: f64 = 0.75;

/// The rows every blade of one leaflet is drawn by, and its spacing.
pub(super) struct Rows {
    /// Each row's share up the blade and its half width as a share of the
    /// blade's greatest width.
    at: Vec<(f64, f64)>,
    /// The two rows the plain step keeps.
    plain: [usize; 2],
    /// The lobes the step before it draws, where the blade has any.
    pub(super) lobes: Option<Lobes>,
    /// How far the blade divides in its turn.
    parted: f64,
    /// The row a web shorter than those ends at.
    web: Option<usize>,
    /// The row at a third, which the clear gap is measured on.
    third: usize,
    join: f64,
    /// Metres between two blades of a rank.
    apart: f64,
    /// The half width of the axis a web starts beside, at the axis's base.
    rib: f64,
    /// The full blade's length, where webs close a leaflet into one sheet.
    closed: Option<f64>,
}

/// The coarser steps' triangles, each a choice of the finest's vertices.
#[derive(Clone, Default)]
pub(super) struct Steps {
    pub(super) lobed: Vec<u32>,
    pub(super) plain: Vec<u32>,
    pub(super) coarse: Vec<u32>,
    /// How far each strays from the finest, in metres.
    pub(super) lobed_error: f64,
    pub(super) plain_error: f64,
    pub(super) coarse_error: f64,
    /// The corners of the lobed, the plain and the coarse step's own, each with the
    /// place on its rib it stands out from.
    pub(super) own: [Vec<(u32, Vec3)>; 3],
    /// Half the clear space between two blades (`gap`).
    pub(super) gap: f64,
}

struct Blade {
    foot: Vec3,
    /// From the axis's midline to where a webbed blade starts, the axis's edge
    /// on its side: a web inside the axis would fold back over it.
    edge: Vec3,
    /// The blade's own axis, face and side.
    axes: [Vec3; 3],
    length: f64,
    width: f64,
    /// How far this pair has come out, and how far the leaflet divides.
    born: f64,
    grown: f64,
}

impl Blade {
    fn rib(&self, u: f64) -> Vec3 {
        let [axis, face, _] = self.axes;
        let start = self.foot + self.edge * (1. - u);
        start + (axis * u - face * (0.10 * u * u)) * self.length
    }
}

impl Rows {
    pub(super) fn new(leaf: &ElementParams, p: &CanopyParams, (q, rib): (f64, f64)) -> Self {
        let apart = leaf.length / (q - 0.5) * spaced(p);
        let teeth = leaf.serration_count * 0.62 * leaf.width / leaf.length;
        let own = ElementParams {
            length: 0.62 * leaf.width,
            width: 0.84 * apart,
            serration_depth: 0.,
            ..*leaf
        };
        let join = p.leaflet_join;
        // The web's own rows first: they close it however short it is.
        let mut kept = match join > 0. {
            true => vec![0., join, (2. * join).min(1.)],
            false => vec![],
        };
        let mut shares = vec![1. / 3., 2. / 3.];
        // The broad foot and the rounded end past the outer thirds, each by
        // degree as the outline fills it.
        let broad = ((0.5 - leaf.base_fullness) / 0.3).clamp(0., 1.);
        if broad > 0. {
            shares.push(FOOT);
        }
        let blunt = ((0.5 - leaf.tip_sharpness) / 0.4).clamp(0., 1.);
        let cap = (0.5 * own.width / own.length).min(1. / 3.);
        if blunt > 0. {
            shares.extend([1. - 0.5 * cap, 1. - 0.12 * cap]);
        }
        let toothed = leaf.serration_depth > 0. && teeth > 0.;
        for k in (0..teeth.ceil() as usize).filter(|_| toothed) {
            shares.extend([k as f64, k as f64 + POINT].map(|k| k / teeth));
        }
        // The lobes of a third division, by the law of the blades on their
        // leaflet, but coarser: they are its last.
        let parted = lobed(p);
        let lobes = 1. + 2. * own.length / own.width.max(1e-9);
        for k in (0..lobes.ceil() as usize).filter(|_| parted > 0.) {
            let row = |u: f64| (k as f64 + u) / lobes;
            shares.extend([0., NOTCH, LOBE_POINT].map(row));
        }
        kept.retain(|u| *u < 1. - 0.1 * cap);
        // Below this the blade runs straight from its foot, web or none.
        let own_first = shares.iter().copied().filter(|u| *u > 0.);
        let own_first = own_first.fold(1., f64::min);
        // Of two rows on one place the first stays.
        for u in shares {
            if u <= 0. || u >= 1. - 0.1 * cap {
                continue;
            }
            if kept.iter().all(|k| (k - u).abs() > APART) {
                kept.push(u);
            }
        }
        sort_by(&mut kept, f64::total_cmp);
        let cover = outline::carrier(&own);
        let wide = |u| outline::half_width(&own, u, cover) / outline::effective_width(&own);
        let half = |u: f64| {
            // The straight run from the outer thirds to the foot and the tip.
            let (chord, full) = match u {
                u if u < 1. / 3. => (wide(1. / 3.) * 3. * u, broad),
                u if u > 2. / 3. => (wide(2. / 3.) * 3. * (1. - u), blunt),
                u => (wide(u), 1.),
            };
            let smooth = chord + (wide(u) - chord) * full;
            let phase = (u * teeth).fract();
            let cut = match phase < POINT {
                true => 1. - phase / POINT,
                false => (phase - POINT) / (1. - POINT),
            };
            let depth = if toothed {
                TOOTH * leaf.serration_depth * teeth.min(1.)
            } else {
                0.
            };
            // A lobe rises steeply from its notch, is widest at its point
            // and falls back to the next.
            let phase = (u * lobes).fract();
            let notch = match phase {
                f if f < NOTCH => 1. - f / NOTCH * 0.85,
                f if f < LOBE_POINT => 0.15 * (LOBE_POINT - f) / (LOBE_POINT - NOTCH),
                f => (f - LOBE_POINT) / (1. - LOBE_POINT),
            };
            let free = 1. - held(join, u);
            smooth * (1. - depth * cut * free) * (1. - LOBE * parted * notch * free)
        };
        let near = |to: f64| {
            let off = |k: &usize| (kept[*k] - to).abs();
            let all = 0..kept.len();
            all.min_by(|a, b| off(a).total_cmp(&off(b))).unwrap()
        };
        // A plain step's row beside `to`, a tooth's point before a notch.
        let wide_near = |to: f64, among: Range<usize>| {
            let worth = |k: &usize| half(kept[*k]) - (kept[*k] - to).abs();
            among.max_by(|a, b| worth(a).total_cmp(&worth(b))).unwrap()
        };
        let foot = wide_near(1. / 3. + broad * (FOOT - 1. / 3.), 0..kept.len() - 1);
        let far = wide_near(
            2. / 3. + blunt * (1. / 3. - 0.5 * cap),
            foot + 1..kept.len(),
        );
        let at: Vec<_> = (kept.iter())
            .map(|&u| match u < own_first {
                true => (u, half(own_first) * u / own_first),
                false => (u, half(u)),
            })
            .collect();
        // Between lobes no row is as wide as the blade is on average, so the
        // plain step's are the two, free of the web, that keep its area.
        // A web shorter than the first of them ends at a row of its own.
        let end = kept.iter().position(|u| *u == 2. * join);
        let web = end.filter(|&k| join > 0. && k < foot);
        let lobes = Some(&at).filter(|_| parted > 0.);
        let lobes =
            lobes.and_then(|at| Lobes::of(at, at.iter().take_while(|row| row.0 <= join).count()));
        Self {
            plain: [foot, far],
            lobes,
            parted,
            web,
            third: near(1. / 3.),
            at,
            join,
            apart,
            rib,
            closed: (join > 0. && p.pinna_continuation >= 1.).then_some(own.length),
        }
    }

    /// Vertices one blade stores: its foot, its rows, its tip and the
    /// corners of its coarser steps' own.
    pub(super) fn stride(&self) -> usize {
        let own = self.lobes.as_ref().map_or(0, |l| l.own(self.plain).count());
        2 * (self.at.len() + own) + 2
    }

    /// The most indices one blade draws at its finest.
    pub(super) fn indices(&self) -> usize {
        6 * self.at.len()
    }

    /// The indices one blade draws in the coarse step.
    pub(super) fn coarse_indices(&self) -> usize {
        if self.lobes.is_some() {
            9
        } else {
            6
        }
    }

    /// The most indices one blade draws with its lobes simplified.
    pub(super) fn lobed_indices(&self) -> usize {
        let of = |l: &Lobes| 6 * (l.core.len() + l.points.len());
        self.lobes.as_ref().map_or(0, of)
    }

    /// Whether the finest blade has more rows than the plain step keeps.
    pub(super) fn detailed(&self) -> bool {
        self.at.len() > 2
    }
}

/// How firmly a margin is held to its neighbour at share `u`: wholly to the
/// join, then easing to the free outline.
fn held(join: f64, u: f64) -> f64 {
    let reach = join.min(1. - join);
    match reach > 0. {
        true => (1. - (u - join).max(0.) / reach).max(0.),
        false => 0.,
    }
}

/// The triangles over the rows `kept`, foot to tip, wound to face +Z. The
/// diagonals mirror with the rank: the renderer sums the adjacent faces at
/// each vertex before it applies the sheet's curl.
pub(super) fn strip(kept: &[usize], tip: usize, footed: bool, mirrored: bool) -> Vec<[u32; 3]> {
    let pair = |k: usize| [1 + 2 * k as u32, 2 + 2 * k as u32];
    let mut out = Vec::new();
    if !footed {
        let [l, r] = pair(kept[0]);
        out.push([0, r, l]);
    }
    for two in kept.windows(2) {
        let ([l, r], [m, s]) = (pair(two[0]), pair(two[1]));
        out.extend(match mirrored {
            true => [[l, r, m], [m, r, s]],
            false => [[l, r, s], [l, s, m]],
        });
    }
    let [l, r] = pair(*kept.last().unwrap());
    out.push([l, r, tip as u32]);
    out
}

/// A small blade's share of its size at `t` of the way along its leaflet by
/// number, which weakens
/// toward its tip as the frond that bears it does.
pub(super) fn vigour(p: &CanopyParams, t: f64) -> f64 {
    strength(p, (1. - t, 1.), 0.55 * t * (1. - p.leaflet_decline), t)
}

/// The blades of one rank, `sign` its side of the axis, base to tip, and
/// the axis's end after them.
fn rank(
    leaf: &ElementParams,
    p: &CanopyParams,
    (line, q, rows): (&[(f64, Vec3)], f64, &Rows),
    sign: f64,
) -> Vec<Blade> {
    let blade = |j: usize| {
        // The first pair stands half a space from the stalk that bears them,
        // and a pair comes out at the axis's end.
        let t = (j as f64 - 0.5) / (q - 0.5);
        let (foot, run) = station(line, laid(t, p));
        let face = Vec3::X.cross(run).normalized();
        let birth = (q - j as f64).min(1.);
        let born = birth * birth * (3. - 2. * birth);
        let grown = divided(p) * born;
        let vigour = vigour(p, t);
        // A blade that divides in its turn lays its lobes into the room beside
        // it: its breadth follows its place, no longer its length. One laid
        // before the axis had its strength is as slim as it is short.
        let parted = lobed(p);
        let breadth = vigour * (1. - parted) + room(t, p) * gained(p, (1. - t, 1.)) * parted;
        let (sin, cos) = ((60. + p.leaflet_pitch / 4.) * (1. - 0.2 * t))
            .to_radians()
            .sin_cos_fixed();
        let axis = run * cos + Vec3::X * (sign * sin);
        Blade {
            foot,
            edge: match rows.join > 0. {
                true => Vec3::X * (sign * rows.rib * (1. - 0.5 * t)),
                false => Vec3::ZERO,
            },
            axes: [axis, face, axis.cross(face)],
            length: 0.62 * leaf.width * (grown * vigour),
            width: 0.84 * rows.apart * (grown * breadth),
            born,
            grown,
        }
    };
    let mut all: Vec<_> = (1..q.ceil() as usize).map(blade).collect();
    // The axis's own end, a pair not yet out: the last blade's web runs to it.
    let end = Blade {
        foot: line[line.len() - 1].1,
        edge: Vec3::ZERO,
        axes: [Vec3::ZERO; 3],
        length: 0.,
        width: 0.,
        born: 0.,
        grown: 0.,
    };
    all.push(end);
    all
}

/// Blade `k`'s vertices, foot, rows left then right, tip and the corners of
/// its coarser steps' own, each with its
/// surface coordinates. leaf_surface_curl works in metres (68 mm axial, 30 mm
/// transverse), so its displacement vanishes with the blade.
fn vertices(blades: &[Blade], k: usize, rows: &Rows, cup: f64, sign: f64) -> Vec<(Vec3, [f32; 2])> {
    let b = &blades[k];
    let [_, face, side] = b.axes;
    // Blades one web joins are one sheet with many tips. Their tips read one
    // reach, by which the renderer knows such a sheet and keeps its shape.
    let long = rows.closed.unwrap_or(b.length);
    let reach = (long / (long + 0.068)) as f32;
    // Neighbours mirror one another across the seam they share.
    let turn = if rows.closed.is_some() && k % 2 == 1 {
        -1.
    } else {
        1.
    };
    let margin = sign * b.width / (b.width + 0.030);
    let mut out = vec![(b.foot, [0., 0.])];
    for &(u, share) in &rows.at {
        let half = share * b.width;
        for hand in [-1., 1.] {
            let own = b.rib(u) + side * (hand * half) + face * (cup * half);
            // The rank's next blade lies on the left of one side's blades and
            // on the right of the other's.
            let above = sign * hand < 0.;
            let beside = match above {
                true => blades.get(k + 1),
                false => k.checked_sub(1).map(|k| &blades[k]),
            };
            let (at, hold) = match beside.filter(|_| rows.join > 0.) {
                Some(n) => {
                    // The seam lies midway, and at a pair not yet out on it.
                    let hold = held(rows.join, u) * b.grown;
                    let (from, to) = (b.rib(u), n.rib(u));
                    let seam = match above {
                        true => from + (to - from) * (1. - 0.5 * n.born),
                        false => to + (from - to) * (1. - 0.5 * b.born),
                    };
                    (own + (seam - own) * hold, hold)
                }
                None => (own, 0.),
            };
            // The surface curls a blade by its place across. At a web's foot
            // that stays by the axis, which no curl moves, yet never nothing:
            // the renderer turns the surface by how it changes.
            let edge = if u > 0. {
                1. - (1. - SEAM) * hold
            } else {
                FOOTING
            };
            let across = turn * hand * margin * edge;
            out.push((at, [u as f32 * reach, across as f32]));
        }
    }
    out.push((b.rib(1.), [reach, 0.]));
    if let Some(lobes) = &rows.lobes {
        for (k, by) in lobes.own(rows.plain) {
            let rib = b.rib(rows.at[k].0);
            // The coarse step's corners read as the plain step's rows, which
            // move onto them.
            let read = match lobes.ends.iter().position(|end| by == 2 && *end == k) {
                Some(end) => rows.plain[end],
                None => k,
            };
            for hand in [1, 2] {
                let (at, coord) = (out[2 * k + hand].0, out[2 * read + hand].1);
                out.push((rib + (at - rib) * lobes.out[by], coord));
            }
        }
    }
    out
}

/// The two triangles that keep most of a blade's own area: a kite over one
/// row, or the oblong between two.
fn coarse(points: &[Vec3], rows: &Rows, footed: bool) -> Vec<[u32; 3]> {
    let tip = points.len() - 1;
    let area = |list: &[[u32; 3]]| -> f64 {
        let each = list.iter().map(|t| {
            let [a, b, c] = t.map(|i| points[i as usize]);
            (b - a).cross(c - a).length()
        });
        each.sum()
    };
    let whole: Vec<usize> = (0..rows.at.len()).collect();
    let whole = area(&strip(&whole, tip, footed, false));
    let pair = |k: usize| [1 + 2 * k as u32, 2 + 2 * k as u32];
    let all = 0..rows.at.len();
    let kites = all.clone().map(|k| {
        let [l, r] = pair(k);
        [[0, r, l], [l, r, tip as u32]]
    });
    let below = |k: usize| (0..k).map(move |i| (i, k));
    let oblongs = all.flat_map(below).map(|(i, k)| {
        let ([l, r], [m, s]) = (pair(i), pair(k));
        [[l, r, s], [l, s, m]]
    });
    let off = |list: &[[u32; 3]; 2]| (area(list) - whole).abs();
    kites
        .chain(oblongs)
        .min_by(|a, b| off(a).total_cmp(&off(b)))
        .unwrap()
        .to_vec()
}

/// Draw both ranks onto `e`, blade by blade from the base, and the coarser
/// steps beside them.
pub(super) fn draw(
    e: &mut Element,
    leaf: &ElementParams,
    p: &CanopyParams,
    line: &[(f64, Vec3)],
    (q, rows): (f64, &Rows),
    steps: &mut Steps,
) {
    let ranks = [-1., 1.].map(|sign| rank(leaf, p, (line, q, rows), sign));
    let footed = rows.at[0].0 == 0.;
    let (all, tip) = (
        (0..rows.at.len()).collect::<Vec<_>>(),
        2 * rows.at.len() + 1,
    );
    let foot = footed.then_some(0).into_iter().chain(rows.web);
    let plain: Vec<_> = foot.chain(rows.plain).collect();
    // The rows a closed web holds whole, and each rank's last blade.
    let seam = rows.at.iter().filter(|_| rows.closed.is_some());
    let seam = seam.take_while(|row| row.0 <= rows.join).count();
    // The rows below its free margin.
    let free = rows.at.iter().take_while(|row| row.0 < 2. * rows.join);
    let free = free.count();
    let mut before: [Option<Vec<u32>>; 2] = [None, None];
    // The coarsest step is chosen on a blade halfway up: the first is weak, and
    // a web is wide beside it.
    let middle = vertices(&ranks[0], (ranks[0].len() - 1) / 2, rows, leaf.cup, -1.);
    let middle: Vec<Vec3> = middle[..=tip].iter().map(|v| v.0).collect();
    let two = match &rows.lobes {
        Some(lobes) => lobes.oblong(tip),
        None => coarse(&middle, rows, footed),
    };
    let mut below = None;
    let (mut clear, mut weight) = (0., 0.);
    for k in 0..ranks[0].len() - 1 {
        for ((blades, sign), before) in ranks.iter().zip([-1., 1.]).zip(&mut before) {
            let blade = &blades[k];
            let drawn = vertices(blades, k, rows, leaf.cup, sign);
            let mut points: Vec<Vec3> = drawn.iter().map(|v| v.0).collect();
            let mut known = vec![None; points.len()];
            // The blade's near margin is the last one's far margin.
            if let Some(last) = before.take() {
                let right = usize::from(sign < 0.);
                for row in (0..seam).map(|row| 1 + 2 * row) {
                    let shared = last[row + right];
                    known[row + 1 - right] = Some(shared);
                    points[row + 1 - right] = e.positions[shared as usize];
                }
            }
            // A birth can be smaller than one stored coordinate.
            let whole = |t: &[u32; 3]| !collapsed(&points, t);
            let mut lists = [&all, &plain].map(|kept| strip(kept, tip, footed, sign < 0.));
            let mut lobed = Vec::new();
            if let Some(lobes) = &rows.lobes {
                lobed = lobes.triangles(tip, footed, sign < 0.);
                lobes.slimmed(&mut lists[1], rows.plain, tip);
            }
            let hexagon = strip(&rows.plain, tip, false, sign < 0.);
            if !hexagon.iter().chain(&two).all(whole) {
                continue;
            }
            // The corners only a coarser step draws come first: a reader that
            // parts the blades by the finest step then finds them on their own.
            let mut at = vec![0; points.len()];
            for i in (tip + 1..points.len()).chain(0..=tip) {
                at[i] = known[i].unwrap_or(e.positions.len() as u32);
                if known[i].is_none() {
                    e.positions.push(points[i]);
                    e.coords.extend(drawn[i].1);
                }
            }
            let push = |out: &mut Vec<u32>, list: &[[u32; 3]]| {
                out.extend(
                    list.iter()
                        .filter(|t| whole(t))
                        .flatten()
                        .map(|i| at[*i as usize]),
                );
            };
            push(&mut e.indices, &lists[0]);
            push(&mut steps.lobed, &lobed);
            push(&mut steps.plain, &lists[1]);
            push(&mut steps.coarse, &two);
            for (k, (row, by)) in rows
                .lobes
                .iter()
                .flat_map(|l| l.own(rows.plain))
                .enumerate()
            {
                let rib = blade.rib(rows.at[row].0);
                steps.own[by].extend([1, 2].map(|hand| (at[tip + 2 * k + hand], rib)));
            }
            *before = rows.closed.map(|_| at);
            let strayed = |list: &[[u32; 3]]| super::deviation(&points[1..tip], &points, list);
            steps.plain_error = steps.plain_error.max(strayed(&lists[1]));
            if !lobed.is_empty() {
                let off = off_outline(&points[1 + 2 * free..tip], &points, &lobed);
                steps.lobed_error = steps.lobed_error.max(off);
            }
            steps.coarse_error = steps.coarse_error.max(strayed(&two));
            if sign < 0. {
                let row = 1 + 2 * rows.third;
                let own = [points[0], points[row], points[row + 1], points[tip]];
                if let Some(last) = below.replace(own) {
                    let (space, length) = gap(last, own);
                    clear += space * length;
                    weight += length;
                }
            }
        }
    }
    if weight > 0. {
        steps.gap = 0.5 * divided(p) * clear / weight;
    }
    // Lobes reach across the clear space, and the ribbon that stands for the
    // leaflet loses each blade with them.
    let blades = 0.5 * rows.apart * divided(p) * rows.parted;
    steps.gap = steps.gap.max(blades);
}
