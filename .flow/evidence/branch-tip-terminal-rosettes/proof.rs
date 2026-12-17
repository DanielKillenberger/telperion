// Copy into crates/telperion-render/examples as rosette_proof.rs on each revision.
// Run from this evidence directory with arguments before or after, then case IDs.
// No IDs runs the shipped catalogue. Compare SHA-256 lines with diff.
use serde_json::Value;
use std::{
    io::Write,
    process::{Command, Stdio},
};
use telperion_core::{mesh, params, presets::CATALOGUE};
use telperion_render::*;

fn sha(write: impl FnOnce(&mut std::process::ChildStdin)) -> String {
    let mut cmd = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    write(cmd.stdin.as_mut().unwrap());
    let output = cmd.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()[..64].into()
}

fn main() {
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    eprintln!("{}", gpu.adapter.name);
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    r.set_figure(false);
    let cases: Value =
        serde_json::from_str(&std::fs::read_to_string("probes.json").unwrap()).unwrap();
    let phase = std::env::args().nth(1).unwrap();
    let mut ids: Vec<_> = std::env::args().skip(2).collect();
    if ids.is_empty() {
        ids = CATALOGUE.iter().skip(1).map(|p| p.1.to_string()).collect();
    }
    for id in ids {
        let name = id.trim_end_matches("-seed7");
        let row = &cases[name];
        let mut f = params::by_identity(row[0].as_str().unwrap_or(name)).unwrap();
        if let Some(edits) = row[1].as_object() {
            let mut value = params::metadata(&f);
            for (k, x) in edits {
                *value.pointer_mut(k).unwrap() = x.clone();
            }
            if let Some(s) = value.pointer_mut("/canopy/branchRosette") {
                *s = serde_json::json!(
                    std::env::var("STRENGTH").map_or(1., |s| s.parse::<f64>().unwrap())
                );
            }
            f = params::parse(&value).unwrap();
        }
        if id != name {
            f.skeleton.seed = 7;
        }
        eprintln!("{phase} {id} age {} seed {}", f.age, f.skeleton.seed);
        let m = mesh::drawn(&f).unwrap();
        let start = std::time::Instant::now();
        let cpu = mesh::build(&f).unwrap();
        eprintln!(
            "CPU {:?} runs {} leaves {}",
            start.elapsed(),
            m.curve.runs.len(),
            m.foliage_instances()
        );
        let wood = sha(|w| {
            for c in &cpu.wood.as_ref().unwrap().chunks {
                for b in [
                    bytemuck::cast_slice(&c.positions),
                    bytemuck::cast_slice(&c.normals),
                    bytemuck::cast_slice(&c.coords),
                    &c.sky_visibility,
                    bytemuck::cast_slice(&c.indices),
                ] {
                    w.write_all(b).unwrap();
                }
            }
        });
        let leaves = sha(|w| {
            for a in [&cpu, &m] {
                for f in std::iter::once(&a.foliage).chain(a.organ.iter()) {
                    write!(w, "{:?}{:?}", f.element, f.instances.reference).unwrap();
                    w.write_all(bytemuck::cast_slice(&f.instances.leaves))
                        .unwrap();
                    w.write_all(&f.instances.sky_visibility).unwrap();
                }
            }
        });
        if !row.is_null() {
            assert_eq!(cpu.foliage.instances, m.foliage.instances);
            std::fs::write(
                format!("raw/{phase}-{id}.words"),
                bytemuck::cast_slice(&m.foliage.instances.leaves),
            )
            .unwrap();
        }
        drop(cpu);
        r.submit(&m).unwrap();
        r.set_family(&f);
        let b = r.bounds().unwrap();
        let path = format!("raw/{id}-bounds");
        if phase == "before" {
            std::fs::write(
                &path,
                format!(
                    "{} {} {} {} {} {}",
                    b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z
                ),
            )
            .unwrap();
        }
        let coords: Vec<f64> = std::fs::read_to_string(path)
            .unwrap()
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        let mut bounds = b;
        bounds.min = telperion_core::math::Vec3::new(coords[0], coords[1], coords[2]);
        bounds.max = telperion_core::math::Vec3::new(coords[3], coords[4], coords[5]);
        for i in 0..if row.is_null() && name != "date-palm" {
            1
        } else {
            2
        } {
            let cam = shot_pose(
                bounds,
                1.,
                GROUND_REACH,
                &Shot {
                    fill: if i == 0 { 0.75 } else { 1.95 },
                    target_height: if i == 0 { 0.5 } else { 0.79 },
                    azimuth: 115.,
                    elevation: 8.,
                    ..Shot::default()
                },
            );
            let still = render(&mut r, &cam, 1024, 1024).unwrap();
            assert!(still.has_subject());
            write_png(
                std::path::Path::new(&format!("raw/{phase}-{id}-{i}.png")),
                &still,
            )
            .unwrap();
            println!(
                "{id} {i} {wood} {leaves} {}",
                sha(|w| w.write_all(&still.rgba).unwrap())
            );
        }
    }
}
