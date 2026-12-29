//! Where a branch's joint is drawn. The bearer's centreline is moved from
//! where it grew, by its relief or by smoothing, and the branch stands on the
//! bearer as drawn.
use super::{
    paths::Run,
    samples::{self, relief, Standing},
    stool,
};
use crate::math::Vec3;

impl Standing<'_> {
    /// How far from where it grew the joint `run` leaves from is drawn.
    pub(super) fn shift(self, run: &Run) -> Vec3 {
        if run.trunk {
            Vec3::ZERO
        } else {
            let shifts = self.paths.shifts.get_or_init(|| self.shifts());
            shifts[self.paths.runs.partition_point(|r| r.start < run.start)]
        }
    }

    /// The same of every run. Stout wood's sharp bends are spread, so only a
    /// sampled bearer tells where its joints are drawn. Paths are parent-first
    /// and the branches of one stand together, so each bearer is sampled once,
    /// after it has been placed itself.
    fn shifts(self) -> Vec<Vec3> {
        let runs = &self.paths.runs;
        let mut shifts = Vec::with_capacity(runs.len());
        let mut samples = Vec::new();
        for group in runs.chunk_by(|a, b| a.parent == b.parent) {
            let parent = group[0].parent;
            // A cut's end is drawn where the whole limb was, and the rings
            // before it come along. Smoothing leaves both ends where they are.
            let ends = |on: &Run| samples::drawn_end(self.tree, self.nodes(on)).is_some();
            let cut = runs.get(parent).is_some_and(ends);
            let along = |run: &Run| {
                !run.trunk
                    && run.socket > runs[parent].start
                    && (cut || run.socket + 1 < runs[parent].end)
            };
            let smooth = group.iter().any(along) && (cut || self.smooths(&runs[parent]));
            if smooth {
                self.sample(&runs[parent], shifts[parent], &mut samples);
                samples::end_as_drawn(
                    self.tree,
                    self.params,
                    self.nodes(&runs[parent]),
                    &mut samples,
                );
            }
            shifts.extend(group.iter().map(|run| {
                if run.trunk {
                    return Vec3::ZERO;
                }
                let bearer = self.nodes(&runs[parent]);
                let k = run.socket - runs[parent].start;
                if smooth && along(run) {
                    let ring = k + samples.len() - bearer.len();
                    samples[ring].p - self.tree.nodes[bearer[k]].position
                } else {
                    self.solved(run)
                }
            }));
        }
        shifts
    }

    /// Whether a run is thick enough anywhere for its centreline to be
    /// smoothed.
    fn smooths(self, run: &Run) -> bool {
        let nodes = self.nodes(run);
        let rings = nodes.len() + usize::from(run.trunk && self.burial() > 0.0);
        // Conservative upper bound on any sample radius along the run (`girth * swelling + relief`
        // or compound-stool flare) so no swollen run that smooths is passed over.
        let r_bound_scale = if run.trunk {
            1.0
        } else {
            let pw = stool::parenchyma_swell_weight(self.tree);
            self.params.fork_swell.max(1.0) + 2.0 * (1.0 - pw)
        };
        let flare = self.flare();
        rings >= 3
            && (!self.tree.basal_reiters.is_empty()
                || nodes.iter().any(|&n| {
                    let node = &self.tree.nodes[n];
                    node.radius * flare(node.position.y) * r_bound_scale > 0.02
                }))
    }

    /// The shift of a branch on a bearer that is not smoothed, from the solved
    /// radii alone.
    fn solved(self, run: &Run) -> Vec3 {
        let Self {
            tree,
            height,
            params,
            extra,
            paths,
            distance,
        } = self;
        let parent = &paths.runs[run.parent];
        if parent.trunk {
            return Vec3::ZERO;
        }
        let bearer = self.nodes(parent);
        let mut off = relief(
            tree,
            &paths.pinned,
            bearer,
            distance,
            params.fork_swell,
            run.socket - parent.start,
        )
        .0;
        if !tree.basal_reiters.is_empty() && paths.runs[parent.parent].trunk {
            let trunk_nodes = self.nodes(&paths.runs[parent.parent]);
            let b_att = bearer[0];
            let b_first = bearer[1];
            let b_away = (tree.nodes[b_first].position - tree.nodes[b_att].position).normalized();
            let col_w = stool::column_weight(
                tree,
                trunk_nodes,
                true,
                b_att,
                b_first,
                tree.nodes[b_att].position,
                b_away,
            );
            off = off * (1.0 - col_w);
            if col_w > 0.0 {
                off += stool::bearer_shift_at(
                    tree,
                    height,
                    params,
                    extra,
                    bearer,
                    trunk_nodes,
                    &self.flare(),
                    col_w,
                    tree.nodes[self.nodes(run)[0]].position.y,
                );
            }
        }
        off
    }
}
