//! One local frame for each connected sheet of the shared template.
//! No placement data or tree-specific growth state enters this calculation.
use telperion_core::math::Vec3;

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
    sided: bool,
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

/// XYZ is the base-to-tip axis in metres. W is signed distance from
/// that axis across an open sheet or a packed radial pair for a shaft.
/// Tubular sheaths and connectors have no
/// signed surface coordinate. W = 1 with a zero axis identifies an axial
/// sheath, distinct from a degenerate or isolated LOD vertex.
pub fn frames(points: &[Vec3], uv: &[f32], triangles: &[u32], levels: &[u32]) -> Vec<[f32; 4]> {
    sheets(points, uv, triangles, levels).frames
}

/// What every vertex of a foliage template mesh knows of its own sheet.
pub struct Sheets {
    /// The local frame `(axis.xyz, transverse_or_radial_w)`.
    pub frames: Vec<[f32; 4]>,
    /// The petiole pivot `(origin.xyz, along_spray_frac)`.
    pub pivots: Vec<[f32; 4]>,
    /// The one direction an open sheet faces, whatever its cup leans each
    /// vertex's normal to; zero on a shaft or connector.
    pub faces: Vec<[f32; 3]>,
}

pub fn sheets(points: &[Vec3], uv: &[f32], triangles: &[u32], levels: &[u32]) -> Sheets {
    if uv.len() != points.len() * 2 {
        return Sheets {
            frames: vec![[0.; 4]; points.len()],
            pivots: vec![[0., 0., 0., 0.5]; points.len()],
            faces: vec![[0.; 3]; points.len()],
        };
    }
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
        }
        sheet.face += face;
        sheet.area += face.length();
    }
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for (i, sheet) in sheets.iter().enumerate() {
        if parent[i] != i || !sheet.sided {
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
    let span_y = if max_y > min_y + 1e-5 {
        max_y - min_y
    } else {
        0.0
    };
    let mut out_frames = Vec::with_capacity(points.len());
    let mut out_pivots = Vec::with_capacity(points.len());
    let mut faces = vec![[0.; 3]; points.len()];
    for (i, &p) in points.iter().enumerate() {
        let sheet = &sheets[root(&mut parent, i)];
        let (_, lo, n) = sheet.low.unwrap();
        let (_, hi, m) = sheet.high.unwrap();
        let origin = lo / n as f64;
        let axis = hi / m as f64 - origin;
        // Keep the original open sheet basis and leave distant proxy cards rigid.
        let across = axis.cross(sheet.primary_face);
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
        let pivot = [origin.x as f32, origin.y as f32, origin.z as f32, along];
        // Opposing faces of a closed section cancel regardless of its
        // orientation. Use a relative tolerance for roundoff at the seam.
        if sheet.sided
            && sheet.area > 0.
            && axis.length_squared() > 1e-14
            && sheet.face.length() <= sheet.area * 1e-6
        {
            let w = radial_pair(axis, p - origin);
            out_frames.push([axis.x as f32, axis.y as f32, axis.z as f32, w]);
            out_pivots.push(pivot);
            continue;
        }
        if across.length_squared() < 1e-30 {
            out_frames.push([0.; 4]);
            out_pivots.push([0., 0., 0., 0.5]);
            continue;
        }
        let face = across.cross(axis).normalized();
        faces[i] = [face.x as f32, face.y as f32, face.z as f32];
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
