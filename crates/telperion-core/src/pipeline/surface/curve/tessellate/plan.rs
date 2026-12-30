//! Which rings a cluster is drawn through for one view (host decisions 2, 4
//! and 14), cluster by cluster as the GPU passes run it.
//! - A cluster outside the frustum is not drawn, and the rings of one across
//!   its edge that stand outside it are cut eight times coarser.
//! - A ring standing at least `RIBBON` pixels in radius is a tube's, a
//!   thinner one a ribbon's: a stretch between two tube rings is drawn as a
//!   tube, any other as a ribbon facing the eye (host decision 4). A shaped
//!   run is always a tube.
//! - It keeps the coarsest nested ring level whose error stands within half
//!   the error at its nearest depth; between the rings kept a curved stretch
//!   is cut along its Hermite curve until its chords sag within that half.
//! - Wood whose mesh carries its bark's relief is cut at least as finely as
//!   the relief needs, `relief_spacing` apart.
//! - Each tube ring takes the fewest sides, three times a power of two,
//!   whose polygon stands within the other half (host decision 14).
//! - A cluster draws its own first and last points, so neighbours share
//!   identical rings and meet without a crack.
use super::{shoot, Ring, Viewer};
use crate::{
    math::{Transcendental, Vec3},
    pipeline::surface::{
        buttress,
        curve::{Curve, CurveCluster, CurvePoint, LEVELS},
        twig_joint::{Shoot, SMOOTH},
    },
    Error, Result,
};

/// The most sides a ring is cut into: 3 · 2^7.
pub(super) const MOST_SIDES: u32 = 384;
/// The most pieces one stretch between two kept points is cut into.
const MOST_PIECES: usize = 256;
/// The most sides of a ring that carries the bark's relief.
const RELIEF_SIDES: u32 = 1024;
/// Pixels a metre past which a nearer view brings its vertices no closer:
/// they stand 5 mm apart there.
const RELIEF_PIXELS: f64 = 800.0;
/// Below this radius in pixels a ring is a ribbon's (host decision 4).
pub const RIBBON: f64 = 1.0;

/// A cluster's rings for one view.
#[derive(Debug, Clone)]
pub(super) struct Plan {
    pub(super) rings: Vec<Ring>,
    pub(super) first: u32,
    /// Whether it is a trunk's run, whose buried foot stands below the
    /// ground (`emit`).
    pub(super) trunk: bool,
    pub(super) grounded: bool,
    /// Whether it is a surface root run, exempt from the `y = 0` clamp and
    /// shaped by the root oval rule.
    pub(super) root: bool,
    pub(super) aerial: bool,
    /// `Curve::carries_relief`.
    pub(super) relief: bool,
    /// A tube's end thinner than this in radius, in metres, takes no cap.
    pub(super) open_under: f64,
    /// Whether the cluster closes its own tube where it starts and where it
    /// ends: at the limb's own ends, not where another goes on from its ring.
    pub(super) closed: [bool; 2],
}

impl Curve {
    /// How cluster `index` is drawn for `viewer` within `error` pixels, or
    /// nothing outside the frustum.
    #[cfg(test)]
    pub(super) fn plan(&self, index: usize, viewer: &Viewer, error: f64) -> Option<Plan> {
        self.plan_rings(
            index,
            viewer,
            error,
            false,
            self.shoot_links()[self.clusters[index].run as usize],
        )
        .expect("non-strict plan never fails")
    }

    /// How cluster `index` is drawn as closed tubes alone, every ring a
    /// tube's whatever its size, so nothing in it faces an eye
    /// (`Curve::coarse_prefix`). Refuses by name if `error` requires more than
    /// `MOST_SIDES` ring sides or `MOST_PIECES` stretch subdivisions.
    pub(super) fn plan_coarse(
        &self,
        index: usize,
        viewer: &Viewer,
        error: f64,
    ) -> Result<Option<Plan>> {
        self.plan_rings(index, viewer, error, true, 0)
    }

    /// How far apart vertices stand to carry the bark's relief at `point`,
    /// four pixels, or `None` where the mesh has none to carry: smooth bark,
    /// a twig, ridges narrower than that, or the sun's view, whose map holds
    /// the smooth wood. A budget that coarsens the wood twice leaves the
    /// relief as it is, at four times takes half its vertices each way, and
    /// past that leaves it to the ray.
    fn relief_spacing(&self, point: &CurvePoint, viewer: &Viewer, error: f64) -> Option<f64> {
        if viewer.orthographic || error > 2.0 {
            return None;
        }
        let ridge = f64::from(self.bark_relief[6]);
        let spacing = 4.0 * error.max(1.0) / viewer.pixels_at(point.centre).min(RELIEF_PIXELS);
        (spacing < ridge && self.relief_gate_at(point.radius, point.centre.y) > 0.0)
            .then_some(spacing)
    }

    pub(super) fn plan_rings(
        &self,
        index: usize,
        viewer: &Viewer,
        error: f64,
        tubes: bool,
        link: u32,
    ) -> Result<Option<Plan>> {
        let c = &self.clusters[index];
        let c = &CurveCluster {
            reach: self.cluster_reach(c),
            ..*c
        };
        if !visible(c, viewer) {
            return Ok(None);
        }
        let run = &self.runs[c.run as usize];
        // Tubes alone may be coarser from one cluster to the next.
        let other = |at: Option<usize>| {
            let beside = at.and_then(|k| self.clusters.get(k));
            tubes || beside.is_none_or(|n| n.run != c.run)
        };
        let closed = [other(index.checked_sub(1)), other(Some(index + 1))];
        let shaped = run.section.is_some();
        let ring = |point: CurvePoint, slope: f64, shape: Option<(u32, usize, usize)>| {
            let (depth, mut bend) = super::super::super::fluting::ring_depth_and_bend(
                self.cambial_fluting,
                self.furrow_depth,
                point.radius,
                run.root,
            );
            let mut buttress_amp = 0.0;
            if !shaped {
                // For projected load L, both angular derivatives of the
                // unit polar ellipse are bounded in length by 1 + L.
                let load = if run.aerial {
                    0.
                } else if run.root {
                    super::super::super::section::root_oval_load(point.radius, point.centre.y)
                } else {
                    super::super::super::section::oval_load(point.radius, self.furrow_depth)
                };
                let tilt = point.normal.y * point.normal.y + point.binormal.y * point.binormal.y;
                bend *= 1.0 + load * tilt;
                if run.trunk && !self.collars.is_empty() {
                    buttress_amp = buttress::max_amp_at(&self.collars, point.centre.y);
                    bend *= buttress::bend_factor(&self.collars, point.centre.y, point.radius);
                }
            }
            let widest = point.radius + buttress_amp;
            let rho = widest * (1.0 + depth) * viewer.pixels_at(point.centre);
            let error = error * unseen(point.centre, 1.5 * widest, viewer);
            let exact = exact_sides(rho, 0.5 * error, bend);
            if tubes && (!exact.is_finite() || exact > f64::from(MOST_SIDES)) {
                return Err(Error::InvalidInput(
                    "coarse wood error below tessellation precision",
                ));
            }
            let mut sides = sides_for(exact);
            if !tubes && self.carries_relief(run) {
                if let Some(spacing) = self.relief_spacing(&point, viewer, error) {
                    let girth = std::f64::consts::TAU * widest;
                    sides = sides.max(relief_steps(girth, spacing, 8, RELIEF_SIDES));
                }
            }
            Ok(Ring {
                socket: None,
                pole: 0.,
                form: [0.; 2],
                lean: [0.; 2],
                point,
                slope,
                sides,
                shape,
                tube: tubes || shaped || rho >= RIBBON,
            })
        };
        let first = c.first as usize;
        if let Some(section) = run.section {
            let mut rings = Vec::new();
            super::reserve_exact(&mut rings, c.count as usize, "coarse wood rings")?;
            for i in 0..c.count as usize {
                let slope = self.slope(first + i, run.first, run.count);
                rings.push(ring(
                    self.points[first + i],
                    slope,
                    Some((section, i, c.count as usize)),
                )?);
            }
            return Ok(Some(Plan {
                rings,
                first: run.first,
                trunk: run.trunk,
                grounded: run.independent_stem(),
                root: run.root,
                aerial: run.aerial,
                relief: false,
                open_under: 0.0,
                closed,
            }));
        }
        // Standalone calibration curves have no botanical termination.
        let axis = !tubes && !run.root && (run.first != 0 || run.trunk || link != 0);
        let fine = axis && !run.trunk && self.cluster_fillet(c).is_none();
        let distal = self.points[(c.first + c.count - 1) as usize].radius;
        let shoot = (link != 0 || fine) && (c.largest_radius <= 0.025 || fine && distal < 0.018);
        let resolved = shoot && c.largest_radius * nearest(c, viewer) > 4. * error;
        let kept = kept_indices(c, viewer, 0.5 * error, resolved)?;
        let slope = |g: usize| {
            let p = &self.points[g];
            if shoot
                && g > run.first as usize
                && g + 1 < (run.first + run.count) as usize
                && p.radius * viewer.pixels_at(p.centre) > 4. * error
            {
                let a = &self.points[g - 1];
                let b = &self.points[g + 1];
                let da = (p.radius - a.radius) / (p.along - a.along).max(1e-9);
                let db = (b.radius - p.radius) / (b.along - p.along).max(1e-9);
                // One harmonic mean on both sides of a station. A real
                // swelling has zero slope at its maximum.
                if da * db <= 0. {
                    0.
                } else {
                    2. * da * db / (da + db)
                }
            } else {
                self.slope(g, run.first, run.count)
            }
        };
        let stretches = kept.len().saturating_sub(1);
        let mut stretch_pieces = Vec::new();
        super::reserve_exact(&mut stretch_pieces, stretches, "coarse wood rings")?;
        let mut total_rings = 1usize;
        let mut tip_len = 0.;
        let face = link & shoot::FACE == shoot::FACE;
        let reverse = !face && link & shoot::REVERSE != 0;
        let link = link & !shoot::REVERSE;
        let bud = link & shoot::TIP != 0;
        for pair in kept.windows(2) {
            let (ga, gb) = (first + pair[0], first + pair[1]);
            let (a, b) = (&self.points[ga], &self.points[gb]);
            // |r″| is bounded by 6 |Δr| for slopes clamped to [0,2]
            // times the secant, including on a straight bearing span.
            let taper = if shoot && a.radius * viewer.pixels_at(a.centre) > 4. * error {
                6. * (a.radius - b.radius).abs()
            } else {
                0.
            };
            let rho = (a.radius * viewer.pixels_at(a.centre))
                .min(b.radius * viewer.pixels_at(b.centre))
                * (0.5 / error);
            let form = if fine && rho * 2. * error >= RIBBON {
                shoot::sag(a, b, rho)
            } else {
                0.
            };
            let middle = CurvePoint {
                centre: (a.centre + b.centre) * 0.5,
                radius: a.radius.max(b.radius),
                ..*a
            };
            let span = a.centre.distance(b.centre);
            let buttress = if run.trunk {
                buttress::max_amp_at(&self.collars, a.centre.y.min(b.centre.y))
            } else {
                0.0
            };
            let reach = 0.5 * span + 1.5 * (middle.radius + buttress);
            let error = error * unseen(middle.centre, reach, viewer);
            let exact = exact_pieces(
                a,
                b,
                viewer,
                0.5 * error,
                self.run_outline(a, b, run, Some(viewer)) + taper + form,
                self.twisting().1,
            );
            if tubes && (!exact.is_finite() || exact > MOST_PIECES as f64) {
                return Err(Error::InvalidInput(
                    "coarse wood error below tessellation precision",
                ));
            }
            let mut pieces = (exact as usize).clamp(1, MOST_PIECES);
            if !tubes && self.carries_relief(run) {
                if let Some(spacing) = self.relief_spacing(&middle, viewer, error) {
                    let steps = relief_steps(span, 1.5 * spacing, 1, MOST_PIECES as u32);
                    pieces = pieces.max(steps as usize);
                }
            }
            total_rings = total_rings.checked_add(pieces).ok_or(Error::Memory {
                store: "coarse wood rings",
                needed: u64::MAX,
            })?;
            stretch_pieces.push(pieces);
        }
        let resolved_at = |p: &CurvePoint| p.radius * viewer.pixels_at(p.centre) * (0.5 / error);
        let points = self.run_points(run);
        let joints = (fine && shoot && self.joints.high > 0.).then_some(shoot::Marked {
            law: self.joints,
            shoot: Shoot {
                foot: shoot::Marked::held(points[0].along),
                end: shoot::Marked::held(points[points.len() - 1].along),
                whole: !run.cut,
            },
            from: f64::NEG_INFINITY,
            to: f64::INFINITY,
        });
        // A point between two spans is shaped the same from both its sides.
        let station = |r: &mut Ring, g: usize| {
            let within = g > run.first as usize && g + 1 < (run.first + run.count) as usize;
            if let Some(joints) = joints.filter(|_| within) {
                let rho = resolved_at(&r.point);
                joints.raise(r, rho);
            }
        };
        let mut rings = Vec::new();
        super::reserve_exact(&mut rings, total_rings, "coarse wood rings")?;
        for (pair, pieces) in kept.windows(2).zip(stretch_pieces) {
            let (ga, gb) = (first + pair[0], first + pair[1]);
            let (a, b) = (&self.points[ga], &self.points[gb]);
            let (sa, sb) = (slope(ga), slope(gb));
            let rho = a.radius * viewer.pixels_at(a.centre) * (0.5 / error);
            let socket = if link & !super::shoot::TIP != 0 && ga == run.first as usize && rho > 2. {
                let hi = (link & !super::shoot::TIP) as usize;
                let s =
                    super::shoot::Socket::new(a, b, &self.points[hi - 1], &self.points[hi], rho);
                (s.weight > 0.).then_some(s)
            } else {
                None
            };
            let start = socket.map_or(0., |s| s.at + 3.2 * s.step);
            let rho1 = b.radius * viewer.pixels_at(b.centre) * (0.5 / error);
            if gb + 1 == (run.first + run.count) as usize
                && axis
                && !face
                && b.radius <= 0.025
                && rho1 > 2.
                && b.radius * viewer.pixels_at(b.centre) >= RIBBON
                && a.radius * viewer.pixels_at(a.centre) >= RIBBON
            {
                tip_len = if reverse {
                    -0.65 * b.radius
                } else {
                    shoot::length(a, b, bud, start)
                };
            }
            let end = if reverse {
                1.
            } else {
                1. - tip_len.abs() / a.centre.distance(b.centre).max(1e-9)
            };
            let amp = if fine && rho.min(rho1) * 2. * error >= RIBBON {
                shoot::strength(a, b, rho.min(rho1))
            } else {
                0.
            };
            let mut marks = socket
                .into_iter()
                .flat_map(|s| (-2..=8).map(move |j| s.at + j as f64 * 0.4 * s.step))
                .filter(|&t| {
                    let x = t * pieces as f64 / end;
                    t > 0. && t < end && (x - x.round()).abs() > 1e-4
                })
                .peekable();
            let ds = b.along - a.along;
            // A joint hidden in the bearer or drawn out into the bud has none.
            let joints = joints
                .filter(|_| rho.max(rho1) > 2.)
                .map(|all| shoot::Marked {
                    from: if start > 0. {
                        a.along + start * ds
                    } else {
                        all.from
                    },
                    to: if end < 1. { a.along + end * ds } else { all.to },
                    ..all
                });
            // Where two marks touch or overlap, a ring on or behind the last one
            // is left out.
            let mut last = start * pieces as f64 / end;
            let mut nodes = joints
                .map_or(Vec::new(), |joints| joints.marks(a, b, rho.max(rho1)))
                .into_iter()
                .filter(|&t| {
                    let x = t * pieces as f64 / end;
                    let stands =
                        t > 0. && t < end && x - last > 1e-4 && (x - x.round()).abs() > 1e-4;
                    last = if stands { x } else { last };
                    stands
                })
                .peekable();
            let mut j = 0;
            while j < pieces || marks.peek().is_some() || nodes.peek().is_some() {
                let grid = end * j as f64 / pieces as f64;
                let mark = marks.next_if(|&v| v < grid);
                let mark = mark.or_else(|| nodes.next_if(|&v| v < grid));
                let t = mark.unwrap_or_else(|| {
                    j += 1;
                    grid
                });
                let (p, slope) = if shoot && rho > 2. {
                    super::shoot::taper(a, b, sa, sb, t)
                } else {
                    (hermite(a, b, t), sa + (sb - sa) * t)
                };
                let mut r = ring(p, slope, None)?;
                shoot::shape(a, b, t, start, end, amp, &mut r);
                if r.form[0] > 0. {
                    // Bound the two and three lobe polar curvature, including the scar.
                    r.sides = sides_for(exact_sides(
                        p.radius * viewer.pixels_at(p.centre),
                        0.5 * error,
                        1.7,
                    ));
                }
                if t == 0. {
                    station(&mut r, ga);
                } else if let Some(joints) = joints.filter(|_| t > start) {
                    joints.raise(&mut r, resolved_at(&p));
                }
                if t > 0. && t <= start {
                    r.socket = socket;
                }
                rings.push(r);
            }
        }
        let g = first + kept[kept.len() - 1];
        let mut last = ring(self.points[g], slope(g), None)?;
        station(&mut last, g);
        rings.push(last);
        if tip_len != 0. {
            let p = self.points[g];
            let ga = first + kept[kept.len() - 2];
            super::shoot::crown(
                &mut rings,
                &self.points[ga],
                slope(ga),
                shoot
                    && self.points[ga].radius * viewer.pixels_at(self.points[ga].centre)
                        > 4. * error,
                p.radius * viewer.pixels_at(p.centre) * (0.5 / error),
                tip_len,
                reverse,
            );
        }
        Ok(Some(Plan {
            rings,
            first: run.first,
            trunk: run.trunk,
            grounded: run.independent_stem(),
            root: run.root,
            aerial: run.aerial,
            relief: self.carries_relief(run),
            open_under: 0.0,
            closed,
        }))
    }

    /// What the most any view could ask of this curve rests on, computed
    /// once a tree (fn-208, host decision 23): see `Demand::at`.
    pub fn demand(&self) -> Demand {
        let mut d = Demand::default();
        let links = self.shoot_links();
        for c in &self.clusters {
            d.clusters += 1;
            let link = links[c.run as usize];
            let run = &self.runs[c.run as usize];
            if link != 0 && c.first == run.first {
                d.shaped += 12;
            }
            if !run.root
                && c.first + c.count == run.first + run.count
                && self.points[(c.first + c.count - 1) as usize].radius <= 0.025
            {
                d.shaped += 31;
            }
            if self.runs[c.run as usize].section.is_some() {
                d.shaped += u64::from(c.count);
                continue;
            }
            let span = &self.points[c.first as usize..(c.first + c.count) as usize];
            // A retained stretch can cross a taper transition that most of
            // its children miss. Bound each possible ladder level once.
            let last = span.len() - 1;
            d.stretches += last as u64;
            if self.carries_relief(run) && c.largest_radius > 0.025 {
                d.relief += span[last].along - span[0].along;
            }
            if self.joints.high > 0. && !run.root && !run.trunk && span[last].radius < SMOOTH[1] {
                let long = span[last].along - span[0].along;
                let ends = [
                    c.first == run.first,
                    c.first + c.count == run.first + run.count,
                ];
                d.joints += self.joints.most(long, ends.map(u64::from).iter().sum());
            }
            let mut worst = 0.0_f64;
            for k in 0..LEVELS {
                let step = 1 << k;
                let mut sum = 0.0;
                for (i, chunk) in span[..last].chunks(step).enumerate() {
                    let (a, b) = (&chunk[0], &span[i * step + chunk.len()]);
                    let taper = if link != 0 || !run.root && !run.trunk {
                        6. * (a.radius - b.radius).abs()
                    } else {
                        0.
                    };
                    sum += sag(
                        a,
                        b,
                        self.run_outline(a, b, run, None) + taper + shoot::sag(a, b, 16.),
                        0.0,
                    )
                    .sqrt();
                }
                worst = worst.max(sum);
                if step >= last {
                    break;
                }
            }
            d.root_sag += worst;
        }
        d
    }

    // A local boss changes over roughly a radius. Resolve its curvature
    // at the same view error as the rest of the sweep (curve_walk).
    fn run_outline(
        &self,
        a: &CurvePoint,
        b: &CurvePoint,
        run: &super::super::CurveRun,
        viewer: Option<&Viewer>,
    ) -> f64 {
        let mut sag = self.outline(a, b, run.trunk, run.root);
        if self
            .fillet(run.first)
            .is_some_and(|f| f.overlaps(a.along, b.along))
        {
            sag += 2. * (b.along - a.along).powi(2) / a.radius.max(b.radius).max(0.025);
        }
        let r = a.radius.max(b.radius);
        let sites = super::super::CambialSite::on(&self.sites, run.first);
        if r > 0.035 && !sites.is_empty() {
            // Socket weathering measures normal differences. Increase sampling
            // on resolved folds, reserving the full weight for viewless demand.
            let detail = viewer.map_or(1., |v| {
                let pixels = v.pixels_along(a.centre, b.centre);
                crate::math::smoothstep(64., 420., r * pixels)
            });
            let local = sites.iter().any(|s| !s.strand());
            let curvature = if local {
                0.18 + 24. * r * r * detail
            } else {
                self.cambial_fluting
                    * super::super::super::fluting::cambial_weight_and_deriv(r, run.root).0
                    * (0.04 + 0.45 * detail)
            };
            sag += curvature * (b.along - a.along).powi(2) / r;
        }
        sag
    }

    /// Eight times the outline sag from twist, organic drift, and linear taper.
    /// Mirrored in curve_walk. For a smoothstep S over width w ending at h,
    /// |S'| ≤ 1.5/w and |(rS)''| ≤ 6h/w².
    fn outline(&self, a: &CurvePoint, b: &CurvePoint, trunk: bool, root: bool) -> f64 {
        use super::super::super::fluting;
        use crate::math::smoothstep;
        let (twist, _) = self.twisting();
        let (c_max, f_max) = fluting::component_depths(self.cambial_fluting, self.furrow_depth);
        let (lo, hi) = (a.radius.min(b.radius), a.radius.max(b.radius));
        let c_eff = if c_max > 0.0 {
            c_max * fluting::cambial_weight(hi, root)
        } else {
            0.0
        };
        let f_eff = if f_max > 0.0 {
            f_max * fluting::furrow_weight(hi)
        } else {
            0.0
        };
        let depth_eff = c_eff + f_eff;
        let phase = twist * (b.along - a.along).abs() * depth_eff.sqrt();
        let dr = hi - lo;
        let mut sag = hi * phase * phase;
        let c_span = fluting::CAMBIAL_R_HI - fluting::CAMBIAL_R_LO;
        let f_span = fluting::FURROW_R_HI - fluting::FURROW_R_LO;
        let c_fade = c_max > 0.0
            && hi > if root { 0.10 } else { fluting::CAMBIAL_R_LO }
            && lo < fluting::CAMBIAL_R_HI;
        let f_fade = f_max > 0.0 && hi > fluting::FURROW_R_LO && lo < fluting::FURROW_R_HI;
        if c_fade {
            sag += 6.0 * fluting::CAMBIAL_R_HI * c_max * (dr / c_span).powi(2);
        }
        if f_fade {
            sag += 6.0 * fluting::FURROW_R_HI * f_max * (dr / f_span).powi(2);
        }
        if hi > 0.01 && lo < 0.075 {
            // Narrow axis r/sqrt(1+L): bound half of |(rL)''| plus
            // 3r L'²/4, and the cross term with any active fading crest.
            let load = 0.36 * smoothstep(0.0, 0.04, self.furrow_depth);
            let slope = 1.5 * (0.20 / 0.061 + load / 0.03);
            let bend = 3.0 * (0.20 * 0.075 / (0.061 * 0.061) + load * 0.04 / (0.03 * 0.03));
            let r = hi.min(0.075);
            let oval = (1.0 + depth_eff) * (bend + 0.75 * r * slope * slope);
            let mut cross = 0.0;
            if c_fade {
                cross += r * slope * 1.5 * c_max / c_span;
            }
            if f_fade {
                cross += r * slope * 1.5 * f_max / f_span;
            }
            sag += (oval + cross) * dr * dr;
        }
        if trunk && !self.collars.is_empty() {
            sag += buttress::vertical_sag_8x(&self.collars, a.centre.y, b.centre.y);
        }
        sag
    }

    /// The most a fluted ring stands out past its radius, as a factor of it.
    pub fn lobe(&self) -> f64 {
        1.0 + super::super::super::fluting::max_flute_depth(self.cambial_fluting, self.furrow_depth)
    }

    /// How fast the radius changes along the curve at point `g` of a run of
    /// `count` points from `first`: from its neighbours on the run, so every
    /// cluster that draws the point reads the same slope.
    pub(in crate::pipeline::surface::curve) fn slope(
        &self,
        g: usize,
        first: u32,
        count: u32,
    ) -> f64 {
        let (lo, hi) = (first as usize, (first + count - 1) as usize);
        let (a, b) = (
            &self.points[g.saturating_sub(1).max(lo)],
            &self.points[(g + 1).min(hi)],
        );
        let run = b.along - a.along;
        if run.abs() < 1e-12 {
            0.0
        } else {
            (b.radius - a.radius) / run
        }
    }
}

/// Whether any of cluster `c` stands inside the view's frustum.
fn visible(c: &CurveCluster, viewer: &Viewer) -> bool {
    in_view(c.centre, c.reach, viewer)
}

/// How much coarser wood within `reach` of `centre` is cut: eight times where
/// none of it stands in the view, which a cluster at the view's edge or
/// beside the eye has much of.
fn unseen(centre: Vec3, reach: f64, viewer: &Viewer) -> f64 {
    if in_view(centre, reach, viewer) {
        1.0
    } else {
        8.0
    }
}

/// Whether anything within `reach` of `centre` stands inside the frustum.
fn in_view(centre: Vec3, reach: f64, viewer: &Viewer) -> bool {
    viewer.planes.is_none_or(|planes| {
        planes
            .iter()
            .all(|p| p[0] * centre.x + p[1] * centre.y + p[2] * centre.z + p[3] >= -reach)
    })
}

/// Pixels a metre spans at the cluster's nearest depth.
fn nearest(c: &CurveCluster, viewer: &Viewer) -> f64 {
    if viewer.orthographic {
        return viewer.pixels_per_metre;
    }
    let depth = (c.centre - viewer.eye).dot(viewer.forward) - c.reach;
    viewer.pixels_per_metre / depth.max(viewer.near)
}

/// The cluster's points kept, as indices from its first: every `2^k`-th and
/// its last, at the coarsest level `k` whose error stands within `error`
/// pixels at its nearest depth.
fn kept_indices(
    c: &CurveCluster,
    viewer: &Viewer,
    error: f64,
    resolved: bool,
) -> Result<Vec<usize>> {
    let pixels = nearest(c, viewer);
    let level = (0..LEVELS)
        .rev()
        .find(|&k| !resolved && f64::from(c.errors[k]) * pixels <= error)
        .unwrap_or(0);
    let last = c.count as usize - 1;
    let step = 1usize << level;
    let count = if last == 0 { 1 } else { (last - 1) / step + 2 };
    let mut kept = Vec::new();
    super::reserve_exact(&mut kept, count, "coarse wood rings")?;
    kept.extend((0..last).step_by(step));
    kept.push(last);
    Ok(kept)
}

/// Exact unrounded polygon sides required to stay within `error` pixels.
fn exact_sides(rho: f64, error: f64, bend: f64) -> f64 {
    let mut exact = if rho <= error {
        3.0
    } else {
        std::f64::consts::PI / (1.0 - error / rho).acos_fixed()
    };
    if bend > 1.0 {
        exact = exact.max(std::f64::consts::TAU * (rho * bend / (8.0 * error)).sqrt());
    }
    exact
}

fn sides_for(exact: f64) -> u32 {
    let mut n = 3;
    while f64::from(n) < exact && n < MOST_SIDES {
        n *= 2;
    }
    n
}

/// The fewest sides, three times a power of two, whose polygon stands within
/// `error` pixels of a circle `rho` pixels in radius:
/// `ceil(π / acos(1 − error / ρ))`, rounded up (host decisions 2 and 14).
/// A lobed outline, which bends `bend` times more, also needs
/// `2π / √(8·error / (ρ·bend))`.
#[cfg(test)]
pub(super) fn sides(rho: f64, error: f64, bend: f64) -> u32 {
    sides_for(exact_sides(rho, error, bend))
}

/// Exact stretch pieces required so chords stand within `error` pixels of the
/// curve, the most of three bounds:
/// - a stretch of length `L` turning through `θ` sags `Lθ/8` off its chord,
///   `Lθ/(8m²)` cut in `m`;
/// - a cubic sags at most `max|B''|/(8m²)`, `B''` six times its control
///   points' second differences at either end, which holds where the end
///   tangents are parallel but the curve is not straight;
/// - the changing outline adds its own sag to the larger bound.
fn exact_pieces(
    a: &CurvePoint,
    b: &CurvePoint,
    viewer: &Viewer,
    error: f64,
    outline: f64,
    depth: f64,
) -> f64 {
    let pixels = viewer.pixels_along(a.centre, b.centre);
    let count = |inset| {
        (sag(a, b, outline, inset) * pixels / (8.0 * error))
            .sqrt()
            .ceil()
    };
    let m = count(0.0);
    // Recover some of the extra cost of fluted rings. The cubic interpolation
    // remainder on [u,v] is (t-u)(t-v) B''((u+t+v)/3)/2. Thus the second
    // derivative only needs bounding in [1/(3m),1-1/(3m)] or wider. Fewer
    // pieces only narrow that interval. Ease this saving in with flute depth.
    if m > 1.0 && depth > 0.0 {
        count(crate::math::smoothstep(0.0, 0.015, depth) / (3.0 * m))
    } else {
        m
    }
}

#[cfg(test)]
fn pieces(a: &CurvePoint, b: &CurvePoint, viewer: &Viewer, error: f64, outline: f64) -> usize {
    (exact_pieces(a, b, viewer, error, outline, 0.0) as usize).clamp(1, MOST_PIECES)
}

/// What `pieces` cuts against, in metres: the stretch's sag uncut, times 8.
fn sag(a: &CurvePoint, b: &CurvePoint, outline: f64, inset: f64) -> f64 {
    let (ta, tb) = (tangent(a), tangent(b));
    let turn = ta.dot(tb).clamp(-1.0, 1.0).acos_fixed();
    let length = b.centre.distance(a.centre);
    // The control points' second differences, from the chord so that a
    // straight stretch reads zero without cancelling world coordinates.
    let chord = b.centre - a.centre;
    // B''(1)/6 - B''(0)/6 shifts the two signed extrema equally.
    let chord = chord + ((ta + tb) * length - chord * 2.0) * inset;
    let bent = (chord - (ta * 2.0 + tb) * (length / 3.0))
        .length()
        .max((chord - (ta + tb * 2.0) * (length / 3.0)).length());
    (length * turn).max(6.0 * bent) + outline
}

/// The sums a curve's most demanding view is bounded by (`Curve::demand`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Demand {
    pub clusters: u64,
    /// Fixed allowance for shaped runs, socket records and tip bands.
    pub shaped: u64,
    /// Adjacent stretches and the sum of each cluster’s largest sum of
    /// square roots of sag over its ring levels.
    pub stretches: u64,
    pub root_sag: f64,
    /// Metres of tube whose mesh may carry the bark's relief.
    pub relief: f64,
    /// The joints of its shoots.
    pub joints: u64,
}

impl Demand {
    /// The most a view could ask that sees none of the curve nearer than
    /// `pixels` a metre, within `error` pixels: rings, vertices, tube
    /// indices and ribbon indices. Bound all retained levels, stretches cut as
    /// `pieces` would at `pixels` (`ceil(√x) ≤ √x + 1`, so the roots' sum
    /// bounds them all), every ring a tube of `MOST_SIDES` capped at both
    /// ends.
    pub fn at(&self, pixels: f64, error: f64) -> [u64; 4] {
        let k = (pixels.max(0.0) / (8.0 * 0.5 * error)).sqrt();
        let cut = (self.root_sag * k).ceil() as u64 + self.stretches;
        let cut = cut.min(self.stretches * MOST_PIECES as u64);
        // A relief's rings stand 1.5 spacings apart, and rounding up to a
        // doubling cuts them twice as many at most.
        let spacing = 4.0 * error.max(1.0) / pixels.clamp(1e-9, RELIEF_PIXELS);
        let relief = (2.0 * self.relief / (1.5 * spacing)).ceil() as u64;
        let relief = relief.min(self.stretches * MOST_PIECES as u64);
        // A joint shows once its shoot is resolved.
        let rho = SMOOTH[1] * pixels * (0.5 / error);
        let marks = if rho > 2.0 { shoot::rings(rho) } else { 0 };
        let joints = self.joints * marks;
        let rings = self.shaped + cut + self.clusters + relief + joints;
        let sides = u64::from(if relief > 0 { RELIEF_SIDES } else { MOST_SIDES });
        // A ring writes its polygon, three ribbon vertices and two cap
        // centres; a strip to the last ring and two cap fans, 12 sides of
        // tube indices; a ribbon quad, 12.
        [rings, rings * (sides + 5), rings * 12 * sides, rings * 12]
    }
}

/// The steps that cut `length` to `spacing`: doubling from `least`, so a
/// nearer view adds vertices and moves none.
fn relief_steps(length: f64, spacing: f64, least: u32, most: u32) -> u32 {
    let doublings = (length / (spacing * f64::from(least)))
        .max(1.0)
        .log2()
        .ceil();
    ((f64::from(least) * doublings.exp2()) as u32).min(most)
}

pub(super) fn tangent(p: &CurvePoint) -> Vec3 {
    p.normal.cross(p.binormal)
}

/// The point a share `t` along the Hermite curve from `a` to `b`: its
/// centre and tangent on the curve, its radius and distance along between
/// theirs, and its frame turned onto the tangent from theirs.
pub(in crate::pipeline::surface::curve) fn hermite(
    a: &CurvePoint,
    b: &CurvePoint,
    t: f64,
) -> CurvePoint {
    if t == 0.0 {
        return *a;
    }
    let length = b.centre.distance(a.centre);
    let (ta, tb) = (tangent(a) * length, tangent(b) * length);
    let (t2, t3) = (t * t, t * t * t);
    let centre = a.centre * (2.0 * t3 - 3.0 * t2 + 1.0)
        + ta * (t3 - 2.0 * t2 + t)
        + b.centre * (3.0 * t2 - 2.0 * t3)
        + tb * (t3 - t2);
    let along = a.centre * (6.0 * t2 - 6.0 * t)
        + ta * (3.0 * t2 - 4.0 * t + 1.0)
        + b.centre * (6.0 * t - 6.0 * t2)
        + tb * (3.0 * t2 - 2.0 * t);
    let tangent = along.normalized();
    let mixed = a.normal.lerp(b.normal, t);
    let normal = (mixed - tangent * mixed.dot(tangent)).normalized();
    CurvePoint {
        centre,
        radius: a.radius + (b.radius - a.radius) * t,
        along: a.along + (b.along - a.along) * t,
        normal,
        binormal: tangent.cross(normal),
        sky_visibility: a.sky_visibility + (b.sky_visibility - a.sky_visibility) * (t as f32),
    }
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
