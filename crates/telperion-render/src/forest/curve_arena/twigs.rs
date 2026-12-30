//! A tree's thin twigs gathered into fewer and wider ones
//! (`steps::twig_levels`), as the forest stores them: behind the tree's other
//! points one row with the box they lie in, then sixteen bytes a twig, the
//! finest size first. Each size in reach of the view is a job of its own
//! (`forest_twig.wgsl`), so the others cost a picture nothing.
use telperion_core::{
    math::Vec3,
    steps::{TwigLevel, TwigWidths, TWIG_LEVELS},
    surface::Curve,
};

use super::{
    pack::{thinnest_far, CurveJobGpu, CurvePointGpu},
    CurveSpan,
};
use crate::device::{RenderError, Result};

/// The width of a box on screen, in pixels, at which the twigs in it begin to
/// give way to the finer ones, and at which they have: `TWIG_SPLIT` in
/// `forest_twig.wgsl`.
const SPLIT_PX: [f64; 2] = [11.0, 15.0];
/// `CurveJobGpu::first_point` of a job of twigs.
const TWIG_JOB: u32 = 1 << 31;
/// Where `CurveJobGpu::first_seg` of one has its size.
const LEVEL_SHIFT: u32 = 29;
const _: () = assert!(TWIG_LEVELS <= 1 << (u32::BITS - LEVEL_SHIFT));
const TWIGS_A_ROW: usize = 2;
/// The bits of the box's row that count the sizes, before how far behind.
const SIZE_BITS: u32 = 8;
/// The bit of that row that says some of the twigs are dead, and which are is
/// then the lowest bit of each one's width.
const SOME_DEAD: u32 = 1 << 16;

#[cfg(test)]
thread_local! {
    /// Whether trees packed now are drawn by their own twigs alone, as the
    /// ones a far tree is held against.
    pub(crate) static OWN_ALONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Where one tree's twigs lie among its points.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct TwigSpan {
    /// The row with their box, counted from the tree's first point.
    pub first: u32,
    /// How many there are of each size, none for a tree without.
    pub counts: [u32; TWIG_LEVELS],
    /// How wide the finest boxes are in metres; each next is twice as wide.
    pub size: f32,
    /// How far any part of the tree is at most from the middle of it.
    pub reach: f32,
}

impl Eq for TwigSpan {}

impl TwigSpan {
    /// The span as it came by the wire, refused if a job cannot name them all.
    pub(crate) fn named(self) -> Result<Self> {
        nameable(self.twigs()).map(|()| self)
    }

    /// How many points they take.
    pub(crate) fn rows(&self) -> usize {
        match self.twigs() {
            0 => 0,
            twigs => 1 + twigs.div_ceil(TWIGS_A_ROW),
        }
    }

    /// How many there are of all sizes. Counts from the wire may be past what
    /// a Wasm `usize` holds, and are then of no tree.
    fn twigs(&self) -> usize {
        let counts = self.counts.iter().map(|&c| c as usize);
        counts.fold(0, usize::saturating_add)
    }

    /// Whether they are the last of a tree's `points`, size after size.
    pub(crate) fn closes(&self, points: usize) -> bool {
        let sound = |v: f32| v.is_finite() && v >= 0.0;
        let sizes = self.counts.windows(2).all(|c| c[0] > 0 || c[1] == 0);
        sizes
            && sound(self.size)
            && sound(self.reach)
            && match self.rows() {
                0 => self.first == 0,
                rows => (self.first as usize).checked_add(rows) == Some(points),
            }
    }

    /// The limb each moves with.
    pub(crate) fn limbs<'a>(&self, points: &'a [CurvePointGpu]) -> impl Iterator<Item = u32> + 'a {
        let twigs = self.twigs();
        let rows = points.get(self.first as usize + 1..).unwrap_or_default();
        let limb = |twig: &[u32; 4]| twig[3] & 0xFFFF;
        let twigs = rows.as_flattened().as_chunks::<4>().0.iter().take(twigs);
        twigs.map(limb)
    }
}

/// The twigs of `curve` too thin for a far tree, gathered. A sapling keeps
/// them all in its far wood, which is drawn no further than they are wide.
/// `leaves` is the area of its leaves, `known` as `twig_levels` has it.
pub(crate) fn far_twigs(
    curve: &Curve,
    leaves: f64,
    passing: bool,
    known: &[TwigWidths],
) -> Vec<TwigLevel> {
    telperion_core::steps::twig_levels(curve, thinnest_far(curve, false), leaves, passing, known)
}

/// Appends `levels` to the `points` of a tree. `run_to_limb` holds the limb of
/// each run.
pub(crate) fn append(
    curve: &Curve,
    levels: &[TwigLevel],
    run_to_limb: &[u32],
    points: &mut Vec<CurvePointGpu>,
) -> Result<TwigSpan> {
    #[cfg(test)]
    let levels = if OWN_ALONE.get() { &[] } else { levels };
    let twigs = || levels.iter().flat_map(|l| &l.sticks);
    let ends = || twigs().flat_map(|t| t.ends);
    let (Some(one), Some(bounds)) = (ends().next(), curve.bounds()) else {
        return Ok(TwigSpan::default());
    };
    nameable(levels.iter().map(|l| l.sticks.len()).sum())?;
    let min = ends().fold(one, |a, b| {
        Vec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z))
    });
    let max = ends().fold(one, |a, b| {
        Vec3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z))
    });
    let sides = max - min;
    let first = points.len() as u32;
    let size = levels[0].size as f32;
    let f = |v: f64| (v as f32).to_bits();
    // How many sizes, and how far behind its place a twig is drawn, in boxes.
    let behind = code(levels[0].behind / levels[0].size, 8);
    let some_dead = twigs().any(|t| t.dead);
    let dead = if some_dead { SOME_DEAD } else { 0 };
    let sizes = levels.len() as u32 | behind << SIZE_BITS | dead;
    let [x, y, z] = [min.x, min.y, min.z].map(f);
    points.push([
        x,
        y,
        z,
        f(sides.x),
        f(sides.y),
        f(sides.z),
        size.to_bits(),
        sizes,
    ]);
    let words: Vec<u32> = twigs()
        .flat_map(|t| {
            let part = |v: f64, low: f64, side: f64| code((v - low) / side.max(1e-9), 16);
            let [[ax, ay, az], [bx, by, bz]] = t.ends.map(|p| {
                [
                    part(p.x, min.x, sides.x),
                    part(p.y, min.y, sides.y),
                    part(p.z, min.z, sides.z),
                ]
            });
            let limb = run_to_limb.get(t.run as usize).copied().unwrap_or(0) & 0xFFFF;
            let half = match some_dead {
                true => half(t.half) & !1 | u32::from(t.dead),
                false => half(t.half),
            };
            let look = half << 16 | radius(t.radius) << 24 | code(t.sky, 4) << 28;
            [ax | ay << 16, az | bx << 16, by | bz << 16, limb | look]
        })
        .collect();
    points.extend(words.chunks(8).map(|row| {
        let mut point = [0; 8];
        point[..row.len()].copy_from_slice(row);
        point
    }));
    let mut counts = [0; TWIG_LEVELS];
    for (count, level) in counts.iter_mut().zip(levels) {
        *count = level.sticks.len() as u32;
    }
    Ok(TwigSpan {
        first,
        counts,
        size,
        reach: (bounds.max - bounds.min).length() as f32,
    })
}

/// Refuses more twigs than a job has numbers for beside its size.
fn nameable(twigs: usize) -> Result<()> {
    let most = 1usize << LEVEL_SHIFT;
    let refused = || format!("a tree has {twigs} gathered twigs and a job can name {most}");
    let fits = (twigs <= most).then_some(());
    fits.ok_or_else(|| RenderError::InvalidInput(refused()))
}

/// `share`, `0` to `1`, in so many bits.
fn code(share: f64, bits: u32) -> u32 {
    let most = f64::from((1u32 << bits) - 1);
    (share.clamp(0.0, 1.0) * most).round() as u32
}

/// Half a twig's drawn width, 0.12 mm to 4 m, in eight bits: 2 % off at most.
fn half(metres: f64) -> u32 {
    code((metres.max(1e-9).log2() + 13.0) / 15.0, 8)
}

/// The radius its bark is read by, 0.24 to 16 mm, in four.
fn radius(metres: f64) -> u32 {
    code((metres.max(1e-9).log2() + 12.0) / 6.0, 4)
}

impl CurveSpan {
    /// The jobs of the twigs whose size is drawn anywhere on a tree `distance`
    /// metres from the eye, where a metre at one metre is `scale` pixels long.
    pub(super) fn twig_jobs(
        self,
        distance: f64,
        scale: f64,
        out_offset: u32,
    ) -> impl Iterator<Item = CurveJobGpu> {
        let TwigSpan {
            first,
            counts,
            size,
            reach,
        } = self.twigs;
        let pixels = |far: f64| scale / (distance + far * f64::from(reach)).max(0.01);
        let [most, least] = [pixels(-1.0), pixels(1.0)];
        let last = counts.iter().filter(|&&c| c > 0).count();
        let (mut from, mut out) = (0, out_offset);
        (0..last).filter_map(move |level| {
            let job = CurveJobGpu {
                first_seg: from | (level as u32) << LEVEL_SHIFT,
                seg_count: counts[level],
                out_offset: out,
                tree_id: self.tree_id,
                first_point: (self.first_point + first) | TWIG_JOB,
            };
            from += counts[level];
            let own = f64::from(size) * f64::from(1u32 << level);
            // The finest comes in by degree beside the next.
            let nearest = usize::from(last == TWIG_LEVELS);
            let wide = level <= nearest || own * least < SPLIT_PX[1];
            let fine = level + 1 == last || 2.0 * own * most > SPLIT_PX[0];
            (wide && fine).then(|| {
                out += counts[level];
                job
            })
        })
    }
}

/// Refuses twigs that do not lie where `span` says, right behind the rest of
/// a tree's `points`.
pub(crate) fn valid(span: &TwigSpan, points: &[CurvePointGpu]) -> Result<()> {
    let head_is_sound = |head: &CurvePointGpu| {
        (head[7] & ((1 << SIZE_BITS) - 1)) as usize
            == span.counts.iter().filter(|&&c| c > 0).count()
            && head[6] == span.size.to_bits()
            && head[..6].iter().all(|&v| f32::from_bits(v).is_finite())
    };
    let head = points.get(span.first as usize);
    let sound = span.closes(points.len()) && (span.rows() == 0 || head.is_some_and(head_is_sound));
    let refused = || RenderError::InvalidInput("invalid packed twigs".into());
    sound.then_some(()).ok_or_else(refused)
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::{mesh, presets::Preset};

    fn birch() -> (Curve, Vec<TwigLevel>, Vec<CurvePointGpu>, TwigSpan) {
        let mut family = Preset::SilverBirch.parameters();
        family.age = 15.0;
        let curve = mesh::drawn(&family).unwrap().curve;
        let limbs: Vec<u32> = (0..curve.runs.len() as u32).collect();
        let levels = far_twigs(&curve, 1.0, false, &[]);
        let mut points = vec![[7; 8]; 5];
        let span = append(&curve, &levels, &limbs, &mut points).unwrap();
        (curve, levels, points, span)
    }

    /// Which twigs are dead is told only for a tree that has some, and costs
    /// each no more than a step of its width.
    #[test]
    fn a_packed_twig_says_whether_it_is_dead() {
        let (curve, mut levels, points, span) = birch();
        let head = span.first as usize;
        assert_eq!(points[head][7] & SOME_DEAD, 0);
        for (i, twig) in levels.iter_mut().flat_map(|l| &mut l.sticks).enumerate() {
            twig.dead = i % 3 == 0;
        }
        let mut packed = vec![[7; 8]; 5];
        assert_eq!(append(&curve, &levels, &[], &mut packed).unwrap(), span);
        assert_eq!(packed[head][7], points[head][7] | SOME_DEAD);
        let words = |rows: &[CurvePointGpu]| rows[head + 1..].as_flattened().to_vec();
        let [was, is] = [&points, &packed].map(|rows| words(rows));
        let looks = was.chunks(4).zip(is.chunks(4)).take(span.twigs());
        for (i, (was, is)) in looks.enumerate() {
            let wide = |twig: &[u32]| twig[3] >> 16 & 0xFF;
            assert_eq!(wide(is) & 1 == 1, i % 3 == 0);
            assert!(wide(is).abs_diff(wide(was)) <= 1);
            assert_eq!((&is[..3], is[3] >> 24), (&was[..3], was[3] >> 24));
        }
    }

    #[test]
    fn a_packed_twig_lies_where_it_was_and_moves_with_its_run() {
        let (_, levels, points, span) = birch();
        valid(&span, &points).unwrap();
        assert_eq!(span.first, 5);
        let head = points[5].map(|w| f64::from(f32::from_bits(w)));
        let words = points[6..].as_flattened().as_chunks::<4>().0;
        let twigs = levels.iter().flat_map(|l| &l.sticks);
        for ((twig, words), limb) in twigs.zip(words).zip(span.limbs(&points)) {
            assert_eq!(limb, twig.run & 0xFFFF);
            let halves: Vec<u32> = words.iter().flat_map(|w| [w & 0xFFFF, w >> 16]).collect();
            for (end, at) in twig.ends.iter().zip(halves.chunks(3)) {
                for (axis, want) in [end.x, end.y, end.z].into_iter().enumerate() {
                    let got = head[axis] + head[axis + 3] * f64::from(at[axis]) / 65535.0;
                    assert!((got - want).abs() < 1e-3, "{got} for {want}");
                }
            }
            let drawn = (f64::from(words[3] >> 16 & 0xFF) * 15.0 / 255.0 - 13.0).exp2();
            let want = twig.half.max(1.23e-4);
            assert!((drawn / want - 1.0).abs() < 0.03, "{drawn} for {want}");
        }
    }

    #[test]
    fn a_picture_counts_the_sizes_it_draws_and_no_others() {
        let (.., span) = birch();
        let tree = CurveSpan {
            tree_id: 3,
            page: 0,
            first_segment: 9,
            segment_count: 1,
            first_point: 100,
            point_count: 0,
            twigs: span,
        };
        let sizes = |distance: f64| -> Vec<u32> {
            let jobs = tree.twig_jobs(distance, 1000.0, 50);
            jobs.map(|j| j.first_seg >> LEVEL_SHIFT).collect()
        };
        assert_eq!(sizes(0.0), [0, 1], "the eye in the crown");
        assert_eq!(sizes(1e4), [TWIG_LEVELS as u32 - 1]);
        let mut before = 0;
        for metres in 1..400 {
            let seen = sizes(f64::from(metres));
            let [first, last] = [seen[0], *seen.last().unwrap()];
            assert!(first >= before && last - first + 1 == seen.len() as u32);
            before = first;
        }
        let far = f64::from(4.0 * span.reach);
        let jobs: Vec<_> = tree.twig_jobs(far, 8.0 * far, 50).collect();
        assert!(jobs.len() > 1);
        let ends = jobs.iter().map(|j| j.out_offset + j.seg_count);
        assert!(jobs[1..]
            .iter()
            .map(|j| j.out_offset)
            .eq(ends.take(jobs.len() - 1)));
        assert!(jobs.iter().all(|j| j.first_point == (105 | TWIG_JOB)));
    }

    #[test]
    fn twigs_that_do_not_lie_where_they_say_are_refused() {
        let (.., points, span) = birch();
        let wrong = [
            TwigSpan { first: 4, ..span },
            TwigSpan {
                size: f32::NAN,
                ..span
            },
            TwigSpan {
                counts: [0, 1, 0, 0, 0],
                ..span
            },
            TwigSpan {
                counts: [u32::MAX; TWIG_LEVELS],
                ..span
            },
            TwigSpan {
                first: 1,
                ..TwigSpan::default()
            },
        ];
        for span in wrong {
            assert!(valid(&span, &points).is_err(), "{span:?}");
        }
        assert!(valid(&TwigSpan::default(), &points[..5]).is_ok());
    }

    #[test]
    fn more_twigs_than_a_job_can_number_are_refused_by_name() {
        assert!(nameable(1 << LEVEL_SHIFT).is_ok());
        let counts = [1 << LEVEL_SHIFT, 1, 0, 0, 0];
        let many = TwigSpan {
            counts,
            ..TwigSpan::default()
        };
        let said = many.named().unwrap_err().to_string();
        assert!(said.contains("536870913 gathered twigs"), "{said}");
    }
}
