//! The brush frames (`gpu-twig-brush-flex` R4): the oak's longest twig seen
//! side-on at rest, pressed down by a brush, whipping back past its limb
//! after release, and at rest again, bare and in leaf. `twig` is a 0.6 m
//! sphere on its tip, which bends no limb; `stroke` is Studio's row down
//! the pointer's ray,
//! which bends the boughs as well. Written to the directory `TWIG_FRAMES`
//! names, with what the solver says of the twig beside each frame.
use std::{fmt::Write, path::PathBuf};

use telperion_core::{math::Vec3, mesh, presets::Preset};

use crate::{
    hero_pose, render, write_png, Camera, Contact, Gpu, Renderer, Still, View, GROUND_REACH,
    STILL_FORMAT,
};

use super::{LimbPose, WindSolver};

const SIZE: (u32, u32) = (1280, 800);
/// Steps a brush is held for, and the most a tree is given to come to rest.
const HELD: usize = 60;
const PATIENCE: usize = 3600;

fn f3(v: Vec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}

fn v3(v: [f32; 3]) -> Vec3 {
    Vec3::new(v[0].into(), v[1].into(), v[2].into())
}

/// The lever the rest point `p` turns on past its limb's own wood: from
/// the nearest point of the limb's chord, less the limb's core.
fn lever(pose: &LimbPose, core: f32, p: Vec3) -> Vec3 {
    let (dir, base) = (v3([pose.dir[0], pose.dir[1], pose.dir[2]]), &pose.base_rest);
    let rel = p - v3([base[0], base[1], base[2]]);
    let len = 1.0 / f64::from(base[3].max(1e-6));
    let out = rel - dir * rel.dot(dir).clamp(0.0, len);
    out * (1.0 - f64::from(core) / out.length()).max(0.0)
}

/// The twig the frames watch, where it rests and the limb that carries it.
#[derive(Clone, Copy)]
struct Twig {
    limb: u32,
    rest: Vec3,
}

impl Twig {
    /// Where the solver draws it, and where its limb's pose alone would.
    fn drawn(&self, solver: &WindSolver) -> (Vec3, Vec3) {
        let rest = f3(self.rest);
        let flexed = solver
            .deform(self.limb, rest)
            .expect("a limb of the tree")
            .0;
        let posed = solver.poses()[self.limb as usize].deform(rest).0;
        (v3(flexed), v3(posed))
    }
}

struct Sequence {
    name: &'static str,
    camera: Camera,
    brush: Vec<Contact>,
}

fn changed(a: &Still, b: &Still) -> usize {
    let pixels = a.rgba.chunks_exact(4).zip(b.rgba.chunks_exact(4));
    pixels.filter(|(x, y)| x != y).count()
}

#[test]
#[ignore = "evidence: writes the brush frames to the directory TWIG_FRAMES names"]
fn brush_frames() {
    let out = PathBuf::from(std::env::var("TWIG_FRAMES").expect("TWIG_FRAMES names a directory"));
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 20.0;
    let tree = mesh::drawn(&oak).unwrap();
    let hero = hero_pose(tree.bounds, SIZE.0 as f64 / SIZE.1 as f64, GROUND_REACH);

    // The twig whose lever reaches furthest level, which a push down turns most.
    let mut solver = WindSolver::default();
    let leaves = Some(&tree.foliage.instances);
    solver.set_tree(&tree.curve, tree.motion, tree.bounds, leaves, None);
    let level = |v: Vec3| v.x.hypot(v.z);
    let (mut twig, mut arm) = (None, Vec3::ZERO);
    for (run, r) in tree.curve.runs.iter().enumerate().filter(|(_, r)| !r.root) {
        let limb = solver.run_to_limb()[run];
        let (pose, core) = (
            &solver.poses()[limb as usize],
            solver.twigs()[limb as usize].core,
        );
        for point in tree.curve.run_points(r) {
            let reach = lever(pose, core, point.centre);
            if level(reach) > level(arm) {
                (twig, arm) = (
                    Some(Twig {
                        limb,
                        rest: point.centre,
                    }),
                    reach,
                );
            }
        }
    }
    let twig = twig.expect("the oak has twigs");
    let push = f3(Vec3::Y * -8.0);
    // Seen side-on from outside the crown, its lever across the picture.
    let middle = (tree.bounds.min + tree.bounds.max) * 0.5;
    let side = arm.cross(Vec3::Y).normalized();
    let side = if level(twig.rest + side - middle) > level(twig.rest - side - middle) {
        side
    } else {
        side * -1.0
    };
    let target = twig.rest - arm * 0.5;
    let from = |back: f64| Camera {
        position: target + side * back,
        target,
        near: 0.05,
        ..hero
    };
    // Studio's brush (`limb-poke.ts`): spheres of 17% of the tree's extent
    // down the eye's ray through the twig, three quarters of a radius apart.
    let size = tree.bounds.max - tree.bounds.min;
    let radius = 0.17 * size.x.max(size.y).max(size.z);
    let ray = side * -1.0;
    let (a, b) = (tree.bounds.min - twig.rest, tree.bounds.max - twig.rest);
    let mid = (a.dot(ray) + b.dot(ray)) / 2.0;
    let span = (ray.x * size.x).abs() + (ray.y * size.y).abs() + (ray.z * size.z).abs();
    let steps = (span / (0.75 * radius)).ceil().max(1.0) as usize;
    let stroke = (0..=steps).map(|i| {
        let at = twig.rest + ray * (mid + span * (i as f64 / steps as f64 - 0.5));
        Contact::new(f3(at), radius as f32, push).unwrap()
    });
    let sequences = [
        Sequence {
            name: "twig",
            camera: from(2.6),
            brush: vec![Contact::new(f3(twig.rest), 0.6, push).unwrap()],
        },
        Sequence {
            name: "stroke",
            camera: from(7.0),
            brush: stroke.collect(),
        },
    ];
    println!(
        "the twig rests at {:?} on limb {}, its lever {:.2} m; the stroke is {} spheres of {radius:.2} m",
        f3(twig.rest),
        twig.limb,
        arm.length(),
        steps + 1,
    );

    let mut report = String::new();
    for (sequence, view) in sequences
        .iter()
        .flat_map(|s| [(s, View::Bare), (s, View::Whole)])
    {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            println!("inconclusive: no device");
            return;
        };
        let mut renderer = Renderer::new(gpu, STILL_FORMAT);
        renderer.submit(&tree).unwrap();
        renderer.set_family(&oak);
        renderer.set_view(view);
        let mut step = 0usize;
        let mut rest: Option<Still> = None;
        let mut shoot = |renderer: &mut Renderer, step: usize, frame: &str| {
            let still = render(renderer, &sequence.camera, SIZE.0, SIZE.1).unwrap();
            let name = format!("{}-{view:?}-{frame}.png", sequence.name).to_lowercase();
            write_png(&out.join(&name), &still).unwrap();
            let (flexed, posed) = twig.drawn(&renderer.wind);
            let down = Vec3::Y * -100.0;
            let whip = renderer
                .wind
                .twigs()
                .iter()
                .map(|t| t.whip.iter().map(|w| w * w).sum::<f32>().sqrt());
            writeln!(
                report,
                "{name}: step {step}, twig moved {:.1} cm down the push ({:.1} cm of it its \
                 own flex past its limb), {} limbs bent, {} impulse slots, most lag {:.3} rad, \
                 {} pixels off the rest frame",
                (flexed - twig.rest).dot(down),
                (flexed - posed).dot(down),
                (renderer.wind.poses().iter())
                    .filter(|p| p.bend != [0.0; 4])
                    .count(),
                renderer.wind.twig_contacts().count(),
                whip.fold(0.0, f32::max),
                rest.as_ref().map_or(0, |r| changed(r, &still)),
            )
            .unwrap();
            rest.get_or_insert(still);
        };
        let advance = |renderer: &mut Renderer, step: &mut usize| {
            *step += 1;
            renderer.set_wind_time(*step as f32 / 60.0);
        };
        // The wood's first frames settle its vertex budget (fn-258).
        for _ in 0..3 {
            render(&mut renderer, &sequence.camera, SIZE.0, SIZE.1).unwrap();
        }
        shoot(&mut renderer, step, "1-rest");
        renderer.set_contacts(&sequence.brush);
        for _ in 0..HELD {
            advance(&mut renderer, &mut step);
        }
        shoot(&mut renderer, step, "2-peak");
        // Released, the twig springs back; the frame is where it stands
        // furthest past its limb on the other side.
        renderer.set_contacts(&[]);
        let past = |renderer: &Renderer| {
            let (flexed, posed) = twig.drawn(&renderer.wind);
            (flexed - posed).dot(Vec3::Y)
        };
        let mut last = past(&renderer);
        for _ in 0..PATIENCE {
            advance(&mut renderer, &mut step);
            let now = past(&renderer);
            if last > 0.0 && now < last {
                break;
            }
            last = now;
        }
        shoot(&mut renderer, step, "3-rebound");
        for _ in 0..PATIENCE {
            if !renderer.wind_touched() {
                break;
            }
            advance(&mut renderer, &mut step);
        }
        assert!(!renderer.wind_touched(), "the tree comes to rest");
        shoot(&mut renderer, step, "4-settled");
    }
    std::fs::write(out.join("frames.txt"), &report).unwrap();
    print!("{report}");
}
