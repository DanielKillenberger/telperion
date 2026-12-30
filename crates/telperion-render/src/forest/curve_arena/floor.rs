//! The floor's plants, tessellated as the wood is: a page of rows for each
//! kind (`undergrowth/blades.rs`), one output for them all, drawn by the
//! undergrowth.
use super::{
    output::{WoodOutput, WoodView},
    pack::{CurveJobGpu, CurvePage, CurvePointGpu, CurveSegmentGpu},
    ForestCurveArena,
};
use crate::{
    buffer::Owned,
    device::{Gpu, RenderError, Result},
    forest::{arena::Slot, gpu_table::ForestTreeGpu},
    Camera,
};

/// What a kind draws this picture: its beds' jobs and how many blades they name.
pub(crate) type FloorJobs = (Vec<CurveJobGpu>, u32);

pub(super) struct Floor {
    pub out: WoodOutput,
    pub pages: Vec<CurvePage>,
    /// The passes bind the trees, of which a plant is none.
    no_tree: Owned,
}

impl ForestCurveArena {
    /// Holds the rows of each kind of plant, or lets go of them.
    pub(crate) fn set_floor(&mut self, gpu: &Gpu, kinds: &[Vec<CurvePointGpu>]) -> Result<()> {
        if kinds.is_empty() {
            self.floor = None;
            return Ok(());
        }
        let limit = self.storage_hard_limit;
        let mut pages = Vec::new();
        for rows in kinds {
            let bytes = size_of_val(&rows[..]) as u64;
            if bytes > limit {
                return Err(RenderError::Oversize {
                    buffer: "undergrowth plants",
                    bytes,
                    limit,
                });
            }
            // A blade names its knots itself and no segment.
            let none = [CurveSegmentGpu { p0: 0, flags: 0 }];
            let mut page = CurvePage::new();
            page.place(Some(gpu), limit, (Slot::End, Slot::End), rows, &none);
            pages.push(page);
        }
        let no_tree = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("undergrowth no tree"),
                size: size_of::<ForestTreeGpu>() as u64,
                usage: wgpu::BufferUsages::STORAGE,
                mapped_at_creation: false,
            },
        );
        self.floor = Some(Floor {
            out: WoodOutput::new(gpu),
            pages,
            no_tree,
        });
        Ok(())
    }

    /// Bytes the floor's plants hold, rows and output.
    pub(crate) fn floor_bytes(&self) -> u64 {
        self.floor.as_ref().map_or(0, |floor| {
            let rows = floor.pages.iter().map(CurvePage::resident_bytes);
            rows.sum::<u64>() + floor.out.bytes() + floor.no_tree.size()
        })
    }

    /// Tessellates each kind's `jobs` as `camera` sees them.
    pub(crate) fn prepare_floor(
        &mut self,
        gpu: &Gpu,
        jobs: Vec<FloorJobs>,
        camera: &Camera,
        viewport: (u32, u32),
    ) -> Result<()> {
        let (Some(pipelines), Some(floor)) = (self.pipelines.as_mut(), self.floor.as_mut()) else {
            return Ok(());
        };
        let none = vec![(Vec::new(), 0); floor.pages.len()];
        floor.out.tessellate(
            gpu,
            pipelines,
            self.storage_hard_limit,
            (&floor.pages, &[]),
            (&floor.no_tree, 0, 1),
            [jobs, none, Vec::new()],
            0,
            &WoodView {
                camera,
                viewport,
                slack: 0.0,
                detail_slack: 0.0,
                revision: 0,
                bands: Default::default(),
                carved_near: false,
            },
        )
    }

    /// What draws a kind's plants, by its place in `set_floor`, while any stand
    /// in view, and how many triangles it drew when that was last heard.
    pub(crate) fn floor_target(
        &self,
        kind: usize,
    ) -> Option<(&wgpu::Buffer, &wgpu::Buffer, &wgpu::Buffer, u32)> {
        self.floor.as_ref()?.out.steady_target(kind)
    }
}
