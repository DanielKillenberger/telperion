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
        // range that crosses in sixteen bits and starts over past 1,024 m, so
        // both keep the same triangles.
        let top = f64::from(u16::MAX);
        let crossed = (self.along / 1024.0 * top).round() as u64 as u16;
        let range = f64::from(crossed) / top * 1024.0;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Two triangles on wood of `girths`, over a path of `along` metres.
    fn wood(along: f64, girths: [u16; 6]) -> SurfaceMesh {
        SurfaceMesh {
            chunks: vec![SurfaceChunk {
                positions: (0..18u8).map(f32::from).collect(),
                normals: vec![0; 12],
                coords: vec![0; 12],
                sky_visibility: vec![0; 6],
                ages: vec![0; 12],
                girths: girths.to_vec(),
                indices: vec![0, 1, 2, 5, 4, 3],
            }],
            along,
            runs: 1,
            run_table: vec![WoodRun {
                chunk: 0,
                run: 7,
                span: SurfaceRun {
                    first_index: 0,
                    index_count: 6,
                    largest_radius: 1.0,
                },
            }],
            ..Default::default()
        }
    }

    #[test]
    fn limbs_are_judged_over_the_range_the_page_gets() {
        // 1,100 m cross as 76 m: a centimetre is code 752 there, not 198.
        for (along, thin, thick) in [(1100.0, 751, 752), (76.0, 751, 752), (1000.0, 207, 208)] {
            let mut mesh = wood(along, [thin, thick, thick, thick, thick, thick]);
            mesh.keep_limbs(0.01).unwrap();
            let [left] = &mesh.chunks[..] else {
                panic!("{along} m keep {} chunks", mesh.chunks.len());
            };
            assert_eq!(left.indices, [0, 1, 2], "{along} m");
            assert_eq!(left.positions, [15., 16., 17., 12., 13., 14., 9., 10., 11.]);
            assert_eq!((mesh.runs, mesh.run_table[0].span.index_count), (1, 3));
        }
    }
}
