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
/// that axis across the sheet. Tubular sheaths and connectors have no
/// signed surface coordinate. W = 1 with a zero axis identifies an axial
/// sheath, distinct from a degenerate or isolated LOD vertex.
pub fn frames(points: &[Vec3], uv: &[f32], triangles: &[u32]) -> Vec<[f32; 4]> {
    if uv.len() != points.len() * 2 {
        return vec![[0.; 4]; points.len()];
    }
    let mut parent: Vec<_> = (0..points.len()).collect();
    for tri in triangles.chunks_exact(3) {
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
    for &[a, b, c] in triangles.as_chunks::<3>().0 {
        let p = points[a as usize];
        sheets[root(&mut parent, a as usize)].face +=
            (points[b as usize] - p).cross(points[c as usize] - p);
    }
    points
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let sheet = &sheets[root(&mut parent, i)];
            let (_, lo, n) = sheet.low.unwrap();
            let (_, hi, m) = sheet.high.unwrap();
            let origin = lo / n as f64;
            let axis = hi / m as f64 - origin;
            let across = axis.cross(sheet.face);
            if !sheet.sided && sheet.low.unwrap().0 + sheet.high.unwrap().0 > 0. {
                return [0., 0., 0., 1.];
            }
            if across.length_squared() < 1e-30 {
                return [0.; 4];
            }
            [
                axis.x as f32,
                axis.y as f32,
                axis.z as f32,
                (p - origin).dot(across.normalized()) as f32,
            ]
        })
        .collect()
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
    let f = frames(&points, &uv, &triangles);
    assert_eq!(f[0..3], f[3..6]);
    assert_eq!(f[1][0], 0.05);
    assert_eq!(f[1][3].abs(), 0.01);
    assert_eq!(f[6..], [[0., 0., 0., 1.]; 3]);
}
