//! A layer's plants by the bed they stand in, so that a view draws the beds
//! it holds and none beyond the distance the plants fade away at.
use std::ops::Range;

use super::UndergrowthInstance;
use crate::{pass::aspect_of, select::frame::planes, Camera};

/// A bed's side in metres. On the creek walk 8 m sends 0.26 million triangles
/// in some 26 draws, 4 m 0.23 in 47 and 16 m 0.34 in 14.
const BED_M: f32 = 8.0;
/// How far a plant leans and the wind lays it over, by its own size.
const SWEEP: f32 = 3.0;

/// The plants `first..first + count` and the ball they stay in.
#[derive(Debug)]
pub(super) struct Bed {
    first: u32,
    count: u32,
    centre: [f32; 3],
    radius: f32,
}

/// What an eye sees of the floor.
pub(crate) struct Sight {
    eye: [f32; 3],
    planes: [[f32; 4]; 6],
}

impl Sight {
    pub(crate) fn new(camera: &Camera, size: (u32, u32)) -> Self {
        let eye = camera.position;
        Self {
            eye: [eye.x as f32, eye.y as f32, eye.z as f32],
            planes: planes(&camera.view_projection(aspect_of(size))),
        }
    }

    /// How far the middle of `bed` is from the eye.
    fn away(&self, bed: &Bed) -> f32 {
        let apart = (0..3).map(|k| (bed.centre[k] - self.eye[k]).powi(2));
        apart.sum::<f32>().sqrt()
    }

    fn holds(&self, bed: &Bed, far: f32) -> bool {
        let [x, y, z] = bed.centre;
        self.away(bed) < far + bed.radius
            && (self.planes.iter()).all(|p| p[0] * x + p[1] * y + p[2] * z + p[3] > -bed.radius)
    }
}

/// The runs of plants that any of `sights` holds, beds side by side in one
/// where `like` finds the same for how near they come to the first.
pub(super) fn runs<T: PartialEq>(
    sights: &[Sight],
    beds: &[Bed],
    far: f32,
    like: impl Fn(f32) -> T,
) -> Vec<(Range<u32>, T)> {
    let mut runs: Vec<(Range<u32>, T)> = Vec::new();
    let seen = |bed: &&Bed| sights.iter().any(|sight| sight.holds(bed, far));
    for bed in beds.iter().filter(seen) {
        let end = bed.first + bed.count;
        let this = like((sights[0].away(bed) - bed.radius).max(0.0));
        match runs.last_mut() {
            Some((run, last)) if run.end == bed.first && *last == this => run.end = end,
            _ => runs.push((bed.first..end, this)),
        }
    }
    runs
}

/// `placed` in the order of its beds, row by row, and the beds. A plant at
/// scale one reaches `reach` metres from its foot.
pub(super) fn lay(
    placed: &[UndergrowthInstance],
    reach: f32,
) -> (Vec<UndergrowthInstance>, Vec<Bed>) {
    let cell = |item: &UndergrowthInstance| {
        let [x, _, z, _] = item.pos_scale;
        ((z / BED_M).floor() as i64, (x / BED_M).floor() as i64)
    };
    let mut plants = placed.to_vec();
    plants.sort_by_key(cell);
    let mut beds = Vec::new();
    let mut first = 0;
    for bed in plants.chunk_by(|a, b| cell(a) == cell(b)) {
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for item in bed {
            let [at @ .., scale] = item.pos_scale;
            for k in 0..3 {
                low[k] = low[k].min(at[k] - SWEEP * reach * scale);
                high[k] = high[k].max(at[k] + SWEEP * reach * scale);
            }
        }
        let half: [f32; 3] = std::array::from_fn(|k| 0.5 * (high[k] - low[k]));
        beds.push(Bed {
            first,
            count: bed.len() as u32,
            centre: std::array::from_fn(|k| low[k] + half[k]),
            radius: half.iter().map(|h| h * h).sum::<f32>().sqrt(),
        });
        first += bed.len() as u32;
    }
    (plants, beds)
}

#[cfg(test)]
mod tests {
    use telperion_core::math::Vec3;

    use super::*;
    use crate::{
        forest::landscape::{landscape_specs, landscape_undergrowth},
        FIELD_OF_VIEW,
    };

    #[test]
    fn a_view_draws_every_plant_it_holds_and_few_others() {
        let floor = landscape_undergrowth(&landscape_specs(64)).tufts;
        let (reach, far) = (0.6, 96.0);
        let (plants, beds) = lay(&floor, reach);
        assert_eq!(plants.len(), floor.len());
        for turn in 0..8 {
            let (z, x) = (f64::from(turn) * 0.8).sin_cos();
            let eye = Vec3::new(-20.0 * x, 3.0, 30.0 - 25.0 * z);
            let camera = Camera {
                position: eye,
                target: eye + Vec3::new(x, -0.1, z),
                field_of_view: FIELD_OF_VIEW,
                near: 0.1,
                far: 1500.0,
            };
            let sights = [Sight::new(&camera, (2560, 1440))];
            let mut drawn = vec![false; plants.len()];
            for (run, ()) in runs(&sights, &beds, far, |_| ()) {
                drawn[run.start as usize..run.end as usize].fill(true);
            }
            let (mut held, mut out) = (0, 0);
            for (plant, drawn) in plants.iter().zip(drawn) {
                let [px, y, pz, scale] = plant.pos_scale;
                let alone = Bed {
                    first: 0,
                    count: 1,
                    centre: [px, y, pz],
                    radius: reach * scale,
                };
                let seen = sights[0].holds(&alone, far - 2.0 * alone.radius);
                assert!(drawn || !seen, "{plant:?} is left out at turn {turn}");
                held += usize::from(seen);
                out += usize::from(drawn && !seen);
            }
            assert!(held > 1000 && out < held, "{out} more than the {held} held");
        }
    }
}
