//! A row through a tapered shoot, measured against the same shoot at
//! physical width. Keep the actual pairing of an own and a gathered twig.
use crate::{
    material_atlas::test_gpu, render, Camera, ForestRenderer, ForestTier, Gpu, Renderer, SceneRow,
    Still, TierPolicy, TreePlacement, STILL_FORMAT,
};
use std::{cell::Cell, sync::Arc};
use telperion_core::{math::Vec3, surface::Curve};

#[path = "../../tests/twig_coverage/shoot.rs"]
mod shoot;
use shoot::{camera, shoot};

thread_local! {
    static PHYSICAL: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn reference(source: String) -> String {
    if !PHYSICAL.get() {
        return source;
    }
    // Remove the sample minimum before emission, independently of the
    // packed coverage and the readback used by the actual page.
    let changed = source.replace(
        "let stroke = max(radius, least / max(pixels, 1e-6));",
        "let stroke = radius;",
    );
    assert_ne!(changed, source);
    changed
}

const SIZE: u32 = 512;
const PPM: f64 = 160.;
const FRAMES: usize = 12;
type Rows = Vec<f64>;

fn read(still: &Still, offsets: &[f64], ppm: f64, follow: bool) -> Rows {
    let mut rows = Vec::new();
    for x in offsets {
        for row in 10..ppm as usize - 5 {
            let centre = (256.0 + ppm * x + (row as f64 + 0.5) * 0.12).floor() as usize;
            let light = |i| {
                let at = 4 * ((255 - row) * SIZE as usize + i);
                still.rgba[at..at + 3]
                    .iter()
                    .map(|&v| {
                        let c = f64::from(v) / 255.;
                        if c <= 0.04045 {
                            c / 12.92
                        } else {
                            ((c + 0.055) / 1.055).powf(2.4)
                        }
                    })
                    .sum::<f64>()
                    / 3.
            };
            // In wind track the shoot in its own lane. Its neighbours
            // are 49.76 pixels away. Outside wind keep the old centre.
            let value = |col| {
                let at = 4 * ((255 - row) * SIZE as usize + col);
                still.rgba[at..at + 3]
                    .iter()
                    .map(|&v| i32::from(v))
                    .sum::<i32>()
            };
            let centre = if follow {
                (centre - 18..=centre + 18)
                    .max_by_key(|&i| value(i - 5) + value(i + 5) - 2 * value(i))
                    .unwrap()
            } else {
                centre
            };
            if !PHYSICAL.get() {
                let bg = (value(centre - 5) + value(centre + 5)) / 2;
                let width = (centre - 2..=centre + 2)
                    .filter(|&i| bg - value(i) > 20)
                    .count();
                assert!(width <= 2);
            }
            let sky = 0.5 * (light(centre - 5) + light(centre + 5));
            rows.push((centre - 2..=centre + 2).map(|i| sky - light(i)).sum());
        }
    }
    rows
}

// Two different 16-position lattices with four samples per draw.
#[derive(Clone, Copy)]
enum Draw {
    Page,
    First,
    Second,
}
impl Draw {
    fn rows(
        self,
        offsets: &[f64],
        ppm: f64,
        follow: bool,
        mut render: impl FnMut([f32; 2]) -> Still,
    ) -> Rows {
        let slope = match self {
            Self::Page => return read(&render([0.; 2]), offsets, ppm, follow),
            Self::First => 7,
            Self::Second => 5,
        };
        let mut sum = vec![0.; offsets.len() * (ppm as usize - 15)];
        for i in 0..16 {
            let phase = [i, (i * slope) % 16].map(|v| (v as f32 - 7.5) / 16.);
            let rows = read(&render(phase), offsets, ppm, follow);
            for (total, light) in sum.iter_mut().zip(rows) {
                *total += light / 16.;
            }
        }
        sum
    }
}

fn compare(mut draw: impl FnMut(Draw) -> Vec<Rows>, moving: bool) {
    let page = draw(Draw::Page);
    PHYSICAL.set(true);
    let a = draw(Draw::First);
    let b = draw(Draw::Second);
    PHYSICAL.set(false);
    for (pose, ((aa, bb), rr)) in a.iter().zip(&b).zip(&page).enumerate() {
        let noise = aa
            .iter()
            .zip(bb)
            .map(|(x, y)| (x - y).abs())
            .fold(0., f64::max);
        let mut worst = 0_f64;
        let mut missing = 0;
        for ((x, y), r) in aa.iter().zip(bb).zip(rr) {
            let want = (x + y) / 2.;
            missing += usize::from(want > 0. && *r <= 0.);
            worst = worst.max((want - r).abs());
        }
        eprintln!("pose {pose}, blank {missing}, spread {noise:.4}, most {worst:.4}");
        // At most two occupied pixels. Allow one sRGB code at each of
        // their two endpoints (sky and wood), even at white.
        assert_eq!(missing, 0);
        assert!(worst <= noise + 4. * 0.009);
    }
    if moving {
        let mut excess = 0_f64;
        for row in 0..page[0].len() {
            let jump = |frames: &[Rows]| {
                frames
                    .windows(2)
                    .map(|pair| (pair[1][row] - pair[0][row]).abs())
                    .fold(0., f64::max)
            };
            excess = excess.max(jump(&page) - jump(&a).max(jump(&b)));
        }
        eprintln!("largest excess jump {excess:.5}");
        assert!(excess <= 0.);
    }
}

fn scene(wind: f64) -> SceneRow {
    SceneRow {
        wind_strength: wind,
        ..Default::default()
    }
}

#[test]
fn studio_tapers_in_the_light() {
    let Some(gpu) = test_gpu() else { return };
    for radius in [0.00075, 0.0003] {
        let (family, mesh) = shoot(radius);
        compare(
            |draw| {
                // Studio normally shares already compiled curve variants
                // between renders on one device. The control needs its own.
                let mut device = gpu.clone();
                device.curve = Default::default();
                let mut hero = Renderer::new(device, STILL_FORMAT);
                hero.set_scene(scene(0.));
                hero.set_family(&family);
                hero.submit(&mesh).unwrap();
                [(2., 0.), (0.4, 3.5 * 0.311)]
                    .map(|(distance, x)| {
                        let mut cam = camera(distance);
                        cam.position.x -= x;
                        cam.target.x -= x;
                        draw.rows(&[x], PPM, false, |offset| {
                            hero.scene.pixel_offset = offset;
                            render(&mut hero, &cam, SIZE, SIZE).unwrap()
                        })
                    })
                    .into()
            },
            false,
        );
    }
}

fn streamed(gpu: &Gpu, tip_radius: f64, wind: f64, draw: Draw, moving: bool) -> Vec<Rows> {
    let (family, mesh) = shoot(tip_radius);
    let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    forest.set_scene(scene(wind));
    forest.set_tier_policy(TierPolicy {
        max_heroes: 8,
        forced: Some(ForestTier::Hero),
        ..Default::default()
    });
    let offsets = std::array::from_fn::<_, 8, _>(|i| (i as f64 - 3.5) * 0.311);
    let mut coarse = mesh.clone();
    coarse.curve = Curve::of_runs(mesh.curve.points[..2].to_vec(), vec![mesh.curve.runs[0]]);
    for x in offsets {
        let id = forest
            .add_tree_streaming(
                &coarse,
                &family,
                TreePlacement::new(Vec3::new(x, 0.0, 0.0), 0.0),
            )
            .unwrap();
        forest.submit_hero_mesh(id, Arc::new(mesh.clone())).unwrap();
    }
    let frame = forest.frame("twigs", (SIZE, SIZE));
    for _ in 0..16 {
        forest.draw(&camera(2.0), (SIZE, SIZE), frame.target());
    }

    if moving {
        return (0..FRAMES)
            .map(|step| {
                // In the stronger gust the rightmost tip leaves a 2 m
                // view. Keep the same pixels per metre and frame the
                // swaying shoots from further back.
                let (distance, aim) = if wind > 0.1 { (12., 0.18) } else { (2., 0.) };
                let mut cam = camera(distance);
                let pan = step as f64 / (PPM * (FRAMES - 1) as f64);
                cam.position.x += aim + pan;
                cam.target.x += aim + pan;
                forest.set_wind_time(1. + step as f32 / 30.);
                let places = offsets.map(|x| x - pan);
                draw.rows(&places, PPM, wind > 0., |o| {
                    forest.scene.pixel_offset = o;
                    forest.render(&cam, SIZE, SIZE).unwrap()
                })
            })
            .collect();
    }
    let mut readings = Vec::new();
    for distance in [8., 2., 0.4] {
        if distance == 8. && tip_radius != 0.00075 {
            continue;
        }
        let mut cam = camera(distance);
        let ppm = if distance == 8. { 65. } else { PPM };
        cam.field_of_view = 2.0 * (256.0 / (ppm * distance)).atan().to_degrees();
        readings.push(draw.rows(&offsets, ppm, false, |o| {
            forest.scene.pixel_offset = o;
            forest.render(&cam, SIZE, SIZE).unwrap()
        }));
    }
    readings
}

#[test]
fn eight_streamed_shoots_are_connected() {
    let Some(gpu) = test_gpu() else { return };
    for tip in [0.00075, 0.0003] {
        compare(|draw| streamed(&gpu, tip, 0., draw, false), false);
    }
}

#[test]
fn rows_during_a_slow_pan_in_calm_and_wind() {
    let Some(gpu) = test_gpu() else { return };
    for wind in [0., 0.1, 0.44] {
        compare(|draw| streamed(&gpu, 0.0003, wind, draw, true), true);
    }
}
