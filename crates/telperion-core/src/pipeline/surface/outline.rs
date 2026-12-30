//! How a tree is drawn at a few places along its limbs, read from the samples
//! its runs are swept over.
use super::curve::HAIR;
use super::{rings, samples, shoulders, Sample, SurfaceExtra, SurfaceParams};
use crate::math::sort_by;
use crate::pipeline::{grow::Solid, SLIVER_M};
use crate::tree::{CutPlace, SawPlane, Seen, Tree};
use crate::Result;

/// How `tree` is drawn at each of `places`, where `region` cuts it. Only the runs they lie on are sampled.
pub(crate) fn outline(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    (region, places): (&Solid, &[CutPlace]),
) -> Result<Vec<Seen>> {
    if places.is_empty() {
        return Ok(Vec::new());
    }
    let paths = shoulders::paths_with(tree, true)?;
    let distance = rings::distances(tree)?;
    let mut line = Vec::new();
    let read = |place: &CutPlace| {
        let node = place.node as usize;
        let run = &paths.runs[paths.node_to_path[node]];
        samples::sample_path(
            tree, height, params, extra, &paths, run, &distance, &mut line,
        );
        let from = tree.nodes[node]
            .parent
            .map_or(0.0, |p| distance[p as usize]);
        let at = from + (distance[node] - from) * place.share;
        let into = entry(&line, region, at);
        let plane = into.map(|(_, plane)| plane);
        let at = into
            .map(|(at, _)| at)
            .or_else(|| crossing(&line, place, at))
            .unwrap_or(at);
        let above = line.partition_point(|s| s.d < at).clamp(1, line.len() - 1);
        let [a, b] = [&line[above - 1], &line[above]];
        let share = ((at - a.d) / (b.d - a.d).max(1e-12)).clamp(0.0, 1.0);
        Seen {
            middle: a.p.lerp(b.p, share),
            radius: a.r + (b.r - a.r) * share,
            plane,
        }
    };
    Ok(places.iter().map(read).collect())
}

/// A place no farther past a joint, in metres, is on the joint: that much is
/// rounding. It belongs to the wood below.
const ROUNDED_M: f64 = 1e-9;

/// Where each limb that goes through one of `near` first enters `region`, by the
/// rule the standing tree is parted by (`Curve::parting`): the node it is on the
/// way to there, and the share of the way from the node before. A side limb is
/// drawn from a foot within its bearer, which may lie before that node.
pub(crate) fn entered(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    (region, near): (&Solid, &[u32]),
) -> Result<Vec<(u32, f64)>> {
    let paths = shoulders::paths_with(tree, true)?;
    let distance = rings::distances(tree)?;
    let run_of = |&n: &u32| paths.node_to_path[n as usize];
    let mut runs: Vec<_> = near.iter().map(run_of).collect();
    sort_by(&mut runs, usize::cmp);
    runs.dedup();
    let (mut line, mut bearer) = (Vec::new(), Vec::new());
    let mut first = |run: usize| {
        let run = &paths.runs[run];
        samples::sample_path(
            tree, height, params, extra, &paths, run, &distance, &mut line,
        );
        let nodes = &paths.nodes[run.start..run.end];
        // A cane on ground of its own is borne by none, as in the drawn curve.
        let borne = run.parent != usize::MAX && !tree.grounded_cane(nodes[1]);
        // How wide the bearer is drawn there, as the standing tree has it.
        let within = || {
            let on = &paths.runs[run.parent];
            samples::sample_path(
                tree,
                height,
                params,
                extra,
                &paths,
                on,
                &distance,
                &mut bearer,
            );
            let at = bearer.partition_point(|s| s.d < line[0].d);
            bearer[at.min(bearer.len() - 1)].r
        };
        let at = first_entry(&line, region, borne.then_some(within))?;
        let k = (1..nodes.len()).find(|&k| distance[nodes[k]] + ROUNDED_M >= at)?;
        let [below, on] = [nodes[k - 1], nodes[k]];
        let (mut from, mut longer) = (distance[below], 1.0);
        if k == 1 && !run.trunk {
            let end = tree.nodes[on].position;
            let way = end.distance(tree.nodes[below].position).max(SLIVER_M);
            (from, longer) = (line[0].d, end.distance(line[0].p) / way);
        }
        let left = (distance[on] - at) / (distance[on] - from).max(SLIVER_M);
        Some((on as u32, 1.0 - left * longer))
    };
    Ok(runs.into_iter().filter_map(&mut first).collect())
}

/// How far along `line` first goes into `region`, but for a cut that already
/// ended it. A limb whose foot is hidden `within` metres of another's middle may
/// have it in there and stay.
fn first_entry(
    line: &[Sample],
    region: &Solid,
    within: Option<impl FnOnce() -> f64>,
) -> Option<f64> {
    let (first, end) = (line.first()?, line.last()?.d);
    let foot = first.d + HAIR;
    let past = |reach| region.past_foot(line.iter().map(|s| (s.p, s.d)), reach);
    let out = match within {
        // Few feet lie in the cut at all.
        Some(within) if past(f64::INFINITY) > first.d => past(within()),
        _ => first.d,
    };
    let into = line.windows(2).find_map(|pair| {
        let [a, b] = [&pair[0], &pair[1]];
        if a.d < out {
            return None;
        }
        let (share, _) = region.entered(a.p, b.p)?;
        (b.d > foot).then(|| (a.d + (b.d - a.d) * share).max(foot))
    });
    into.filter(|at| end - at >= SLIVER_M)
}

/// Where the line drawn through `line` enters `region`, nearest to `at`, and by
/// which face: the rule the standing tree is parted by. A limb is not drawn
/// just where its wood is, so its wood enters at another length.
fn entry(line: &[Sample], region: &Solid, at: f64) -> Option<(f64, SawPlane)> {
    let into = line.windows(2).filter_map(|pair| {
        let [a, b] = [&pair[0], &pair[1]];
        let (share, plane) = region.entered(a.p, b.p)?;
        // A line that is inside already enters nowhere.
        (share > 0.0).then_some((a.d + (b.d - a.d) * share, plane))
    });
    into.min_by(|a, b| (a.0 - at).abs().total_cmp(&(b.0 - at).abs()))
}

/// Where a line that misses the region goes through the face its wood ends on,
/// nearest to `at`: a limb that only grazes the cut.
fn crossing(line: &[Sample], place: &CutPlace, at: f64) -> Option<f64> {
    let over = |s: &Sample| (s.p - place.wood).dot(place.normal);
    let through = line.windows(2).filter_map(|pair| {
        let [a, b] = [over(&pair[0]), over(&pair[1])];
        ((a <= 0.0) != (b <= 0.0)).then(|| pair[0].d + (pair[1].d - pair[0].d) * a / (a - b))
    });
    through.min_by(|a, b| (a - at).abs().total_cmp(&(b - at).abs()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Vec3;

    fn line(points: &[[f64; 2]]) -> Vec<Sample> {
        let ring = |(d, &[x, y]): (usize, &[f64; 2])| Sample {
            p: Vec3::new(x, y, 0.0),
            r: 0.01,
            d: d as f64,
            sky_vis: 1.0,
        };
        points.iter().enumerate().map(ring).collect()
    }

    /// The region where each of `inward` is over nothing.
    fn beyond(inward: &[[f64; 3]]) -> Solid {
        let faces: Vec<_> = inward.iter().map(|n| ([0.0; 3], n.map(|v| -v))).collect();
        Solid::from_world([0.0; 3], 0.0, &faces)
    }

    #[test]
    fn a_line_past_a_corner_enters_by_the_face_it_meets_last() {
        let corner = beyond(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
        let line = line(&[[-0.1, -0.09], [0.1, 0.11]]);
        let (at, plane) = entry(&line, &corner, 0.4).unwrap();
        assert_eq!(plane.normal, Vec3::new(1.0, 0.0, 0.0));
        assert!((at - 0.5).abs() < 1e-9, "{at}");
    }

    #[test]
    fn a_line_past_the_region_ends_on_the_face_its_wood_does() {
        let corner = beyond(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
        let line = line(&[[-0.3, -0.1], [-0.1, 0.1]]);
        assert!(entry(&line, &corner, 0.4).is_none());
        let place = CutPlace {
            node: 1,
            share: 0.4,
            wood: Vec3::ZERO,
            normal: Vec3::new(0.0, 1.0, 0.0),
        };
        assert!((crossing(&line, &place, 0.4).unwrap() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn a_line_that_touches_the_saw_and_falls_back_ends_where_it_touched() {
        let over = beyond(&[[0.0, 1.0, 0.0]]);
        let line = line(&[[0.0, -0.1], [0.0, 0.0], [0.1, -0.1], [0.3, 0.1]]);
        let met = |at| entry(&line, &over, at).unwrap().0;
        assert_eq!(met(0.9), 1.0);
        assert_eq!(met(2.4), 2.5);
    }
}
