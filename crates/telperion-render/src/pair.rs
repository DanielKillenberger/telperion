//! Two local coordinate systems sharing one colour and depth target.
use crate::{shot_pose, Camera, FrameStats, Layer, Renderer, Shot, Target, GROUND_REACH};
use telperion_core::{math::Vec3, surface::Bounds};

/// Lateral separation and a near-level camera encompassing both crowns.
pub fn pair_pose(a: Bounds, b: Bounds, aspect: f64) -> (f64, Camera) {
    let dx = (a.max.x - a.min.x + b.max.x - b.min.x) * 0.47;
    let bounds = Bounds {
        min: Vec3::new(a.min.x, a.min.y.min(b.min.y), a.min.z.min(b.min.z)),
        max: Vec3::new(b.max.x + dx, a.max.y.max(b.max.y), a.max.z.max(b.max.z)),
    };
    let cam = shot_pose(
        bounds,
        aspect,
        GROUND_REACH,
        &Shot {
            azimuth: 0.,
            elevation: 4.,
            ..Default::default()
        },
    );
    (dx, cam)
}

pub(super) fn draw(
    first: &mut Renderer,
    second: &mut Renderer,
    delta: Vec3,
    camera: &Camera,
    size: (u32, u32),
    target: Target<'_>,
) -> FrameStats {
    let other_eye = Camera {
        position: camera.position - delta,
        target: camera.target - delta,
        ..*camera
    };
    let a = first.bloom.frame(delta * -1.0).sources[0];
    let b = second.bloom.frame(delta).sources[0];
    first.draw_with(camera, size, target.kept(), None, Layer::First(b))
        + second.draw_with(&other_eye, size, target, None, Layer::Last(first, a))
}
