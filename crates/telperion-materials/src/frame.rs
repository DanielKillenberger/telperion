//! One local frame for each connected sheet of the shared template.
//! No placement data or tree-specific growth state enters this calculation.
use telperion_core::{
    foliage::{stalk_end, Element},
    math::Vec3,
};

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while i != parent[i] {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

#[derive(Default, Clone)]
struct Sheet {
    low: Option<(f32, Vec3, usize)>,
    high: Option<(f32, Vec3, usize)>,
    face: Vec3,
    primary_face: Vec3,
    area: f64,
    /// The area the finest level draws of it.
    primary_area: f64,
    /// Of those faces, the sum of their middles by their area, and of how far
    /// each looks along its middle.
    middle: Vec3,
    out: f64,
    sided: bool,
    /// Its ribs end at more than one point, so it has no one axis.
    forked: bool,
}

impl Sheet {
    /// Opposing faces of a closed section cancel regardless of its
    /// orientation. Use a relative tolerance for roundoff at the seam.
    fn closed(&self) -> bool {
        self.area > 0. && self.face.length() <= self.area * 1e-6
    }

    /// The surface the finest level draws whose other side is out of sight:
    /// all of a closed part, none of a flat one, and of an open one what its
    /// opening leaves. Less than nought where the hidden side is the upper.
    fn one_sided(&self) -> f64 {
        let middle = self.middle / self.primary_area.max(1e-30);
        let outward = self.out - self.primary_face.dot(middle);
        (self.primary_area - self.primary_face.length()).copysign(outward)
    }

    /// Whether a coarser level alone draws it, as a blade on one point.
    fn own(&self) -> bool {
        self.primary_area == 0. && self.low.is_some_and(|(_, _, n)| n == 1)
    }
}

fn endpoint(end: &mut Option<(f32, Vec3, usize)>, s: f32, p: Vec3) {
    match end {
        Some((old, sum, n)) if *old == s => {
            *sum += p;
            *n += 1;
        }
        Some((old, _, _)) if *old > s => {}
        _ => *end = Some((s, p, 1)),
    }
}

/// W of a blade that a coarser level alone draws: among the radial pairs, but
/// none of them, whose parts are never nought. Below nought where it has an
/// underside, and `UNDER` where it shows nothing else.
///
/// Such a blade is shaded as the parts it stands for (`turns`). A flat leaflet
/// shows as much of its underside as of its upper face, a closed needle none,
/// and a trough its outside from most directions, which is the one or the
/// other: so many of the blades show one side alone.
const BLADE: f32 = 1040.;
const UNDER: f32 = -1048.;

/// W of each blade, where such shares of them show their upper side alone and
/// their underside alone: the three kinds spread evenly.
fn blades([upper, under]: [f64; 2]) -> impl FnMut() -> f32 {
    let kinds = [(upper, BLADE), (under, UNDER), (1. - upper - under, -BLADE)];
    let mut owed = [0.; 3];
    move || {
        let mut most = 0;
        for k in 0..3 {
            owed[k] += kinds[k].0;
            if owed[k] > owed[most] {
                most = k;
            }
        }
        owed[most] -= 1.;
        kinds[most].1
    }
}

/// How each vertex's blade shows, for a renderer that draws the levels of a
/// mesh without its frames: 1 its upper side alone, 2 its underside alone, 3
/// both, where a coarser level alone draws it, and 0 on every other vertex.
pub fn flat(points: &[Vec3], uv: &[f32], triangles: &[u32], levels: &[u32]) -> Vec<u8> {
    let kind = |w: f32| [BLADE, UNDER, -BLADE].iter().position(|&b| b == w);
    let frames = frames(points, uv, triangles, levels);
    let kinds = frames.iter().map(|f| kind(f[3]));
    kinds.map(|k| k.map_or(0, |k| k as u8 + 1)).collect()
}

/// How far along its blade the foot of one that grows back past its stalk is
/// said to lie: a hundredth of a per cent. The shaders leave what lies at
/// nought standing, as a stalk does.
const FOOT: f32 = 1e-4;

/// What a leaf's template gives the shaders for every vertex: its place on its
/// blade, and what it knows of its own sheet. Behind a stalk's end the foot of
/// the blade turns with the rest of it (`FOOT`).
pub fn template(e: &Element) -> (Vec<f32>, Sheets) {
    let basal = e.basal();
    let mut coords = e.coords.clone();
    let sheets = sheets(&e.positions, &coords, &e.indices, &e.level_indices, basal);
    if basal > 0. {
        let turned = coords.as_chunks_mut::<2>().0.iter_mut().zip(&sheets.frames);
        for (on, _) in turned.filter(|(on, f)| on[0] == 0. && f[..3] != [0.; 3]) {
            on[0] = FOOT;
        }
    }
    (coords, sheets)
}

/// How much of what the finest level's parts show is their upper side alone,
/// and how much their underside alone, for a consumer that draws one blade for
/// many of them.
pub fn sides(points: &[Vec3], uv: &[f32], triangles: &[u32]) -> [f64; 2] {
    one_sided(&pieces(points, uv, triangles, &[]).0)
}

/// XYZ is the base-to-tip axis in metres. W is signed distance from
/// that axis across an open sheet or a packed radial pair for a shaft.
/// Tubular sheaths and connectors have no
/// signed surface coordinate. W = 1 with a zero axis identifies an axial
/// sheath, distinct from a degenerate or isolated LOD vertex. A sheet with
/// several tips, such as a joined fan leaf, has a zero frame: it keeps its
/// shape, for one blade's bend about one axis would tear its folds apart.
pub fn frames(points: &[Vec3], uv: &[f32], triangles: &[u32], levels: &[u32]) -> Vec<[f32; 4]> {
    sheets(points, uv, triangles, levels, 0.).frames
}

/// What every vertex of a foliage template mesh knows of its own sheet.
pub struct Sheets {
    /// The local frame `(axis.xyz, transverse_or_radial_w)`.
    pub frames: Vec<[f32; 4]>,
    /// The petiole pivot `(stalk_end.xyz, along_spray_frac)`: the place on the
    /// drawn midrib that its blade turns about.
    pub pivots: Vec<[f32; 4]>,
    /// The one direction an open sheet or a coarser level's blade faces,
    /// whatever its cup leans each vertex's normal to; zero on a shaft or
    /// connector.
    pub faces: Vec<[f32; 3]>,
}

/// `basal` is how much of each blade lies behind its stalk's end
/// (`Element::basal`).
pub fn sheets(
    points: &[Vec3],
    uv: &[f32],
    triangles: &[u32],
    levels: &[u32],
    basal: f32,
) -> Sheets {
    if uv.len() != points.len() * 2 {
        return Sheets {
            frames: vec![[0.; 4]; points.len()],
            pivots: vec![[0., 0., 0., 0.5]; points.len()],
            faces: vec![[0.; 3]; points.len()],
        };
    }
    let (sheets, of) = pieces(points, uv, triangles, levels);
    let ends = (basal > 0.).then(|| stalk_ends(points, uv, &sheets, &of, basal));
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for (i, sheet) in sheets.iter().enumerate() {
        if of[i] != i || !sheet.sided {
            continue;
        }
        if let (Some((_, lo, n)), Some((_, hi, m))) = (sheet.low, sheet.high) {
            let origin = lo / n as f64;
            let axis = hi / m as f64 - origin;
            if axis.length_squared() > 1e-14 {
                min_y = min_y.min(origin.y);
                max_y = max_y.max(origin.y);
            }
        }
    }
    let mut next = blades(one_sided(&sheets));
    let own = |i: usize| of[i] == i && sheets[i].own();
    let blade: Vec<_> = (0..points.len()).map(|i| own(i).then(&mut next)).collect();
    let span_y = if max_y > min_y + 1e-5 {
        max_y - min_y
    } else {
        0.0
    };
    let mut out_frames = Vec::with_capacity(points.len());
    let mut out_pivots = Vec::with_capacity(points.len());
    let mut faces = vec![[0.; 3]; points.len()];
    for (i, &p) in points.iter().enumerate() {
        let sheet = &sheets[of[i]];
        let (_, lo, n) = sheet.low.unwrap();
        let (_, hi, m) = sheet.high.unwrap();
        let origin = lo / n as f64;
        let axis = hi / m as f64 - origin;
        // Keep the original open sheet basis. A blade a coarser level alone
        // draws stands on one point and has its own; a distant proxy card,
        // which starts at an edge, stays rigid.
        let own = sheet.own();
        let across = axis.cross(if own { sheet.face } else { sheet.primary_face });
        if !sheet.sided && sheet.low.unwrap().0 + sheet.high.unwrap().0 > 0. {
            out_frames.push([0., 0., 0., 1.]);
            out_pivots.push([0., 0., 0., 0.5]);
            continue;
        }
        let along = if span_y > 0.0 {
            ((origin.y - min_y) / span_y).clamp(0.0, 1.0) as f32
        } else {
            0.5
        };
        let end = ends.as_ref().map_or(origin, |ends| ends[of[i]]);
        let pivot = [end.x as f32, end.y as f32, end.z as f32, along];
        let blade = blade[of[i]];
        let open = blade.is_some() || !sheet.closed();
        if sheet.sided && open && !sheet.forked && across.length_squared() >= 1e-30 {
            let face = across.cross(axis).normalized();
            faces[i] = [face.x as f32, face.y as f32, face.z as f32];
        }
        if sheet.sided && axis.length_squared() > 1e-14 && (sheet.closed() || blade.is_some()) {
            let w = blade.unwrap_or_else(|| radial_pair(axis, p - origin));
            out_frames.push([axis.x as f32, axis.y as f32, axis.z as f32, w]);
            out_pivots.push(pivot);
            continue;
        }
        if sheet.forked || across.length_squared() < 1e-30 {
            out_frames.push([0.; 4]);
            out_pivots.push([0., 0., 0., 0.5]);
            continue;
        }
        out_frames.push([
            axis.x as f32,
            axis.y as f32,
            axis.z as f32,
            (p - origin).dot(across.normalized()) as f32,
        ]);
        out_pivots.push(pivot);
    }
    Sheets {
        frames: out_frames,
        pivots: out_pivots,
        faces,
    }
}

/// Where each piece meets its stalk, at its first vertex's place.
fn stalk_ends(
    points: &[Vec3],
    uv: &[f32],
    sheets: &[Sheet],
    of: &[usize],
    basal: f32,
) -> Vec<Vec3> {
    let mut blades = vec![Vec::new(); points.len()];
    let vertices = points.iter().zip(uv.as_chunks::<2>().0).zip(of);
    for ((&p, &on), &i) in vertices {
        blades[i].push((p, on));
    }
    let base = |sheet: &Sheet| sheet.low.map_or(Vec3::ZERO, |(_, sum, n)| sum / n as f64);
    let ends = sheets.iter().map(base).zip(blades);
    ends.map(|(base, blade)| stalk_end(base, blade, basal))
        .collect()
}

/// How much of what the finest level's parts show is their upper side alone,
/// and how much their underside alone.
fn one_sided(sheets: &[Sheet]) -> [f64; 2] {
    let (mut sides, mut shown) = ([0.; 2], 1e-30);
    for s in sheets.iter().filter(|s| s.sided) {
        let one = s.one_sided();
        sides[usize::from(one < 0.)] += one.abs();
        shown += s.primary_area + s.primary_face.length();
    }
    sides.map(|s| s / shown)
}

/// How open the finest level's parts are: the share of their surface left when
/// opposing faces cancel, nought of a closed shaft and one of a flat sheet.
fn openness(sheets: &[Sheet]) -> f64 {
    let sided = || sheets.iter().filter(|s| s.sided);
    let facing: f64 = sided().map(|s| s.primary_face.length()).sum();
    facing / f64::max(sided().map(|s| s.primary_area).sum(), 1e-30)
}

/// The connected pieces of an element, each at its first vertex's place, and
/// that place for every vertex.
fn pieces(
    points: &[Vec3],
    uv: &[f32],
    triangles: &[u32],
    levels: &[u32],
) -> (Vec<Sheet>, Vec<usize>) {
    let mut parent: Vec<_> = (0..points.len()).collect();
    // Mid-distance sprays have their own shaft vertices. Join the rings of
    // every level so even a coarse-only ring follows its two endpoints.
    for tri in triangles.chunks_exact(3).chain(levels.chunks_exact(3)) {
        let a = root(&mut parent, tri[0] as usize);
        for &i in &tri[1..] {
            let b = root(&mut parent, i as usize);
            parent[b] = a;
        }
    }
    let mut sheets = vec![Sheet::default(); points.len()];
    for (i, &p) in points.iter().enumerate() {
        let sheet = &mut sheets[root(&mut parent, i)];
        endpoint(&mut sheet.low, -uv[2 * i], p);
        endpoint(&mut sheet.high, uv[2 * i], p);
        sheet.sided |= uv[2 * i + 1] != 0.;
    }
    for (i, &[a, b, c]) in triangles
        .as_chunks::<3>()
        .0
        .iter()
        .chain(levels.as_chunks::<3>().0)
        .enumerate()
    {
        let p = points[a as usize];
        let sheet = &mut sheets[root(&mut parent, a as usize)];
        let face = (points[b as usize] - p).cross(points[c as usize] - p);
        if i < triangles.len() / 3 {
            sheet.primary_face += face;
            sheet.primary_area += face.length();
            let middle = (p + points[b as usize] + points[c as usize]) / 3.;
            sheet.middle += middle * face.length();
            sheet.out += face.dot(middle);
        }
        sheet.face += face;
        sheet.area += face.length();
    }
    for (i, &p) in points.iter().enumerate() {
        let sheet = &mut sheets[root(&mut parent, i)];
        let (low, lo, k) = sheet.low.unwrap();
        let (high, hi, n) = sheet.high.unwrap();
        if uv[2 * i] == high && low + high > 0. && uv[2 * i + 1] == 0. {
            let tip = hi / n as f64;
            let reach = (tip - lo / k as f64).length_squared();
            sheet.forked |= (p - tip).length_squared() > 1e-6 * reach;
        }
    }
    let of = (0..points.len()).map(|i| root(&mut parent, i)).collect();
    (sheets, of)
}

/// How far out the unit normals of the blades that coarser levels alone draw
/// turn toward their edges: as far as the finest level's own faces turn round
/// their parts. A flat blade would take more of a low sun than the round
/// needle or the cupped leaflet it stands for. Zero at every other vertex.
pub fn turns(points: &[Vec3], uv: &[f32], triangles: &[u32], levels: &[u32]) -> Vec<Vec3> {
    if uv.len() != points.len() * 2 {
        return vec![Vec3::ZERO; points.len()];
    }
    let (sheets, of) = pieces(points, uv, triangles, levels);
    // Over all directions a closed part's outline is half the surface it shows.
    // A flat one may come out a rounding error more open than one.
    let turn = openness(&sheets).clamp(0.5, 1.).acos().tan();

    let turned = |(i, p): (usize, &Vec3)| {
        let sheet = &sheets[of[i]];
        if !sheet.sided || !sheet.own() {
            return Vec3::ZERO;
        }
        let (Some((_, base, _)), Some((_, tip, m))) = (sheet.low, sheet.high) else {
            return Vec3::ZERO;
        };
        let side = (tip / m as f64 - base).cross(sheet.face);
        let across = (*p - base).dot(side);
        if uv[2 * i + 1] == 0. || side.length_squared() < 1e-30 {
            return Vec3::ZERO;
        }
        side.normalized() * turn.copysign(across)
    };
    points.iter().enumerate().map(turned).collect()
}

// Two signed five-bit components in units of 1/128 of the shaft length.
// 1024..2047 are exact even in Unreal half-precision UVs. Only the small
// *change* in girth uses this approximation. The source prism stays intact.
fn radial_pair(axis: Vec3, offset: Vec3) -> f32 {
    let n = axis.normalized();
    let x = n
        .cross(if n.z.abs() < 0.9 { Vec3::Z } else { Vec3::X })
        .normalized();
    let y = n.cross(x);
    let pack = |v| {
        (offset.dot(v) * 128. / axis.length())
            .round()
            .clamp(-15., 15.)
            + 16.
    };
    (1024. + pack(x) + 32. * pack(y)) as f32
}

#[cfg(test)]
mod stalk_end_tests;

#[test]
fn translated_spray_and_sheath() {
    let mut points = Vec::new();
    let mut uv = Vec::new();
    let mut triangles = Vec::new();
    for (i, y) in [0., 0.16, 0.25].into_iter().enumerate() {
        points.extend([
            Vec3::new(0., y, 0.),
            Vec3::new(0.025, y + 0.01, 0.),
            Vec3::new(0.05, y, 0.),
        ]);
        uv.extend([0., 0., 0.5, if i == 2 { 0. } else { 1. }, 1., 0.]);
        triangles.extend([3 * i as u32, 3 * i as u32 + 1, 3 * i as u32 + 2]);
    }
    let f = frames(&points, &uv, &triangles, &[]);
    assert_eq!(f[0..3], f[3..6]);
    assert_eq!(f[1][0], 0.05);
    assert_eq!(f[1][3].abs(), 0.01);
    assert_eq!(f[6..], [[0., 0., 0., 1.]; 3]);
    assert_eq!(
        crate::cpu::variation::shaft_offset(f[7], 0.5, [0.3, 0.7], 1.),
        [0.; 3]
    );
}

#[test]
fn as_many_blades_show_one_side_as_the_parts_do() {
    // A trough of two faces at right angles, open upward: its upper side is
    // inside. Turned over, it is outside; a flat sheet has neither.
    let y = Vec3::Y * 0.1;
    let edge = |x, z| Vec3::new(x, 0.05, z);
    let shares = |rise: f64, turned: bool| {
        let points = [Vec3::ZERO, edge(-0.01, rise), edge(0.01, rise), y];
        let uv = [0., 0., 0.5, -1., 0.5, 1., 1., 0.];
        let finest = match turned {
            false => [0, 3, 1, 0, 2, 3],
            true => [0, 1, 3, 0, 3, 2],
        };
        one_sided(&pieces(&points, &uv, &finest, &[]).0)
    };
    let hidden = (1. - f64::sqrt(0.5)) / (1. + f64::sqrt(0.5));
    let near = |a: [f64; 2], b: [f64; 2]| (0..2).all(|k| (a[k] - b[k]).abs() < 1e-9);
    assert!(near(shares(0.01, false), [0., hidden]));
    assert!(near(shares(0.01, true), [hidden, 0.]));
    assert!(near(shares(0., false), [0., 0.]));

    let laid = |shares| {
        let mut next = blades(shares);
        (0..100).map(|_| next()).collect::<Vec<f32>>()
    };
    let count =
        |shares| [BLADE, UNDER, -BLADE].map(|w| laid(shares).iter().filter(|l| **l == w).count());
    assert_eq!(count([1., 0.]), [100, 0, 0]);
    assert_eq!(count([0., 0.]), [0, 0, 100]);
    assert_eq!(count([0.25, 0.25]), [25, 25, 50]);
    // Spread over the shoot, not laid at one end of it.
    let first = laid([0.25, 0.25])[..8].to_vec();
    assert_eq!(first.iter().filter(|w| **w == BLADE).count(), 2);
}

#[test]
fn a_blade_has_no_girth_to_vary() {
    let vary = |w| crate::cpu::variation::shaft_offset([0., 0.1, 0., w], 0.5, [0.3, 0.7], 1.);
    let [x, _, z] = vary(BLADE);
    let [near, far] = [16. + 32. * 15., 16. + 32. * 17.].map(|pair| vary(1024. + pair));
    assert!((2. * x - near[0] - far[0]).abs() < 1e-6 && (2. * z - near[2] - far[2]).abs() < 1e-6);
    assert_eq!([-BLADE, UNDER].map(vary), [[0.; 3]; 2]);
}

#[test]
fn a_coarser_blade_turns_as_far_as_the_finest_faces_do() {
    // A trough as steep as it is wide, and a flat blade over it for a level.
    let y = Vec3::Y;
    let (l, r) = (Vec3::new(-0.01, 0.05, 0.01), Vec3::new(0.01, 0.05, 0.01));
    let flat = |v: Vec3| Vec3::new(v.x, v.y, 0.0);
    let points = [
        Vec3::ZERO,
        l,
        r,
        y * 0.1,
        Vec3::ZERO,
        flat(l),
        flat(r),
        y * 0.1,
    ];
    let uv = [0., 0., 0.5, -1., 0.5, 1., 1., 0.].repeat(2);
    let level = [4, 6, 5, 5, 6, 7];
    let turned = |finest: &[u32]| turns(&points, &uv, finest, &level);
    // Two faces at forty-five degrees keep cos 45 of their area together.
    let trough = turned(&[0, 3, 1, 0, 2, 3]);
    assert_eq!(trough[..5], [Vec3::ZERO; 5]);
    assert_eq!(trough[7], Vec3::ZERO);
    assert!(
        (trough[5] - Vec3::new(-1., 0., 0.)).length() < 1e-6,
        "{:?}",
        trough[5]
    );
    assert!((trough[6] - Vec3::new(1., 0., 0.)).length() < 1e-6);
    // One closed round shows twice its outline, and its edges turn by sixty.
    let closed = turned(&[0, 3, 1, 0, 2, 3, 0, 1, 3, 0, 3, 2]);
    assert!((closed[6] - Vec3::new(3_f64.sqrt(), 0., 0.)).length() < 1e-6);
}

#[test]
fn a_blade_over_flat_parts_does_not_turn() {
    // Some of these tilts sum to more than their own surface by a rounding error.
    let uv = [0., 0., 0.5, -1., 0.5, 1., 1., 0.].repeat(2);
    for k in 0..100 {
        let (sin, cos) = (0.03 * f64::from(k)).sin_cos();
        let across = Vec3::new(cos, 0., sin) * 0.01;
        let sheet = [
            Vec3::ZERO,
            Vec3::Y * 0.05 - across,
            Vec3::Y * 0.05 + across * 3.,
            Vec3::Y * 0.1,
        ];
        let points = [sheet, sheet].concat();
        for t in turns(&points, &uv, &[0, 3, 1, 0, 2, 3], &[4, 6, 5, 5, 6, 7]) {
            assert!(t.length() < 1e-6, "tilt {k}: {t:?}");
        }
    }
}

#[test]
fn a_sheet_with_several_tips_keeps_its_shape() {
    // Two folded fingers off one base, then the same with one tip.
    let sheet = |tips: [f64; 2]| {
        let at = |x, y, z| Vec3::new(x, y, z);
        let (a, b) = (at(tips[0], 1., 0.), at(tips[1], 1., 0.));
        let ribs = [at(-0.2, 0.5, 0.), at(0.2, 0.5, 0.)];
        let points = [Vec3::ZERO, ribs[0], at(0., 0.5, 0.1), ribs[1], a, b];
        let uv = [0., 0., 0.5, 0., 0.5, 0.75, 0.5, 0., 1., 0., 1., 0.];
        frames(&points, &uv, &[0, 2, 1, 0, 3, 2, 1, 2, 4, 2, 3, 5], &[])
    };
    assert_eq!(sheet([-0.4, 0.4]), [[0.; 4]; 6]);
    assert!(sheet([0., 0.]).iter().all(|f| f[1] == 1.));
}

#[test]
fn spruce_keeps_closed_shaft_axis() {
    use telperion_core::{pipeline::executor, presets::Preset};
    let p = Preset::from_id("norway-spruce").unwrap().parameters();
    let mesh = executor::element(p.element).unwrap();
    use crate::cpu::variation::{pigment, shaft_offset, shaft_seed};
    let mut points = mesh.positions.clone();
    let count = points.len();
    points.extend(
        mesh.positions
            .iter()
            .map(|p| Vec3::new(p.y + 0.1, -p.x, p.z)),
    );
    let uv = mesh.coords.repeat(2);
    // Second shaft is present only at a coarser detail level.
    let second: Vec<_> = mesh.indices.iter().map(|i| *i + count as u32).collect();
    let f = frames(&points, &uv, &mesh.indices, &second);
    let seed = [0.25, 0.625];
    let shifted = |i: usize| shaft_offset(f[i], uv[2 * i], seed, 1.);
    assert!(f[0][1] > 0.017 && f[count][0] > 0.017);
    let tip = mesh
        .coords
        .chunks_exact(2)
        .position(|uv| uv[0] == 1.)
        .unwrap();
    let d = shifted(tip);
    assert!(d[1].abs() > 1e-6 && d[0].abs() > 1e-6);
    assert_eq!(shaft_offset(f[tip], 1., seed, 0.), [0.; 3]);
    assert_eq!(shifted(0), [0.; 3]);
    assert_eq!(shifted(count), [0.; 3]);
    assert_ne!(shifted(1), shifted(3), "girth");
    for base in [0, count] {
        // The authored curl tilts the shaft. Compare the projection on
        // the actual shaft, not on a world coordinate.
        let [x, y, z, _] = f[base];
        let n = Vec3::new(x as f64, y as f64, z as f64).normalized();
        let axial = |i| {
            let [a, b, c] = shifted(i);
            n.dot(Vec3::new(a as f64, b as f64, c as f64))
        };
        for i in (1..tip).step_by(5) {
            // Both copies of the seam and all four face edges use one
            // frame per position even with opposing shading normals.
            assert_eq!(shifted(base + i), shifted(base + i + 4));
            for j in 0..5 {
                assert_eq!(shaft_seed(f[base + i + j], seed), shaft_seed(f[base], seed));
                assert!((axial(base + i + j) - axial(base + i)).abs() < 1e-9);
            }
        }
    }
    let a = shaft_seed(f[0], seed);
    let b = shaft_seed(f[count], seed);
    assert_ne!(a, b);
    assert_ne!(d[1], shifted(count + tip)[0]);
    let tone = |k| pigment([0.12, 0.35, 0.08], [0.5, 0.], k, 0.8, 0.54);
    assert_ne!(tone(a), tone(b));
    assert_ne!(shaft_seed([0., 0.08, 0., 0.01], seed), seed);
    assert_eq!(shaft_seed([0., 0., 0., 0.], seed), seed);
}
