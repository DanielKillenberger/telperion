//! Prototype (`forest-averages-from-the-growth-law`): a tree whose small
//! boughs are counted, drawn, with where each leaf and each stretch of wood
//! hangs again and how often.
use super::*;
use crate::pipeline::counted::{places, Counting};

pub struct Counted {
    /// The resolved boughs, each once.
    pub mesh: TreeMesh,
    /// Shifts from the drawn place and the copies hung there; the first list
    /// is a part drawn once and nowhere else.
    pub hung: Vec<Vec<(Vec3, f64)>>,
    /// Which of the lists each leaf and each run of wood hangs by.
    pub leaves: Vec<u32>,
    pub runs: Vec<u32>,
    /// Nodes on a run that hang by another list than the run does.
    pub mixed: usize,
}

impl GrowthSession {
    pub fn count_as(&mut self, counting: Counting) {
        self.inner.count_as(counting);
    }

    /// This session's tree as `mesh::drawn` draws one, and its counts.
    pub fn drawn_counted(&self) -> Result<Counted> {
        let season = self.family.season(f64::from(self.committed()));
        let mut owners = Vec::new();
        let (family, mut tree) =
            self.tree_at_season(season, pipeline::Detail::FULL, Some(&mut owners))?;
        let request = pipeline::Request {
            motion: true,
            ..pipeline::Request::drawn()
        };
        let mut growth = GrowthMetadata::default();
        growth.traced = Some(Default::default());
        let outputs =
            pipeline::from_tree_tracking(&family, &mut tree, request, 0.0, Some(&mut growth))?;
        let (node_run, leaf_node) = growth.traced.unwrap_or_default();
        let (list_of, hung) = places(self.inner.arena());
        // A twig past the grower's own nodes hangs as its bearer does.
        let mut lists = vec![0u32; tree.nodes.len()];
        for (i, node) in tree.nodes.iter().enumerate() {
            lists[i] = match (owners.get(i), node.parent) {
                (Some(&s), _) => list_of.get(s as usize).copied().unwrap_or(0),
                (None, Some(p)) => lists[p as usize],
                (None, None) => 0,
            };
        }
        let mesh = assembled(outputs)?;
        let mut runs = vec![u32::MAX; mesh.curve.runs.len()];
        let mut mixed = 0;
        for (&run, &list) in node_run.iter().zip(&lists).skip(1) {
            let of = &mut runs[run as usize];
            if *of == u32::MAX {
                *of = list;
            }
            mixed += usize::from(*of != list);
        }
        runs.iter_mut()
            .for_each(|r| *r = if *r == u32::MAX { 0 } else { *r });
        let leaves = leaf_node.iter().map(|&n| lists[n as usize]).collect();
        let up = |p: [f64; 3]| Vec3::new(p[0], p[2], -p[1]);
        let hung = hung
            .into_iter()
            .map(|l| l.into_iter().map(|(p, n)| (up(p), n)).collect());
        Ok(Counted {
            mesh,
            hung: hung.collect(),
            leaves,
            runs,
            mixed,
        })
    }
}
