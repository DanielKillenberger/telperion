//! Keep neighbouring woodland plants together on the card. A patch outside the
//! camera or past the fade needs no vertex fetch, even for its seed heads.
use super::UndergrowthInstance;
use crate::{pass::aspect_of, select::frame::planes, Camera};
use std::ops::Range;

pub(in crate::forest) struct PatchView {
    eye: [f32; 3],
    planes: Option<[[f32; 4]; 6]>,
}

impl PatchView {
    // With wind or a shifted projection just use the base distance.
    pub(in crate::forest) fn new(
        camera: &Camera,
        viewport: (u32, u32),
        still_centred: bool,
    ) -> Self {
        let eye = camera.position;
        Self {
            eye: [eye.x as f32, eye.y as f32, eye.z as f32],
            planes: still_centred.then(|| planes(&camera.view_projection(aspect_of(viewport)))),
        }
    }
}

pub(super) struct Patch {
    end: u32,
    centre: [f32; 3],
    fade: f32,
    reach: f32,
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let [x, y, z] = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (x * x + y * y + z * z).sqrt()
}

// The layer's instance count has already been checked against u32.
pub(super) fn group(plants: &mut [UndergrowthInstance], fade_end: f32, radius: f32) -> Vec<Patch> {
    let cell = |p: &UndergrowthInstance| {
        let [x, _, z, _] = p.pos_scale;
        ((z / 2.).floor() as i32, (x / 2.).floor() as i32)
    };
    plants.sort_by_cached_key(cell);
    let mut end = 0;
    plants
        .chunk_by(|a, b| cell(a) == cell(b))
        .map(|part| {
            let (z, x) = cell(&part[0]);
            let centre = [2. * x as f32 + 1., part[0].pos_scale[1], 2. * z as f32 + 1.];
            let (mut bases, mut reach) = (0_f32, 0_f32);
            for p in part {
                let [x, y, z, scale] = p.pos_scale;
                let d = distance(centre, [x, y, z]);
                bases = bases.max(d);
                // The plant fits a unit (or reed) sphere before
                // shear. The lean shifts its tip by at most height × tilt.
                reach = reach.max(d + scale * radius * (1. + p.rot_tint[1].abs()));
            }
            end += part.len() as u32;
            Patch {
                end,
                centre,
                fade: fade_end + bases,
                reach,
            }
        })
        .collect()
}

pub(super) fn draw(patches: &[Patch], view: &PatchView, mut submit: impl FnMut(Range<u32>)) {
    let mut range = 0..0;
    for patch in patches {
        let [x, y, z] = patch.centre;
        let outside = distance(view.eye, patch.centre) > patch.fade + 0.01
            || view.planes.as_ref().is_some_and(|sides| {
                sides[..4]
                    .iter()
                    .any(|&[a, b, c, d]| a * x + b * y + c * z + d < -patch.reach - 0.01)
            });
        if outside {
            if !range.is_empty() {
                submit(range);
            }
            range = patch.end..patch.end;
        } else {
            range.end = patch.end;
        }
    }
    if !range.is_empty() {
        submit(range);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::math::Vec3;

    #[test]
    fn still_bounds_include_the_ripened_tips_and_widest_msaa_ribbons() {
        use super::super::mesh;
        for (shape, radius, widen) in [(mesh::woodland_tuft(), 1., true), (mesh::reed(), 2., false)]
        {
            let edges = widen.then(|| mesh::woodland_edges(&shape));
            for (i, v) in shape.vertices.iter().enumerate() {
                let mut point = v.pos;
                if v.color_hint < 0. {
                    point[1] *= 1.1;
                }
                let extra = edges.as_ref().map_or(0., |e| 7. * distance(e[i], [0.; 3]));
                assert!(distance(point, [0.; 3]) + extra <= radius);
            }
        }
    }

    #[test]
    fn keep_the_fade_and_lean_and_revisit_the_other_bank_on_turning() {
        let eye = Vec3::new(0., 0., 0.);
        let mut camera = Camera {
            position: eye,
            target: Vec3::new(0., 0., -1.),
            near: 0.1,
            far: 200.,
            field_of_view: 60.,
        };
        let tuft = |x, z| UndergrowthInstance {
            pos_scale: [x, 0., z, 1.],
            rot_tint: [0., 1., 0., 0.],
        };
        let mut plants = [
            tuft(0., 8.),
            tuft(0., -40.),
            tuft(0., -27.99),
            tuft(8., -10.),
            tuft(0., -8.),
        ];
        let groups = group(&mut plants, 28., 1.);
        let seen = |cam: &Camera, sides| {
            let mut indices = Vec::new();
            draw(&groups, &PatchView::new(cam, (720, 720), sides), |run| {
                indices.extend(run)
            });
            indices
                .into_iter()
                .map(|i| plants[i as usize].pos_scale[2])
                .collect::<Vec<_>>()
        };
        assert_eq!(seen(&camera, true), [-27.99, -10., -8.]);
        assert_eq!(seen(&camera, false), [-27.99, -10., -8., 8.]);
        camera.target.z = 1.;
        assert_eq!(seen(&camera, true), [8.]);
    }
}
