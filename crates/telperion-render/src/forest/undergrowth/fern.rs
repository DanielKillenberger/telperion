//! The floor's fern: the engine's own male fern, of the smaller growth, read
//! once as points (`male-fern.bin`, from `male-fern.json` by `tests::read`).
//! Each living frond is its midrib's curve, as wide as its leaflets reach, and
//! each leaflet the engine's leaflet where it stands on it.
use super::{
    blades::{jitter, Blade, Knot, Part},
    mesh::cross,
};

/// The knots along a midrib and a leaflet.
const MIDRIB: usize = 5;
const OUTLINE: usize = 4;
/// What one of the file's numbers is worth: metres of a frond, of a leaflet's
/// outline, and shares.
const METRES: f32 = 1.0 / 16384.0;
const FINE: f32 = 1.0 / 262_144.0;
const SHARE: f32 = 1.0 / 32767.0;

/// How far it stands in the ground, as the grass does: its fronds leave the
/// stock some centimetres up.
const SUNK: f32 = 0.05;

struct Numbers<'a>(std::slice::ChunksExact<'a, u8>);

impl Numbers<'_> {
    fn next(&mut self) -> f32 {
        let pair = self.0.next().expect("the fern's file is whole");
        f32::from(i16::from_le_bytes([pair[0], pair[1]]))
    }

    fn three(&mut self, worth: f32) -> [f32; 3] {
        std::array::from_fn(|_| self.next() * worth)
    }
}

struct Leaflet {
    along: f32,
    /// From its foot to its tip as long as the outline is one, and its face.
    axis: [f32; 3],
    face: [f32; 3],
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn length(a: [f32; 3]) -> f32 {
    dot(a, a).sqrt()
}

fn unit(a: [f32; 3]) -> [f32; 3] {
    let long = length(a).max(1e-9);
    a.map(|c| c / long)
}

/// `a` without what of it goes along `way`.
fn across(a: [f32; 3], way: [f32; 3]) -> [f32; 3] {
    let share = dot(a, way) / dot(way, way).max(1e-12);
    std::array::from_fn(|k| a[k] - share * way[k])
}

/// The fern's fronds and then its leaflets, those first that show from
/// farthest off; how far apart a frond's pairs stand and how wide one is.
pub(in crate::forest) fn fern() -> (Vec<Blade>, [f32; 2]) {
    let mut file = Numbers(include_bytes!("male-fern.bin").chunks_exact(2));
    let outline: [[f32; 2]; OUTLINE] =
        std::array::from_fn(|_| [file.next() * FINE, file.next() * FINE]);
    let long = file.next() * FINE;
    let fronds = file.next() as u32;
    let mut blades = Vec::new();
    let mut leaflets = Vec::new();
    let (mut apart, mut wide) = (0.0, 0.0);
    for i in 0..fronds {
        let radius = file.next() * FINE;
        let line: Vec<[f32; 3]> = (0..MIDRIB)
            .map(|_| file.three(METRES))
            .map(|[x, y, z]| [x, y - SUNK, z])
            .collect();
        let count = file.next() as usize;
        let borne: Vec<Leaflet> = (0..count)
            .map(|_| Leaflet {
                along: file.next() * SHARE,
                axis: file.three(METRES),
                face: file.three(SHARE),
            })
            .collect();
        let hint = 0.7 + 0.3 * jitter(i, 24);
        let frond = midrib(&line, &borne, radius, long, hint);
        let first = borne.first().map_or(1.0, |leaflet| leaflet.along);
        let whole: f32 = line
            .windows(2)
            .map(|w| length([0, 1, 2].map(|k| w[1][k] - w[0][k])))
            .sum();
        apart += whole * (1.0 - first) * 2.0 / count.max(1) as f32;
        let mut sides = [0u8; 2];
        for leaflet in &borne {
            let knot = frond.at(leaflet.along);
            let side = usize::from(dot(leaflet.axis, knot.side) > 0.0);
            // Every second one of a side comes first.
            let comes = sides[side] % 2;
            sides[side] += 1;
            let blade = blade(leaflet, knot.at, &outline, long, hint, comes);
            wide += blade.knots.iter().map(|k| k.half).fold(0.0, f32::max) * 2.0;
            leaflets.push((comes, blade));
        }
        blades.push(frond);
    }
    wide /= leaflets.len().max(1) as f32;
    leaflets.sort_by_key(|(comes, _)| *comes);
    blades.extend(leaflets.into_iter().map(|(_, blade)| blade));
    (blades, [apart / fronds.max(1) as f32, wide])
}

fn blade(
    leaflet: &Leaflet,
    foot: [f32; 3],
    outline: &[[f32; 2]; OUTLINE],
    long: f32,
    hint: f32,
    comes: u8,
) -> Blade {
    let size = length(leaflet.axis);
    let side = unit(cross(leaflet.axis, leaflet.face));
    let knots = outline.iter().enumerate().map(|(k, [half, lift])| {
        let t = long * k as f32 / (OUTLINE - 1) as f32;
        Knot {
            at: std::array::from_fn(|c| {
                foot[c] + leaflet.axis[c] * t + leaflet.face[c] * lift * size
            }),
            half: half * size,
            side,
        }
    });
    let along = leaflet.along;
    let hint = hint * (0.8 + 0.3 * along);
    Blade {
        knots: knots.collect(),
        fold: 0.0,
        rise: [along, along + 0.06],
        hint: [hint, 1.05 * hint],
        part: Part::Leaflet { comes },
    }
}

fn midrib(line: &[[f32; 3]], borne: &[Leaflet], radius: f32, long: f32, hint: f32) -> Blade {
    let last = line.len() - 1;
    let knot = |k: usize| {
        let (a, b) = (line[k.saturating_sub(1)], line[(k + 1).min(last)]);
        let way: [f32; 3] = std::array::from_fn(|c| b[c] - a[c]);
        let t = k as f32 / last as f32;
        // The leaflets about it, those nearest the most.
        let near = 0.7 / last as f32;
        let share = |leaflet: &Leaflet| (1.0 - (leaflet.along - t).abs() / near).max(0.0);
        let level = unit(cross(way, [0.0, 1.0, 0.0]));
        let mut side = [0.0f32; 3];
        let (mut reach, mut sum) = (0.0, 0.0);
        for leaflet in borne {
            let out = across(leaflet.axis, way);
            let sign = if dot(out, level) > 0.0 { 1.0 } else { -1.0 };
            let share = share(leaflet);
            side = std::array::from_fn(|c| side[c] + sign * share * out[c]);
            reach += share * length(out) * long;
            sum += share;
        }
        let bare = k == 0 || k == last || sum <= 0.0;
        Knot {
            at: line[k],
            half: if bare { 0.0 } else { reach / sum },
            side: if sum > 0.0 {
                unit(across(side, way))
            } else {
                level
            },
        }
    };
    Blade {
        knots: (0..=last).map(knot).collect(),
        fold: 0.12,
        rise: [0.0, 1.0],
        hint: [0.8 * hint, 1.1 * hint],
        part: Part::Midrib { radius },
    }
}

#[cfg(test)]
mod tests {
    use telperion_core::{
        foliage::withered,
        math::Vec3,
        mesh::{self, TreeMesh},
        params,
    };

    use super::*;

    fn grown() -> TreeMesh {
        let family = params::saved::read(include_bytes!("male-fern.json")).unwrap();
        mesh::drawn(&family).unwrap()
    }

    fn apart(a: Vec3, b: Vec3) -> f64 {
        (a - b).length()
    }

    /// Where along `line` the point nearest `p` is, and how far off.
    fn nearest(line: &[Vec3], p: Vec3) -> (f64, f64) {
        let whole: f64 = line.windows(2).map(|w| apart(w[0], w[1])).sum();
        let (mut best, mut gone) = ((0.0, f64::MAX), 0.0);
        for w in line.windows(2) {
            let way = w[1] - w[0];
            let u = ((p - w[0]).dot(way) / way.length_squared().max(1e-12)).clamp(0.0, 1.0);
            let off = apart(p, w[0] + way * u);
            if off < best.1 {
                best = ((gone + u * way.length()) / whole, off);
            }
            gone += way.length();
        }
        best
    }

    fn at(line: &[Vec3], share: f64) -> Vec3 {
        let whole: f64 = line.windows(2).map(|w| apart(w[0], w[1])).sum();
        let mut left = share * whole;
        for w in line.windows(2) {
            let long = apart(w[0], w[1]);
            if left <= long {
                return w[0] + (w[1] - w[0]) * (left / long.max(1e-12));
            }
            left -= long;
        }
        line[line.len() - 1]
    }

    /// The living fronds of `fern` above the floor, as the file has them.
    fn read(fern: &TreeMesh) -> Vec<u8> {
        let mut file = Vec::new();
        let mut put = |value: f64, worth: f32| {
            let number = (value / f64::from(worth)).round();
            assert!(
                number.abs() <= 32767.0,
                "{value} is past what the file holds"
            );
            file.extend_from_slice(&(number as i16).to_le_bytes());
        };
        let (curve, leaves) = (&fern.curve, &fern.foliage.instances);
        let points = &fern.foliage.element.positions;
        let long = points.iter().map(|p| p.y).fold(0.0, f64::max);
        for k in 0..OUTLINE {
            // The outline there, between the rows of the leaflet's own points.
            let t = long * k as f64 / (OUTLINE - 1) as f64;
            let near = |p: &&Vec3| 1.0 - (p.y - t).abs() / (0.2 * long);
            let sum: f64 = points.iter().map(|p| near(&p).max(0.0)).sum();
            let lift = points.iter().map(|p| near(&p).max(0.0) * p.z).sum::<f64>() / sum;
            let rows = points.iter().filter(|p| near(p) > 0.0);
            let half = rows
                .map(|p| p.x.abs() * near(&p).min(1.0))
                .fold(0.0, f64::max);
            put(
                if k == 0 || k == OUTLINE - 1 {
                    0.0
                } else {
                    half
                },
                FINE,
            );
            put(lift, FINE);
        }
        put(long, FINE);
        let fronds: Vec<(f64, Vec<Vec3>)> = (curve.runs.iter())
            .filter(|run| !run.trunk && !run.dead)
            .map(|run| {
                let own = &curve.points[run.first as usize..(run.first + run.count) as usize];
                let above = own.iter().filter(|p| p.centre.y > -0.05);
                (run.largest_radius, above.map(|p| p.centre).collect())
            })
            .collect();
        let mut borne = vec![Vec::new(); fronds.len()];
        for leaf in leaves.leaves.iter().filter(|&&leaf| !withered(leaf)) {
            let m = leaves.reference.unpack(*leaf).map(f64::from);
            let foot = Vec3::new(m[12], m[13], m[14]);
            // One the engine draws at no size.
            if Vec3::new(m[4], m[5], m[6]).length() < 1e-3 {
                continue;
            }
            let on = |(i, (_, line)): (usize, &(f64, Vec<Vec3>))| (i, nearest(line, foot));
            let (i, (along, off)) = (fronds.iter().enumerate().map(on))
                .min_by(|a, b| a.1 .1.total_cmp(&b.1 .1))
                .unwrap();
            assert!(off < 0.01, "a leaflet {off} m off every frond");
            borne[i].push((along, [m[4], m[5], m[6]], [m[8], m[9], m[10]]));
        }
        put(fronds.len() as f64, 1.0);
        for ((radius, line), borne) in fronds.iter().zip(&mut borne) {
            put(*radius, FINE);
            for k in 0..MIDRIB {
                let p = at(line, k as f64 / (MIDRIB - 1) as f64);
                [p.x, p.y, p.z].into_iter().for_each(|c| put(c, METRES));
            }
            borne.sort_by(|a, b| a.0.total_cmp(&b.0));
            put(borne.len() as f64, 1.0);
            for (along, axis, face) in borne {
                put(*along, SHARE);
                axis.iter().for_each(|&c| put(c, METRES));
                let size = face.iter().map(|c| c * c).sum::<f64>().sqrt().max(1e-9);
                face.iter().for_each(|c| put(c / size, SHARE));
            }
        }
        file
    }

    /// `FERN=<file>` writes the points anew.
    #[test]
    fn the_floors_fern_is_the_engines_own() {
        let fern = grown();
        let file = read(&fern);
        if let Ok(path) = std::env::var("FERN") {
            std::fs::write(path, &file).unwrap();
            return;
        }
        let kept = include_bytes!("male-fern.bin");
        assert_eq!(kept.len(), file.len());
        let number = |pair: &[u8]| i32::from(i16::from_le_bytes([pair[0], pair[1]]));
        for (i, (a, b)) in kept.chunks_exact(2).zip(file.chunks_exact(2)).enumerate() {
            let off = (number(a) - number(b)).abs();
            assert!(
                off <= 1,
                "the engine grows another fern: number {i} is {off} off"
            );
        }
    }

    #[test]
    fn its_midribs_and_leaflets_lie_on_the_grown_ferns() {
        let (blades, [apart, wide]) = fern();
        assert!((0.005..0.05).contains(&apart) && (0.005..0.05).contains(&wide));
        let grown = grown();
        let lines: Vec<Vec<Vec3>> = (grown.curve.runs.iter())
            .map(|run| {
                let own = run.first as usize..(run.first + run.count) as usize;
                grown.curve.points[own].iter().map(|p| p.centre).collect()
            })
            .collect();
        let mut most = 0.0f64;
        for blade in blades
            .iter()
            .filter(|b| matches!(b.part, Part::Midrib { .. }))
        {
            for i in 0..=64 {
                let p = blade.at(i as f32 / 64.0).at.map(f64::from);
                let p = Vec3::new(p[0], p[1] + f64::from(SUNK), p[2]);
                let off = lines.iter().map(|line| nearest(line, p).1);
                most = most.max(off.fold(f64::MAX, f64::min));
            }
        }
        assert!(most < 0.03, "a midrib lies {most} m off");
    }
}
