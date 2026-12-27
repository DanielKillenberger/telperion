//! No leaf hangs in the air at any wood level (R1 of
//! `unreal-keeps-the-twig-under-every-leaf-it-draws`).
use super::*;
use std::{collections::HashMap, ptr};
use telperion_core::math::Vec3;

const CELL: f64 = 0.05;
type Cell = [i32; 3];

fn cell(p: Vec3) -> Cell {
    [p.x, p.y, p.z].map(|v| (v / CELL).floor() as i32)
}

/// The edges of drawn wood, found by where they are.
#[derive(Default)]
struct Edges(HashMap<Cell, Vec<[Vec3; 2]>>);

impl Edges {
    fn new(positions: &[f32], indices: &[u32]) -> Self {
        let at = |i: u32| {
            let p = &positions[i as usize * 3..][..3];
            Vec3::new(f64::from(p[0]), f64::from(p[1]), f64::from(p[2]))
        };
        let mut out = Self::default();
        for t in indices.chunks_exact(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                out.add(at(a), at(b));
            }
        }
        out
    }

    fn add(&mut self, a: Vec3, b: Vec3) {
        let pieces = (a.distance(b) / CELL * 2.0).ceil().max(1.0);
        let mut last = None;
        for k in 0..=pieces as u32 {
            let here = cell(a + (b - a) * (f64::from(k) / pieces));
            if last != Some(here) {
                self.0.entry(here).or_default().push([a, b]);
                last = Some(here);
            }
        }
    }

    /// Metres from `p` to the nearest edge, 1 when none is that near.
    fn gap(&self, p: Vec3) -> f64 {
        let home = cell(p);
        let mut best = 1.0f64;
        for r in 0..(1.0 / CELL) as i32 {
            if best <= f64::from(r - 1) * CELL {
                break;
            }
            for (x, y, z) in shell(r) {
                let near = self.0.get(&[home[0] + x, home[1] + y, home[2] + z]);
                for &[a, b] in near.into_iter().flatten() {
                    let d = b - a;
                    let t = ((p - a).dot(d) / d.dot(d).max(1e-18)).clamp(0.0, 1.0);
                    best = best.min(p.distance(a + d * t));
                }
            }
        }
        best
    }
}

/// The offsets `r` cells from a cell.
fn shell(r: i32) -> impl Iterator<Item = (i32, i32, i32)> {
    let side = move || -r..=r;
    side()
        .flat_map(move |x| side().flat_map(move |y| side().map(move |z| (x, y, z))))
        .filter(move |(x, y, z)| x.abs().max(y.abs()).max(z.abs()) == r)
}

/// The finest wood's largest gap under any leaf, then every level's.
fn largest_gaps(species: &str, age: u32) -> Vec<(f64, usize, f64)> {
    let grown = season_tests::Grown::new(species, &[], age);
    let mesh = grown.seasonal();
    let mut foliage = std::mem::MaybeUninit::uninit();
    let mut finest = std::mem::MaybeUninit::uninit();
    unsafe {
        telperion_mesh_foliage(&*mesh, foliage.as_mut_ptr());
        telperion_mesh_wood(&*mesh, finest.as_mut_ptr());
        let (foliage, finest) = (foliage.assume_init(), finest.assume_init());
        let leaves = std::slice::from_raw_parts(foliage.instances, foliage.leaf_count as usize);
        let feet: Vec<Vec3> = leaves
            .iter()
            .map(|leaf| {
                Vec3::new(
                    leaf.transform[12].into(),
                    leaf.transform[13].into(),
                    leaf.transform[14].into(),
                )
            })
            .collect();
        assert!(!feet.is_empty(), "{species} has no leaves at {age}");
        let mut woods = vec![(0.0f32, finest)];
        for i in 0..telperion_mesh_wood_level_count(&*mesh) {
            let mut level = std::mem::MaybeUninit::uninit();
            let read = telperion_mesh_wood_level(&*mesh, i, level.as_mut_ptr());
            assert_eq!(read, TelperionStatus::Ok);
            let level: TelperionWoodLevel = level.assume_init();
            woods.push((level.error_m, level.wood));
        }
        woods
            .iter()
            .map(|(error, wood)| {
                let edges = Edges::new(
                    std::slice::from_raw_parts(wood.positions, wood.vertex_count as usize * 3),
                    std::slice::from_raw_parts(wood.indices, wood.index_count as usize),
                );
                let gap = feet.iter().map(|&p| edges.gap(p)).fold(0.0, f64::max);
                (f64::from(*error), wood.index_count as usize / 3, gap)
            })
            .collect()
    }
}

#[test]
fn every_wood_level_carries_every_leaf() {
    for &(_, species, _, _) in telperion_core::presets::CATALOGUE {
        let gaps = largest_gaps(species, 15);
        assert!(gaps.len() > 1, "{species} has no coarser wood");
        for &(error, triangles, gap) in &gaps {
            println!(
                "{species}: {error} m, {triangles} triangles, {:.1} mm",
                gap * 1e3
            );
            assert!(
                gap <= gaps[0].2 + error,
                "{species}: a leaf stands {gap} m from the wood drawn within {error} m"
            );
        }
    }
}

#[test]
fn a_level_past_the_last_is_refused_by_number() {
    let mesh = season_tests::Grown::new("silver-birch", &[], 8).seasonal();
    let count = unsafe { telperion_mesh_wood_level_count(&*mesh) };
    let mut level = std::mem::MaybeUninit::uninit();
    let read = unsafe { telperion_mesh_wood_level(&*mesh, count, level.as_mut_ptr()) };
    assert_eq!(read, TelperionStatus::ErrInvalidArg);
    assert_eq!(unsafe { telperion_mesh_wood_level_count(ptr::null()) }, 0);
}

/// Trees of one species share one bark map, so each seed starts it elsewhere.
#[test]
fn every_seed_starts_its_bark_elsewhere_on_the_map() {
    let starts = [1, 2].map(|seed| {
        let grown = season_tests::Grown::seeded("weeping-willow", &[], 6, seed);
        let mesh = grown.seasonal();
        let mut wood = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
        let foot = unsafe {
            assert_eq!(
                telperion_mesh_wood(&*mesh, wood.as_mut_ptr()),
                TelperionStatus::Ok
            );
            let wood = wood.assume_init();
            let uvs = std::slice::from_raw_parts(wood.uvs, wood.vertex_count as usize * 2);
            uvs.iter().step_by(2).copied().fold(f32::INFINITY, f32::min)
        };
        let [_, rise] = telperion_materials::inputs::bark_place(seed);
        assert!(
            (foot - rise).abs() < 0.01,
            "the bark starts at {foot} m, not {rise}"
        );
        foot
    });
    assert!((starts[0] - starts[1]).abs() > 0.05, "{starts:?}");
}
