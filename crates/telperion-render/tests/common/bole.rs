//! A bare bole, for a test that reads bark by height alone.
use telperion_core::{
    foliage::{Element, Instances},
    math::Vec3,
    mesh::{Foliage, TreeMesh},
    surface::{Bounds, Curve, CurvePoint, CurveRun},
};

pub const TRUNK_HEIGHT: f64 = 6.0;

/// A vertical constant-radius trunk from `y = 0` to `TRUNK_HEIGHT`, so only
/// height along the bole varies across rows of the image.
pub fn vertical_trunk(radius: f64) -> TreeMesh {
    let rings = 151_u32;
    let points = (0..rings)
        .map(|ring| {
            let y = TRUNK_HEIGHT * f64::from(ring) / f64::from(rings - 1);
            CurvePoint {
                centre: Vec3::new(0.0, y, 0.0),
                radius,
                along: y,
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, -1.0),
                sky_visibility: 1.0,
            }
        })
        .collect();
    let run = CurveRun {
        first: 0,
        count: rings,
        trunk: true,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent: u32::MAX,
        section: None,
        largest_radius: radius,
    };
    TreeMesh {
        wood: None,
        curve: Curve::of_runs(points, vec![run]),
        foliage: Foliage {
            element: Element::default(),
            instances: Instances::default(),
        },
        organ: None,
        thorns: None,
        bounds: Bounds {
            min: Vec3::new(-radius, 0.0, -radius),
            max: Vec3::new(radius, TRUNK_HEIGHT, radius),
        },
        motion: Default::default(),
    }
}
