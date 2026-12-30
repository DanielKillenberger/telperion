//! The standing trees' wood, tessellated again only when the eye has moved
//! enough to show it.
//!
//! What the tessellation makes depends on where the eye is, by how far the
//! wood is from it, and on where it looks only by what is left out of view.
//! So the trees stand in groups, each with an output of its own that keeps
//! wood a little past the view it was made for, and a group is made again
//! once the eye has turned and moved as far as that reaches. One group a
//! picture is made again before it must, the one furthest behind, which
//! spreads the work of a turning eye and brings every group up to date a few
//! pictures after it stops.
use telperion_core::{math::Vec3, surface::Bounds};

use super::{
    output::{WoodOutput, WoodView},
    pack::{CurvePage, CurveSpan},
    pipeline::CurvePipelines,
};
use crate::{
    device::{Gpu, Result},
    forest::gpu_table::ForestGpuTable,
    pass::aspect_of,
    select::frame::planes,
    Camera,
};

pub(super) const GROUPS: usize = 8;
/// A smaller forest's wood is made for every picture, in one draw a page.
pub(super) const LEAST_TREES: usize = 128;
/// How far past the view a group's wood is kept, a share of its distance: a
/// turn of seven degrees.
const SLACK: f64 = 0.12;
/// A tree nearer than this does not stand: a step shows in its wood. The
/// slack is kept as if from here (`view_slack` in `forest_curve.wgsl`).
pub(super) const NEAR_M: f64 = 8.0;

struct Group {
    out: WoodOutput,
    /// The camera the output was made for, and the slack it was given.
    held: Option<(Camera, f64)>,
}

#[derive(Default)]
pub(super) struct Standing {
    groups: Vec<Group>,
}

/// The group a tree stands in, mixed so that no order of planting puts one
/// side of the forest in one group: each keeps room for the most it ever
/// showed, and those add up.
fn group_of(tree: u32) -> usize {
    (tree.wrapping_mul(0x9e37_79b1) >> 16) as usize % GROUPS
}

/// How much of its slack a group made for `held` has used once the eye is at
/// `now`; its nearest wood stands `nearest` metres from the held eye.
fn used(held: &Camera, now: &Camera, nearest: f64) -> f64 {
    let lens = |c: &Camera| (c.field_of_view, c.near, c.far);
    if lens(held) != lens(now) {
        return f64::INFINITY;
    }
    now.turned_from(held) + (now.position - held.position).length() / nearest.max(NEAR_M)
}

/// The slack each group is made again with, `None` where it stands as it is.
/// A picture that must make every group gives slack to one alone, so it costs
/// what making the whole wood for one view does.
fn renewals(groups: &[(f64, f64)], woodland: bool) -> Vec<Option<f64>> {
    let furthest = (0..groups.len()).max_by(|&a, &b| groups[a].0.total_cmp(&groups[b].0));
    let all = groups.iter().all(|&(used, slack)| used > slack);
    // The woodland carries more wood than the eye can see. Keep a
    // narrower margin and reuse a group through very small changes
    // of viewpoint. A group past its margin is always made at once.
    let margin = if woodland { 0.07 } else { SLACK };
    let step = if woodland { 0.024 } else { 0. };
    let renew = |(i, &(used, slack)): (usize, &(f64, f64))| {
        let next = Some(i) == furthest && used > step;
        (next || used > slack).then_some(if all && !next { 0.0 } else { margin })
    };
    groups.iter().enumerate().map(renew).collect()
}

impl Standing {
    pub(super) fn outputs(&self) -> impl Iterator<Item = &WoodOutput> {
        self.groups.iter().map(|group| &group.out)
    }

    pub(super) fn outputs_mut(&mut self) -> impl Iterator<Item = &mut WoodOutput> {
        self.groups.iter_mut().map(|group| &mut group.out)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare(
        &mut self,
        gpu: &Gpu,
        pipelines: &mut CurvePipelines,
        limit: u64,
        pages: &[CurvePage],
        gpu_table: &ForestGpuTable,
        trees: &[(CurveSpan, Bounds)],
        view: &WoodView<'_>,
    ) -> Result<()> {
        self.groups.resize_with(GROUPS, || Group {
            out: {
                let mut out = WoodOutput::new(gpu);
                // The near output also serves the tight shadow as a
                // conventional mesh. Only standing groups use strip ends.
                out.shared.packed = true;
                out
            },
            held: None,
        });
        let mut members: [Vec<(CurveSpan, Bounds)>; GROUPS] = Default::default();
        for &(span, bounds) in trees {
            members[group_of(span.tree_id)].push((span, bounds));
        }
        let standing: Vec<_> = (self.groups.iter().zip(&members))
            .map(|(group, trees)| {
                let Some((held, slack)) = &group.held else {
                    return (f64::INFINITY, 0.0);
                };
                let apart = trees.iter().map(|&(_, bounds)| apart(bounds, held));
                let nearest = apart.fold(f64::INFINITY, f64::min);
                (used(held, view.camera, nearest), *slack)
            })
            .collect();
        for ((group, trees), renewed) in (self.groups.iter_mut())
            .zip(&members)
            .zip(renewals(&standing, gpu_table.woodland))
        {
            if let Some(slack) = renewed {
                group.held = Some((*view.camera, slack));
            }
            let (camera, slack) = group.held.as_ref().expect("a group not made is renewed");
            let sides = planes(&camera.view_projection(aspect_of(view.viewport)));
            let mut seen: Vec<_> = trees
                .iter()
                .filter(|&&(_, bounds)| in_view(bounds, camera, &sides, *slack))
                .map(|&(span, bounds)| (span, false, reach(bounds, camera).0))
                .collect();
            seen.sort_by(|a, b| a.2.total_cmp(&b.2));
            let view = WoodView {
                camera,
                slack: *slack as f32,
                ..*view
            };
            group.out.prepare(
                gpu,
                pipelines,
                limit,
                pages,
                gpu_table,
                &seen,
                &[],
                &[],
                0,
                &view,
            )?;
        }
        Ok(())
    }
}

/// How far the eye is from a tree's nearest wood, at the least.
pub(super) fn apart(bounds: Bounds, camera: &Camera) -> f64 {
    let (eye, Bounds { min, max }) = (camera.position, bounds);
    let nearest = Vec3::new(
        eye.x.clamp(min.x, max.x),
        eye.y.clamp(min.y, max.y),
        eye.z.clamp(min.z, max.z),
    );
    (nearest - eye).length()
}

/// A tree's distance from the eye, and its radius.
fn reach(bounds: Bounds, camera: &Camera) -> (f64, f64) {
    let centre = (bounds.min + bounds.max) * 0.5;
    let radius = ((bounds.max - bounds.min) * 0.5).length();
    ((centre - camera.position).length(), radius)
}

/// Whether a tree stands in view, or no further past it than `slack` keeps.
fn in_view(bounds: Bounds, camera: &Camera, sides: &[[f32; 4]; 6], slack: f64) -> bool {
    let centre = (bounds.min + bounds.max) * 0.5;
    let (distance, radius) = reach(bounds, camera);
    let past = radius + slack * (distance + NEAR_M);
    sides.iter().all(|side| {
        let [x, y, z, d] = side.map(f64::from);
        x * centre.x + y * centre.y + z * centre.z + d >= -past
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eye(yaw_degrees: f64, z: f64) -> Camera {
        let (sin, cos) = yaw_degrees.to_radians().sin_cos();
        let position = Vec3::new(0.0, 1.7, z);
        Camera {
            position,
            target: position + Vec3::new(sin, 0.0, -cos) * 40.0,
            field_of_view: 50.0,
            near: 0.1,
            far: 500.0,
        }
    }

    /// Walks `poses` and gives how many groups each picture makes.
    fn made(poses: impl Iterator<Item = Camera>) -> Vec<usize> {
        let mut held: [Option<(Camera, f64)>; GROUPS] = [None; GROUPS];
        poses
            .map(|now| {
                let standing: Vec<_> = held
                    .iter()
                    .map(|h| h.map_or((f64::INFINITY, 0.0), |(c, s)| (used(&c, &now, 20.0), s)))
                    .collect();
                let renewed = renewals(&standing, false);
                for (h, slack) in held.iter_mut().zip(&renewed) {
                    if let Some(slack) = slack {
                        *h = Some((now, *slack));
                    }
                    let (c, slack) = h.expect("every group is made");
                    assert!(
                        used(&c, &now, 20.0) <= slack,
                        "a group shows past its slack"
                    );
                }
                renewed.iter().flatten().count()
            })
            .collect()
    }

    #[test]
    fn woodland_reuses_small_steps_but_not_exhausted_margins() {
        assert!(renewals(&[(0.01, 0.07); GROUPS], true)
            .iter()
            .all(Option::is_none));
        let renew = renewals(&[(0.01, 0.), (0.04, 0.07), (0.08, 0.07)], true);
        assert_eq!(renew, [Some(0.07), None, Some(0.07)]);
    }

    #[test]
    fn a_turn_makes_a_share_of_the_wood_a_picture_and_a_standing_eye_none() {
        // 60 degrees a second at 60 pictures a second, then a stop.
        let turn = (0..90).map(|i| eye(f64::from(i.min(60)), 0.0));
        let made = made(turn);
        assert_eq!(made[0], GROUPS);
        let (turning, stopped) = (&made[10..60], &made[60 + GROUPS..]);
        assert!(turning.iter().all(|&n| n < GROUPS));
        assert!(turning.iter().sum::<usize>() <= 2 * turning.len());
        assert!(stopped.iter().all(|&n| n == 0), "{stopped:?}");
        // A walk of 1.5 m a second needs no more than the one group.
        let walk = made_walking();
        assert!(walk[2 * GROUPS..].iter().all(|&n| n == 1), "{walk:?}");
    }

    #[test]
    fn a_forest_planted_side_by_side_in_turn_gives_every_group_a_share_of_each_side() {
        const SHARE: usize = 16;
        for side in 0..GROUPS {
            let mut stands = [0; GROUPS];
            for ring in 0..SHARE * GROUPS {
                stands[group_of((ring * GROUPS + side) as u32)] += 1;
            }
            let most = stands.into_iter().max();
            assert!(most <= Some(SHARE * 3 / 2), "side {side}: {stands:?}");
        }
    }

    fn made_walking() -> Vec<usize> {
        made((0..120).map(|i| eye(0.0, -0.025 * f64::from(i))))
    }

    #[test]
    fn slack_holds_everything_a_turn_and_a_step_bring_into_view() {
        let (held, now) = (eye(0.0, 0.0), eye(5.0, -0.2));
        let slack = used(&held, &now, NEAR_M);
        assert!(slack < SLACK);
        let sides = |c: &Camera| planes(&c.view_projection(1.6));
        let (was, is) = (sides(&held), sides(&now));
        let mut entered = 0;
        for i in -60..=60 {
            for k in -60..=60 {
                let at = Vec3::new(f64::from(i), 2.0, f64::from(k));
                let point = Bounds { min: at, max: at };
                if in_view(point, &now, &is, 0.0) {
                    assert!(in_view(point, &held, &was, slack), "{at:?} is missing");
                    entered += usize::from(!in_view(point, &held, &was, 0.0));
                }
            }
        }
        assert!(entered > 100);
    }
}
