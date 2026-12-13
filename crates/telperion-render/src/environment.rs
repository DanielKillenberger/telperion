//! Studio's scene beside a growing tree (studio-environment-and-pruning): the
//! obstacles and cut regions a page states as JSON, as the convex solids the
//! grower takes. One convex shape serves three readers, so they cannot
//! disagree: the grower (`Solid::from_world` over its planes), the preview
//! (the faces those planes cut, `preview`) and the pointer (the same planes
//! against a ray). World metres, Y up, the tree at the origin.
use serde_json::Value;
use telperion_core::{math::Vec3, Occluder, Solid};

use crate::{
    device::{RenderError, Result},
    Camera,
};

pub(crate) mod preview;
#[cfg(test)]
mod tests;

pub(crate) type P3 = [f64; 3];

/// Sides of the prism that stands for a cylinder.
pub(crate) const CYLINDER_SIDES: usize = 24;

pub(crate) fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn along(a: P3, u: P3, t: f64) -> P3 {
    [a[0] + u[0] * t, a[1] + u[1] * t, a[2] + u[2] * t]
}

pub(crate) fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// An angle's sine and cosine as the core's own trigonometry gives them,
/// so a box here is `Solid::cuboid`'s box to the bit, on every target.
fn turn(angle: f64) -> (f64, f64) {
    let turned = Vec3::X.rotate(Vec3::Y, angle);
    (-turned.z, turned.x)
}

pub(crate) fn unit(v: P3) -> P3 {
    let length = dot(v, v).sqrt();
    v.map(|c| c / length)
}

/// A convex polyhedron: the points behind every plane, each plane a point
/// on it and its outward normal, and the corners the planes meet at.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Convex {
    pub planes: Vec<(P3, P3)>,
    pub corners: Vec<P3>,
}

impl Convex {
    /// A box at `center` reaching `half` along its own axes, turned by `yaw`
    /// about Y: the planes `Solid::cuboid` states, in its order.
    pub fn cuboid(center: P3, half: P3, yaw: f64) -> Self {
        let (s, c) = turn(yaw);
        let axes = [[c, 0., -s], [0., 1., 0.], [s, 0., c]];
        let planes = (0..6)
            .map(|k| {
                let sign = if k % 2 == 0 { 1. } else { -1. };
                let outward = axes[k / 2].map(|v| v * sign);
                (along(center, outward, half[k / 2].abs()), outward)
            })
            .collect();
        let corners = (0..8)
            .map(|k| {
                let sign = |bit: usize| if k >> bit & 1 == 0 { 1. } else { -1. };
                let mut p = center;
                for (axis, bit) in axes.iter().zip(0..) {
                    p = along(p, *axis, sign(bit) * half[bit].abs());
                }
                p
            })
            .collect();
        Self { planes, corners }
    }

    /// An upright prism of `CYLINDER_SIDES` sides about a cylinder. Its
    /// corners stand as far outside the true radius as its faces' middles
    /// stand inside it (`balance`).
    pub fn cylinder(center: P3, radius: f64, height: f64) -> Self {
        let n = CYLINDER_SIDES;
        let step = std::f64::consts::TAU / n as f64;
        let inset = turn(step / 2.).1;
        let reach = radius * balance(inset);
        let ring = |side: f64, r: f64, y: f64| {
            let (s, c) = turn(side * step);
            [center[0] + r * c, center[1] + y, center[2] + r * s]
        };
        let half = height / 2.;
        let apothem = reach * inset;
        let mut planes: Vec<(P3, P3)> = (0..n)
            .map(|i| {
                let at = ring(i as f64 + 0.5, apothem, 0.);
                (at, unit(sub(at, center)))
            })
            .collect();
        planes.push((along(center, [0., 1., 0.], half), [0., 1., 0.]));
        planes.push((along(center, [0., -1., 0.], half), [0., -1., 0.]));
        let corners = (0..2 * n)
            .map(|k| ring((k / 2) as f64, reach, if k % 2 == 0 { half } else { -half }))
            .collect();
        Self { planes, corners }
    }

    /// An 80-face geodesic polyhedron about a sphere: an icosahedron with
    /// every edge halved onto the sphere, balanced as the prism is.
    pub fn sphere(center: P3, radius: f64) -> Self {
        let (corners, faces) = geodesic();
        let plane = |f: &[usize; 3]| {
            let [a, b, c] = f.map(|i| corners[i]);
            let normal = unit(cross(sub(b, a), sub(c, a)));
            let normal = if dot(normal, a) < 0. {
                normal.map(|v| -v)
            } else {
                normal
            };
            (a, normal)
        };
        let unit_planes: Vec<(P3, P3)> = faces.iter().map(plane).collect();
        let nearest = (unit_planes.iter())
            .map(|&(p, n)| dot(p, n))
            .fold(1., f64::min);
        let reach = radius * balance(nearest);
        let out = |p: P3| along(center, p, reach);
        Self {
            planes: unit_planes.iter().map(|&(p, n)| (out(p), n)).collect(),
            corners: corners.into_iter().map(out).collect(),
        }
    }

    /// The region the grower takes, in the frame of a tree at the origin.
    pub fn solid(&self) -> Solid {
        Solid::from_world([0.; 3], 0., &self.planes)
    }

    /// How far along `ray` from `origin` the shape is first met; zero from
    /// inside it, none where the ray passes beside it or it lies behind.
    pub fn enter(&self, origin: P3, ray: P3) -> Option<f64> {
        let (mut t0, mut t1) = (0.0f64, f64::INFINITY);
        for &(point, normal) in &self.planes {
            let side = dot(normal, sub(point, origin));
            let rate = dot(normal, ray);
            if rate.abs() < 1e-12 {
                if side < 0. {
                    return None;
                }
            } else if rate > 0. {
                t1 = t1.min(side / rate);
            } else {
                t0 = t0.max(side / rate);
            }
        }
        (t0 <= t1).then_some(t0)
    }

    /// Each plane's face: the corners on it, in order round its normal.
    pub fn faces(&self) -> Vec<Vec<P3>> {
        let size = (self.corners.iter().flatten()).fold(1.0f64, |m, c| m.max(c.abs()));
        let faces = self.planes.iter().map(|&(point, normal)| {
            let mut on: Vec<P3> = (self.corners.iter().copied())
                .filter(|&c| dot(normal, sub(c, point)).abs() < 1e-9 * size)
                .collect();
            let middle = on
                .iter()
                .fold([0.; 3], |m, c| along(m, *c, 1. / on.len() as f64));
            let (u, v) = basis(normal);
            let angle = |c: &P3| dot(sub(*c, middle), v).atan2(dot(sub(*c, middle), u));
            on.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
            on
        });
        faces.collect()
    }
}

/// The scale that makes a polyhedron's corners stand as far outside the
/// unit radius as its nearest face stands inside: the least radial error.
fn balance(nearest: f64) -> f64 {
    2. / (1. + nearest)
}

/// Two unit vectors that span the plane across `normal`.
pub(crate) fn basis(normal: P3) -> (P3, P3) {
    let aside = if normal[1].abs() < 0.9 {
        [0., 1., 0.]
    } else {
        [1., 0., 0.]
    };
    let u = unit(cross(aside, normal));
    (u, cross(normal, u))
}

/// The unit corners and the 80 faces of the geodesic sphere.
fn geodesic() -> (Vec<P3>, Vec<[usize; 3]>) {
    let t = (1. + 5f64.sqrt()) / 2.;
    let mut corners: Vec<P3> = [
        [-1., t, 0.],
        [1., t, 0.],
        [-1., -t, 0.],
        [1., -t, 0.],
        [0., -1., t],
        [0., 1., t],
        [0., -1., -t],
        [0., 1., -t],
        [t, 0., -1.],
        [t, 0., 1.],
        [-t, 0., -1.],
        [-t, 0., 1.],
    ]
    .map(unit)
    .to_vec();
    const FACES: [[usize; 3]; 20] = [
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    let mut halves = std::collections::BTreeMap::new();
    let mut half = |a: usize, b: usize, corners: &mut Vec<P3>| {
        *halves.entry((a.min(b), a.max(b))).or_insert_with(|| {
            corners.push(unit(along(corners[a], corners[b], 1.)));
            corners.len() - 1
        })
    };
    let mut faces = Vec::with_capacity(80);
    for [a, b, c] in FACES {
        let (ab, bc, ca) = (
            half(a, b, &mut corners),
            half(b, c, &mut corners),
            half(c, a, &mut corners),
        );
        faces.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
    }
    (corners, faces)
}

/// One obstacle of the page's scene.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Obstacle {
    pub id: String,
    pub shape: Convex,
}

/// The region one cut removes: everything behind a plane, or inside a box.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Region {
    /// `outward` points out of what goes, as `Solid::from_world` reads it.
    Plane {
        point: P3,
        outward: P3,
    },
    Box(Convex),
}

impl Region {
    pub fn solid(&self) -> Solid {
        match self {
            Self::Plane { point, outward } => Solid::from_world([0.; 3], 0., &[(*point, *outward)]),
            Self::Box(shape) => shape.solid(),
        }
    }
}

fn refused(what: &str, detail: &str) -> RenderError {
    RenderError::InvalidInput(format!("{what}: {detail}"))
}

fn text(json: &str, what: &str) -> Result<Value> {
    serde_json::from_str(json).map_err(|e| refused(what, &format!("not JSON: {e}")))
}

fn number(v: &Value, key: &str, what: &str) -> Result<f64> {
    let n = v.get(key).and_then(Value::as_f64).filter(|n| n.is_finite());
    n.ok_or_else(|| refused(what, &format!("{key} must be a finite number")))
}

fn positive(v: &Value, key: &str, what: &str) -> Result<f64> {
    let n = number(v, key, what)?;
    if n > 0. {
        Ok(n)
    } else {
        Err(refused(what, &format!("{key} = {n} must be above zero")))
    }
}

fn point(v: &Value, key: &str, what: &str) -> Result<P3> {
    let wrong = || refused(what, &format!("{key} must be three finite numbers"));
    let list = v.get(key).and_then(Value::as_array).ok_or_else(wrong)?;
    let [x, y, z] = list.as_slice() else {
        return Err(wrong());
    };
    let n = |c: &Value| c.as_f64().filter(|n| n.is_finite()).ok_or_else(wrong);
    Ok([n(x)?, n(y)?, n(z)?])
}

fn kind<'a>(v: &'a Value, what: &str) -> Result<&'a str> {
    let kind = v.get("kind").and_then(Value::as_str);
    kind.ok_or_else(|| refused(what, "kind must be named"))
}

/// A box of the page's: its centre, its whole size and its yaw.
fn cuboid(v: &Value, what: &str) -> Result<Convex> {
    let size = point(v, "size", what)?;
    if size.iter().any(|&s| s <= 0.) {
        return Err(refused(
            what,
            &format!("size = {size:?} must be above zero"),
        ));
    }
    let half = size.map(|s| s / 2.);
    Ok(Convex::cuboid(
        point(v, "center", what)?,
        half,
        number(v, "yaw", what)?,
    ))
}

pub(crate) fn obstacle(v: &Value) -> Result<Obstacle> {
    let id = v.get("id").and_then(Value::as_str).unwrap_or("");
    if id.is_empty() {
        return Err(refused("obstacle", "id must be named"));
    }
    let what = format!("obstacle \"{id}\"");
    let center = || point(v, "center", &what);
    let shape = match kind(v, &what)? {
        "box" => cuboid(v, &what)?,
        "sphere" => Convex::sphere(center()?, positive(v, "radius", &what)?),
        "cylinder" => Convex::cylinder(
            center()?,
            positive(v, "radius", &what)?,
            positive(v, "height", &what)?,
        ),
        other => return Err(refused(&what, &format!("unknown kind \"{other}\""))),
    };
    Ok(Obstacle {
        id: id.into(),
        shape,
    })
}

/// The page's obstacles, in its order. Refused by name for a shape it does
/// not know or a number that is not finite and positive where it must be.
pub(crate) fn obstacles(json: &str) -> Result<Vec<Obstacle>> {
    let value = text(json, "obstacles")?;
    let list = value.as_array();
    let list = list.ok_or_else(|| refused("obstacles", "must be a list"))?;
    list.iter().map(obstacle).collect()
}

/// Every obstacle as the grower's opaque occluder. A transparent face on the
/// canvas is still an opaque sky blocker: display is not attenuation.
pub(crate) fn occluders(obstacles: &[Obstacle]) -> Vec<Occluder> {
    let opaque = |o: &Obstacle| Occluder {
        solid: o.shape.solid(),
        attenuation: f64::INFINITY,
    };
    obstacles.iter().map(opaque).collect()
}

pub(crate) fn region_of(v: &Value) -> Result<Region> {
    let what = "cut region";
    match kind(v, what)? {
        "plane" => {
            let outward = point(v, "outward", what)?;
            if outward == [0.; 3] {
                return Err(refused(what, "outward must point somewhere"));
            }
            Ok(Region::Plane {
                point: point(v, "point", what)?,
                outward: unit(outward),
            })
        }
        "box" => Ok(Region::Box(cuboid(v, what)?)),
        other => Err(refused(what, &format!("unknown kind \"{other}\""))),
    }
}

/// The page's cut region.
pub(crate) fn region(json: &str) -> Result<Region> {
    region_of(&text(json, "cut region")?)
}

/// The ray from the camera's eye through a point of its picture, `ndc` from
/// -1 to 1 with +Y up: the inverse of `Camera::view_projection` at `aspect`.
pub(crate) fn world_ray(camera: &Camera, aspect: f64, ndc: [f64; 2]) -> (P3, P3) {
    let back = (camera.position - camera.target).normalized();
    let right = Vec3::Y.cross(back).normalized();
    let up = back.cross(right);
    let reach = (camera.field_of_view.to_radians() / 2.).tan();
    let ray = right * (ndc[0] * reach * aspect) + up * (ndc[1] * reach) - back;
    let ray = ray.normalized();
    let eye = camera.position;
    ([eye.x, eye.y, eye.z], [ray.x, ray.y, ray.z])
}
