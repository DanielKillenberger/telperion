use telperion_core::{mesh, params, presets::Preset};
fn main() {
    let name = std::env::args().nth(1).unwrap();
    let mut f = if name == "rosemary" {
        params::overlay(
            &Preset::EuropeanBeech.parameters(),
            &serde_json::from_str(include_str!("../tests/rosemary.json")).unwrap(),
        )
        .unwrap()
    } else {
        Preset::from_id(&name).unwrap().parameters()
    };
    f.age = std::env::args().nth(2).unwrap().parse().unwrap();
    f.skeleton.seed = 101;
    let start = std::time::Instant::now();
    let m = mesh::build(&f).unwrap();
    let us = start.elapsed().as_micros();
    std::hint::black_box(&m);
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let rss = status
        .lines()
        .find(|s| s.starts_with("VmHWM:"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    println!("{name} {us} {rss}");
}
