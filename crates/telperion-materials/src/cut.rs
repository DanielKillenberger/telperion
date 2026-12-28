//! What a cut face's shaders read beside its mesh, as the numbers they take:
//! the look of a species' wood, where a face stands, and its tool's finest marks
//! (`timber.wgsl`, `cut_tool.wgsl`).
use telperion_core::{
    material::MaterialParams,
    surface::{Curve, Saw},
    tree::CutFace,
};

/// The wood's look: `Timber`'s `sap`, `heart`, `bast` and `grain`.
pub fn look(m: &MaterialParams) -> [f32; 16] {
    let rows = [
        [
            m.sapwood_red,
            m.sapwood_green,
            m.sapwood_blue,
            m.latewood_darkness,
        ],
        [
            m.heartwood_red,
            m.heartwood_green,
            m.heartwood_blue,
            m.latewood_share,
        ],
        [m.bast_red, m.bast_green, m.bast_blue, m.cut_bark_share],
        [m.ring_pores, m.wood_rays, m.pith_radius, 0.0],
    ];
    narrow(rows)
}

fn narrow(rows: [[f64; 4]; 4]) -> [f32; 16] {
    let mut out = [0.0; 16];
    for (to, from) in out.iter_mut().zip(rows.as_flattened()) {
        *to = *from as f32;
    }
    out
}

/// A saw's plane, its limb, and where its tool's marks are laid out from.
pub fn place(saw: &Saw) -> [f32; 16] {
    let (n, axis, at, from) = (saw.plane.normal, saw.axis, saw.centre, saw.origin);
    narrow([
        [n.x, n.y, n.z, saw.plane.offset],
        [axis.x, axis.y, axis.z, f64::from(saw.years)],
        [at.x, at.y, at.z, saw.radius],
        [from.x, from.y, from.z, saw.breadth],
    ])
}

/// The tool's finest marks, as `CutTool` has them after `origin` and `breadth`.
pub fn marks(saw: &Saw) -> [f32; 9] {
    let tool = &saw.tool;
    let nicks = if tool.chip > 0.0 { 0.00025 } else { 0.0 };
    let [cos, sin] = saw.way();
    let numbers = [
        tool.stroke,
        tool.stroke_spacing,
        tool.stroke_radius,
        nicks,
        cos,
        sin,
        saw.pivot(),
        saw.turn(),
        saw.splay(),
    ];
    numbers.map(|v| v as f32)
}

/// How much the limb a saw ended thins in a metre.
pub fn taper(curve: &Curve, saw: &Saw) -> f32 {
    let run = &curve.runs[saw.run as usize];
    let last = (run.first + run.count - 1) as usize;
    let [a, b] = [&curve.points[last - 1], &curve.points[last]];
    let taper = (a.radius - b.radius) / a.centre.distance(b.centre).max(1e-6);
    taper.clamp(0.0, 0.1) as f32
}

/// Numbers of a face's row before its years (`three_cut.wgsl`).
pub const ROW: usize = 36;

/// Writes down what the shaders read of the face `saw` left of a limb of
/// `limbs`: its row in `table`, which starts with the wood's `look`, and its
/// years behind it. Where the row starts.
pub fn row(table: &mut Vec<f32>, limbs: &Curve, saw: &Saw, face: &CutFace) -> usize {
    let start = table.len();
    // A number of thirty-two bits is two a float holds.
    let halves = |v: u32| [(v & 0xffff) as f32, (v >> 16) as f32];
    let years = (start + ROW) as f32;
    table.extend(place(saw));
    table.extend(marks(saw));
    table.extend(halves(saw.seed));
    table.extend(halves(face.wood));
    let (sawn, count) = (face.sawn as f32, face.rings.len() as f32);
    table.extend([taper(limbs, saw), years, sawn, count, face.heartwood]);
    table.resize(start + ROW, 0.0);
    table.extend(&face.rings);
    // A row starts at a whole vector.
    table.resize(table.len().next_multiple_of(4), 0.0);
    start
}
