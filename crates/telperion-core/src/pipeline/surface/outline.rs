//! How a tree is drawn at a few places along its limbs, read from the samples
//! its runs are swept over.
use super::{rings, samples, shoulders, Sample, SurfaceExtra, SurfaceParams};
use crate::math::Vec3;
use crate::tree::{CutPlace, SawPlane, Tree};
use crate::Result;

/// The middle and the radius `tree` is drawn with at each of `places`. Only the
/// runs they lie on are sampled.
pub(crate) fn outline(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    places: &[CutPlace],
) -> Result<Vec<(Vec3, f64)>> {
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
        let at = crossing(&line, &place.plane, at).unwrap_or(at);
        let above = line.partition_point(|s| s.d < at).clamp(1, line.len() - 1);
        let [a, b] = [&line[above - 1], &line[above]];
        let share = ((at - a.d) / (b.d - a.d).max(1e-12)).clamp(0.0, 1.0);
        (a.p.lerp(b.p, share), a.r + (b.r - a.r) * share)
    };
    Ok(places.iter().map(read).collect())
}

/// Where the line drawn through `line` goes through `plane` nearest to `at`. A
/// limb is not drawn just where its wood is, so its wood meets the plane at
/// another length.
fn crossing(line: &[Sample], plane: &SawPlane, at: f64) -> Option<f64> {
    let over = |s: &Sample| s.p.dot(plane.normal) - plane.offset;
    let through = line.windows(2).filter_map(|pair| {
        let [a, b] = [over(&pair[0]), over(&pair[1])];
        ((a <= 0.0) != (b <= 0.0)).then(|| pair[0].d + (pair[1].d - pair[0].d) * a / (a - b))
    });
    through.min_by(|a, b| (a - at).abs().total_cmp(&(b - at).abs()))
}
