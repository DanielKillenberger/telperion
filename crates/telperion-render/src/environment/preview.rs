//! What the canvas shows of Studio's scene: each obstacle's faces and edges,
//! the selected one's height handle, and each cut's region with the side it
//! removes hatched. Built from the same `Convex` the grower's solid is, and
//! met by the pointer's ray through the same planes.
use serde_json::Value;

use super::{along, basis, cross, obstacle, region_of, unit, Convex, Obstacle, Region, P3};
use crate::device::{RenderError, Result};

/// One corner of a guide triangle. A face's corner stands where it is; an
/// edge's is pushed `side` half-widths across the line to `other` on the
/// screen, so an edge keeps its width in pixels at any distance.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Vertex {
    pub position: [f32; 3],
    pub other: [f32; 3],
    pub side: f32,
    pub colour: [f32; 4],
}

/// How an obstacle stands in the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Idle,
    Selected,
    /// Following the pointer, not yet placed.
    Ghost,
    /// Refused by the grower where it stands.
    Invalid,
}

/// Which part of an obstacle the pointer met.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Body,
    /// The selected obstacle's height handle.
    Height,
}

/// Where the pointer's ray met the scene.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Pick {
    pub id: String,
    pub part: Part,
    pub point: P3,
}

/// The editor's scene as the canvas draws it.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Preview {
    obstacles: Vec<(Obstacle, State)>,
    /// Each cut's region and how far its plane is drawn from its point.
    cuts: Vec<(Region, f64)>,
}

const FACE: [f32; 4] = [0.52, 0.62, 0.76, 0.15];
const EDGE: [f32; 4] = [0.80, 0.87, 0.96, 0.55];
const CHOSEN: [f32; 4] = [1.0, 1.0, 1.0, 0.95];
const WARN_FACE: [f32; 4] = [0.92, 0.30, 0.22, 0.22];
const WARN_EDGE: [f32; 4] = [1.0, 0.45, 0.35, 0.95];
const CUT_FACE: [f32; 4] = [1.0, 0.70, 0.20, 0.16];
const CUT_EDGE: [f32; 4] = [1.0, 0.76, 0.28, 0.95];

fn state(v: &Value) -> Result<State> {
    match v.get("state").and_then(Value::as_str) {
        None | Some("idle") => Ok(State::Idle),
        Some("selected") => Ok(State::Selected),
        Some("ghost") => Ok(State::Ghost),
        Some("invalid") => Ok(State::Invalid),
        Some(other) => Err(RenderError::InvalidInput(format!(
            "environment preview: unknown state \"{other}\""
        ))),
    }
}

/// The handle that lifts an obstacle: a small box above its top.
fn handle(shape: &Convex) -> Convex {
    let n = shape.corners.len() as f64;
    let middle = (shape.corners.iter()).fold([0.; 3], |m, c| along(m, *c, 1. / n));
    let top = shape.corners.iter().fold(f64::MIN, |m, c| m.max(c[1]));
    let widest = (shape.corners.iter())
        .map(|c| (c[0] - middle[0]).hypot(c[2] - middle[2]))
        .fold(0., f64::max);
    let half = (0.08 * widest).clamp(0.12, 0.3);
    Convex::cuboid([middle[0], top + 2. * half, middle[2]], [half; 3], 0.)
}

impl Preview {
    /// The page's preview: `{ obstacles: [obstacle + state], cuts: [{ region,
    /// reach }] }`, either list optional.
    pub fn parse(json: &str) -> Result<Self> {
        let wrong =
            |detail: String| RenderError::InvalidInput(format!("environment preview: {detail}"));
        let value: Value =
            serde_json::from_str(json).map_err(|e| wrong(format!("not JSON: {e}")))?;
        let list = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        let (shown, cuts) = (list("obstacles"), list("cuts"));
        let obstacles = shown.iter().map(|v| Ok((obstacle(v)?, state(v)?)));
        let cut = |v: &Value| {
            let reach = v.get("reach").and_then(Value::as_f64);
            let reach = reach.filter(|r| r.is_finite() && *r > 0.);
            let reach = reach.ok_or_else(|| wrong("a cut's reach must be above zero".into()))?;
            let region = v
                .get("region")
                .ok_or_else(|| wrong("a cut needs its region".into()))?;
            Ok((region_of(region)?, reach))
        };
        Ok(Self {
            obstacles: obstacles.collect::<Result<_>>()?,
            cuts: cuts.iter().map(cut).collect::<Result<_>>()?,
        })
    }

    /// The nearest placed obstacle along the ray, or the selected one's
    /// height handle where the ray meets that first. A ghost is not met, and
    /// neither is one the grower refused: neither stands in the scene.
    pub fn pick(&self, origin: P3, ray: P3) -> Option<Pick> {
        let mut nearest: Option<(f64, &Obstacle, Part)> = None;
        for (obstacle, state) in &self.obstacles {
            if matches!(state, State::Ghost | State::Invalid) {
                continue;
            }
            let body = obstacle.shape.enter(origin, ray).map(|t| (t, Part::Body));
            let lift = (*state == State::Selected)
                .then(|| handle(&obstacle.shape).enter(origin, ray))
                .flatten()
                .map(|t| (t, Part::Height));
            for (t, part) in [lift, body].into_iter().flatten() {
                if nearest.is_none_or(|(least, ..)| t < least) {
                    nearest = Some((t, obstacle, part));
                }
            }
        }
        nearest.map(|(t, obstacle, part)| Pick {
            id: obstacle.id.clone(),
            part,
            point: along(origin, ray, t),
        })
    }

    /// Every triangle the preview draws: faces first, then edges over them.
    pub fn vertices(&self) -> Vec<Vertex> {
        let mut out = Vec::new();
        for (obstacle, state) in &self.obstacles {
            let (face, edge) = match state {
                State::Idle => (FACE, EDGE),
                State::Ghost => ([FACE[0], FACE[1], FACE[2], 0.10], EDGE),
                State::Selected => ([FACE[0], FACE[1], FACE[2], 0.22], CHOSEN),
                State::Invalid => (WARN_FACE, WARN_EDGE),
            };
            solid(
                &mut out,
                &obstacle.shape,
                face,
                edge,
                *state == State::Invalid,
            );
            if *state == State::Selected {
                solid(&mut out, &handle(&obstacle.shape), CHOSEN, CHOSEN, false);
            }
        }
        for (region, reach) in &self.cuts {
            match region {
                Region::Box(shape) => solid(&mut out, shape, CUT_FACE, CUT_EDGE, true),
                Region::Plane { point, outward } => plane(&mut out, *point, *outward, *reach),
            }
        }
        out
    }
}

fn f32s(p: P3) -> [f32; 3] {
    p.map(|c| c as f32)
}

fn triangle(out: &mut Vec<Vertex>, corners: [P3; 3], colour: [f32; 4]) {
    out.extend(corners.map(|p| Vertex {
        position: f32s(p),
        other: f32s(p),
        side: 0.,
        colour,
    }));
}

/// A line as two triangles, widened on the screen by the shader.
fn line(out: &mut Vec<Vertex>, a: P3, b: P3, colour: [f32; 4]) {
    let corner = |at: P3, to: P3, side: f32| Vertex {
        position: f32s(at),
        other: f32s(to),
        side,
        colour,
    };
    // Seen from `b` the line runs the other way, so its sides swap.
    let (a0, a1, b0, b1) = (
        corner(a, b, 1.),
        corner(a, b, -1.),
        corner(b, a, -1.),
        corner(b, a, 1.),
    );
    out.extend([a0, a1, b0, a1, b1, b0]);
}

/// A shape's faces and edges; `crossed` marks each face corner to corner,
/// the pattern of a refused placement and of wood about to go.
fn solid(out: &mut Vec<Vertex>, shape: &Convex, face: [f32; 4], edge: [f32; 4], crossed: bool) {
    let faces = shape.faces();
    for corners in &faces {
        for k in 1..corners.len().saturating_sub(1) {
            triangle(out, [corners[0], corners[k], corners[k + 1]], face);
        }
    }
    for corners in &faces {
        for (k, &a) in corners.iter().enumerate() {
            let b = corners[(k + 1) % corners.len()];
            // Each edge belongs to two faces: draw it from one of them.
            if a < b {
                line(out, a, b, edge);
            }
        }
        if crossed && corners.len() == 4 {
            line(out, corners[0], corners[2], edge);
            line(out, corners[1], corners[3], edge);
        }
    }
}

/// A cut's plane, drawn `reach` either way from its point: hatched across,
/// with an arrow into the side that goes.
fn plane(out: &mut Vec<Vertex>, point: P3, outward: P3, reach: f64) {
    let (u, v) = basis(outward);
    let at = |s: f64, t: f64| along(along(point, u, s * reach), v, t * reach);
    let corners = [at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.)];
    triangle(out, [corners[0], corners[1], corners[2]], CUT_FACE);
    triangle(out, [corners[0], corners[2], corners[3]], CUT_FACE);
    for k in 0..4 {
        line(out, corners[k], corners[(k + 1) % 4], CUT_EDGE);
    }
    for k in -3..=3 {
        let t = f64::from(k) / 4.;
        line(
            out,
            at(-1., t),
            at(1., t),
            [CUT_EDGE[0], CUT_EDGE[1], CUT_EDGE[2], 0.45],
        );
    }
    let gone = outward.map(|c| -c);
    let tip = along(point, gone, 0.45 * reach);
    line(out, point, tip, CUT_EDGE);
    let barb = unit(cross(gone, u));
    for side in [-1., 1.] {
        let back = along(along(tip, gone, -0.12 * reach), barb, side * 0.07 * reach);
        line(out, tip, back, CUT_EDGE);
    }
}
