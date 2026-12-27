//! A tree's limbs: its wood thick enough to wear the bark, where the thinner
//! is drawn as gathered twigs (`steps::Twigs`).
use super::*;

/// The vertices `chosen` of a buffer with `size` numbers a vertex.
fn picked<T: Copy>(of: &[T], size: usize, chosen: &[u16]) -> Result<Vec<T>> {
    let mut out = reserved(chosen.len() * size)?;
    for &v in chosen {
        let at = usize::from(v) * size;
        out.extend(&of[at..at + size]);
    }
    Ok(out)
}

impl SurfaceMesh {
    /// Lets go of every triangle with a corner on wood under `under` metres in
    /// radius, and of the vertices and chunks nothing is left to draw from.
    /// What stays is as it was, `bounds` the whole tree's. It is told by the
    /// girths, so the wood must be built with `Request::bark_ages`.
    pub fn keep_limbs(&mut self, under: f64) -> Result<()> {
        // The girth as `limbsOf` of `telperion/forest` reads it, over the
        // range that crosses in sixteen bits, so both keep the same triangles.
        let top = f64::from(u16::MAX);
        let range = (self.along / 1024.0 * top).round() / top * 1024.0;
        let least = top * (under / range).sqrt();
        let mut runs = reserved(self.run_table.len())?;
        let mut chunks = Vec::new();
        for pieces in self.run_table.chunk_by(|a, b| a.chunk == b.chunk) {
            let from = std::mem::take(&mut self.chunks[pieces[0].chunk as usize]);
            let thick = |v: &u16| f64::from(from.girths[usize::from(*v)]) >= least;
            let mut place = filled(from.girths.len(), None)?;
            let (mut chosen, mut indices) = (Vec::new(), Vec::new());
            for piece in pieces {
                let (first, count) = (piece.span.first_index, piece.span.index_count);
                let start = indices.len() as u32;
                let drawn = &from.indices[first as usize..(first + count) as usize];
                for corners in drawn.as_chunks::<3>().0 {
                    if corners.iter().all(thick) {
                        indices.extend(corners.map(|v| {
                            *place[usize::from(v)].get_or_insert_with(|| {
                                chosen.push(v);
                                (chosen.len() - 1) as u16
                            })
                        }));
                    }
                }
                let index_count = indices.len() as u32 - start;
                if index_count > 0 {
                    runs.push(WoodRun {
                        chunk: chunks.len() as u32,
                        span: SurfaceRun {
                            first_index: start,
                            index_count,
                            ..piece.span
                        },
                        ..*piece
                    });
                }
            }
            if chosen.is_empty() {
                continue;
            }
            chunks.push(SurfaceChunk {
                positions: picked(&from.positions, 3, &chosen)?,
                normals: picked(&from.normals, 2, &chosen)?,
                coords: picked(&from.coords, 2, &chosen)?,
                sky_visibility: picked(&from.sky_visibility, 1, &chosen)?,
                ages: picked(&from.ages, 2, &chosen)?,
                girths: picked(&from.girths, 1, &chosen)?,
                indices,
            });
        }
        (self.runs, self.run_table, self.chunks) = (runs.len(), runs, chunks);
        Ok(())
    }
}
