//! The small blades a continued leaflet bears in two ranks: each the leaf
//! element's own outline drawn as rows of two margin points, its teeth cut
//! into them, and held to its neighbours on the rank as far as
//! `leafletJoin` says. Every blade of a leaflet has the same rows, so each
//! coarser step names a few of the finest one's vertices.
use super::{collapsed, gap, station};
use crate::{
    math::{Transcendental, Vec3},
    pipeline::foliage::{leaflet::strength, outline, CanopyParams, Element, ElementParams},
};

/// What a tooth of full depth cuts from the half width beside it, and how
/// far along its own length its point stands.
const TOOTH: f64 = 0.25;
const POINT: f64 = 0.7;
/// Rows nearer than this draw one: a sliver no view resolves.
const APART: f64 = 0.015;
/// Where a blade with a broad foot has its full width.
const FOOT: f64 = 0.06;
/// How far across its blade a web's foot is read as.
const FOOTING: f64 = 0.1;
/// How far a margin's surface coordinate goes on a seam, which is no free
/// edge (`joined::SEAM`).
const SEAM: f64 = 0.75;

/// The rows every blade of one leaflet is drawn by, and its spacing.
pub(super) struct Rows {
    /// Each row's share up the blade and its half width as a share of the
    /// blade's greatest width.
    at: Vec<(f64, f64)>,
    /// The two rows the plain step keeps.
    plain: [usize; 2],
    /// The row at a third, which the clear gap is measured on.
    third: usize,
    join: f64,
    /// Metres between two blades of a rank.
    apart: f64,
    /// The half width of the axis a web starts beside, at the axis's base.
    rib: f64,
}

/// The coarser steps' triangles, each a choice of the finest's vertices.
#[derive(Default)]
pub(super) struct Steps {
    pub(super) plain: Vec<u32>,
    pub(super) coarse: Vec<u32>,
    /// How far each strays from the finest, in metres.
    pub(super) plain_error: f64,
    pub(super) coarse_error: f64,
    /// Half the clear space between two blades (`gap`).
    pub(super) gap: f64,
}

struct Blade {
    foot: Vec3,
    /// From the axis's midline to its edge on this blade's side.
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
        self.foot + (axis * u - face * (0.10 * u * u)) * self.length
    }
}

impl Rows {
    pub(super) fn new(leaf: &ElementParams, p: &CanopyParams, (q, rib): (f64, f64)) -> Self {
        let apart = leaf.length / q;
        let teeth = leaf.serration_count * 0.62 * leaf.width / leaf.length;
        let own = ElementParams {
            length: 0.62 * leaf.width,
            width: 0.84 * apart,
            serration_depth: 0.,
            ..*leaf
        };
        let join = p.leaflet_join;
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
        if join > 0. {
            shares.extend([0., join, (2. * join).min(1.)]);
        }
        let toothed = leaf.serration_depth > 0. && teeth > 0.;
        for k in (0..teeth.ceil() as usize).filter(|_| toothed) {
            shares.extend([k as f64, k as f64 + POINT].map(|k| k / teeth));
        }
        shares.retain(|u| *u < 1. - 0.1 * cap && (*u > 0. || join > 0.));
        // Stable, so of two rows on one place the outline's own stays.
        let mut kept: Vec<f64> = Vec::new();
        for u in shares {
            if kept.iter().all(|k| (k - u).abs() > APART) {
                kept.push(u);
            }
        }
        kept.sort_by(f64::total_cmp);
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
            smooth * (1. - depth * cut * (1. - held(join, u)))
        };
        let near = |to: f64| {
            let off = |k: &usize| (kept[*k] - to).abs();
            let all = 0..kept.len();
            all.min_by(|a, b| off(a).total_cmp(&off(b))).unwrap()
        };
        // A plain step's row beside `to`, a tooth's point before a notch.
        let wide_near = |to: f64| {
            let worth = |k: &usize| half(kept[*k]) - (kept[*k] - to).abs();
            let all = 0..kept.len();
            all.max_by(|a, b| worth(a).total_cmp(&worth(b))).unwrap()
        };
        let foot = wide_near(1. / 3. + broad * (FOOT - 1. / 3.));
        let far = wide_near(2. / 3. + blunt * (1. / 3. - 0.5 * cap));
        Self {
            plain: [foot, far.max(foot + 1)],
            third: near(1. / 3.),
            at: kept.iter().map(|&u| (u, half(u))).collect(),
            join,
            apart,
            rib: rib * firm(join),
        }
    }

    /// Vertices one blade stores: its foot, its rows and its tip.
    pub(super) fn stride(&self) -> usize {
        2 * self.at.len() + 2
    }

    /// The most indices one blade draws at its finest.
    pub(super) fn indices(&self) -> usize {
        6 * self.at.len()
    }

    /// Whether the finest blade has more rows than the plain step keeps.
    pub(super) fn detailed(&self) -> bool {
        self.at.len() > 2
    }
}

/// How far a web has closed: a shallow join first draws the feet together.
fn firm(join: f64) -> f64 {
    (10. * join).min(1.)
}

/// How firmly a margin is held to its neighbour at share `u`: wholly to the
/// join, then easing to the free outline.
fn held(join: f64, u: f64) -> f64 {
    let reach = join.min(1. - join);
    match reach > 0. {
        true => firm(join) * (1. - (u - join).max(0.) / reach).max(0.),
        false => 0.,
    }
}

/// The triangles over the rows `kept`, foot to tip, wound to face +Z. The
/// diagonals mirror with the rank: the renderer sums the adjacent faces at
/// each vertex before it applies the sheet's curl.
fn strip(kept: &[usize], tip: usize, footed: bool, mirrored: bool) -> Vec<[u32; 3]> {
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

/// A small blade's share of its size at `t` along its leaflet, which weakens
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
        let t = j as f64 / q;
        let (foot, run) = station(line, t);
        let face = Vec3::X.cross(run).normalized();
        let birth = (q - j as f64).min(1.);
        let born = birth * birth * (3. - 2. * birth);
        let grown = p.pinna_continuation * born;
        let vigour = grown * vigour(p, t);
        let (sin, cos) = ((60. + p.leaflet_pitch / 4.) * (1. - 0.2 * t))
            .to_radians()
            .sin_cos_fixed();
        let axis = run * cos + Vec3::X * (sign * sin);
        Blade {
            foot,
            edge: Vec3::X * (sign * rows.rib * (1. - 0.5 * t)),
            axes: [axis, face, axis.cross(face)],
            length: 0.62 * leaf.width * vigour,
            width: 0.84 * rows.apart * vigour,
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

/// Blade `k`'s vertices, foot, rows left then right, and tip, each with its
/// surface coordinates. leaf_surface_curl works in metres (68 mm axial, 30 mm
/// transverse), so its displacement vanishes with the blade.
fn vertices(blades: &[Blade], k: usize, rows: &Rows, cup: f64, sign: f64) -> Vec<(Vec3, [f32; 2])> {
    let b = &blades[k];
    let [_, face, side] = b.axes;
    let reach = (b.length / (b.length + 0.068)) as f32;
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
            let across = hand * margin * edge;
            // A web starts at the axis's edge: on it, the two would share a plane.
            let at = if u > 0. { at } else { at + b.edge };
            out.push((at, [u as f32 * reach, across as f32]));
        }
    }
    out.push((b.rib(1.), [reach, 0.]));
    out
}

/// The two triangles that keep most of a blade's own area: a kite over one
/// row, or the oblong between two.
fn coarse(points: &[Vec3], rows: &Rows, footed: bool) -> [[u32; 3]; 2] {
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
    let (all, tip) = ((0..rows.at.len()).collect::<Vec<_>>(), rows.stride() - 1);
    let plain = match footed {
        true => vec![0, rows.plain[0], rows.plain[1]],
        false => rows.plain.to_vec(),
    };
    let mut two = None;
    let mut below = None;
    let (mut clear, mut weight) = (0., 0.);
    for k in 0..ranks[0].len() - 1 {
        for (blades, sign) in ranks.iter().zip([-1., 1.]) {
            let drawn = vertices(blades, k, rows, leaf.cup, sign);
            let points: Vec<Vec3> = drawn.iter().map(|v| v.0).collect();
            // A birth can be smaller than one stored coordinate.
            let whole = |t: &[u32; 3]| !collapsed(&points, t);
            let lists = [&all, &plain].map(|kept| strip(kept, tip, footed, sign < 0.));
            let two = *two.get_or_insert_with(|| coarse(&points, rows, footed));
            let hexagon = strip(&rows.plain, tip, false, sign < 0.);
            if !hexagon.iter().chain(&two).all(whole) {
                continue;
            }
            let offset = e.positions.len() as u32;
            let push = |out: &mut Vec<u32>, list: &[[u32; 3]]| {
                out.extend(
                    list.iter()
                        .filter(|t| whole(t))
                        .flatten()
                        .map(|i| i + offset),
                );
            };
            push(&mut e.indices, &lists[0]);
            push(&mut steps.plain, &lists[1]);
            push(&mut steps.coarse, &two);
            let strayed = |list: &[[u32; 3]]| super::deviation(&points[1..tip], &points, list);
            steps.plain_error = steps.plain_error.max(strayed(&lists[1]));
            steps.coarse_error = steps.coarse_error.max(strayed(&two));
            e.positions.extend(&points);
            e.coords.extend(drawn.iter().flat_map(|v| v.1));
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
        steps.gap = 0.5 * p.pinna_continuation * clear / weight;
    }
}
