//! Trees that a list names, each by its place, species, seed and age, as the
//! climate placed them on the planet. Grown several at a time, oldest first.
use super::{
    export,
    pack::Packed,
    scene::{self, Spec, NAMES},
};
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::Path,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
    time::Instant,
};
use telperion_core::math::Vec3;

/// The list's trees, and of each whether a visitor comes near enough to need
/// it as a real tree: all are, where the list does not say.
fn read(list: &str) -> Result<Vec<(Spec, bool)>, String> {
    scene::PINE.store(true, Ordering::Relaxed);
    let text = fs::read_to_string(list).map_err(|e| format!("{list}: {e}"))?;
    let all: Value = serde_json::from_str(&text).map_err(|e| format!("{list}: {e}"))?;
    let trees = all["trees"].as_array().ok_or("no trees in the list")?;
    let real = |t: &Value| t["real"].as_bool().unwrap_or(true);
    trees.iter().map(|t| Ok((spec(t)?, real(t)))).collect()
}

fn spec(t: &Value) -> Result<Spec, String> {
    let number = |key: &str| t[key].as_f64().ok_or_else(|| format!("no {key} in {t}"));
    let preset = t["preset"].as_str().unwrap_or("");
    let species = match preset {
        "oregon-white-oak" => 0,
        "silver-birch" => 1,
        "european-beech" => 2,
        "scots-pine" => 3,
        _ => return Err(format!("{preset} is not among the four species")),
    };
    let seed = number("seed")? as u32;
    Ok(Spec {
        species,
        seed,
        age: number("age")?,
        pos: Vec3::new(number("x")?, number("foot")?, number("z")?),
        yaw: scene::rand01(seed, 3) * std::f64::consts::TAU,
    })
}

/// Hands every tree to one of `threads` workers, oldest first, and stops at
/// the first that fails.
fn each(
    specs: &[Spec],
    threads: usize,
    work: impl Fn(usize, &Spec) -> Result<(), String> + Sync,
) -> Result<(), String> {
    let mut order: Vec<usize> = (0..specs.len()).collect();
    order.sort_by(|&a, &b| specs[b].age.total_cmp(&specs[a].age));
    let next = AtomicUsize::new(0);
    let failed = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                while let Some(&i) = order.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if let Err(e) = work(i, &specs[i]) {
                        next.store(order.len(), Ordering::Relaxed);
                        *failed.lock().unwrap() = Some(format!("tree {i}, {:?}: {e}", specs[i]));
                    }
                }
            });
        }
    });
    failed.into_inner().unwrap().map_or(Ok(()), Err)
}

/// Grows every `every`th tree, counted from the oldest, and writes a line of
/// what it cost and holds.
pub fn sizes(list: &str, every: usize, threads: usize, out: &Path) -> Result<(), String> {
    let mut specs: Vec<Spec> = read(list)?.into_iter().map(|t| t.0).collect();
    specs.sort_by(|a, b| b.age.total_cmp(&a.age));
    let specs: Vec<Spec> = specs.into_iter().step_by(every).collect();
    let mut file = fs::File::create(out).map_err(|e| e.to_string())?;
    writeln!(file, "species,seed,age,height,leaves,points,flowers,s").map_err(|e| e.to_string())?;
    let file = Mutex::new(file);
    each(&specs, threads, |_, spec| {
        let start = Instant::now();
        let (_, mesh) = scene::grow(spec)?;
        let line = format!(
            "{},{},{},{:.1},{},{},{},{:.2}",
            NAMES[spec.species],
            spec.seed,
            spec.age,
            mesh.bounds.max.y,
            mesh.foliage.instances.len(),
            mesh.curve.points.len(),
            mesh.organ.as_ref().map_or(0, |o| o.instances.len()),
            start.elapsed().as_secs_f64(),
        );
        println!("{line}");
        writeln!(file.lock().unwrap(), "{line}").map_err(|e| e.to_string())
    })
}

/// Writes the list's trees for the other renderer, with the sums of exactly
/// those trees. One that nobody comes near leaves only its sums: its entry
/// says that it has no leaves and no wood on disk.
pub fn run(list: &str, dir: &Path, threads: usize) -> Result<(), String> {
    let (specs, real): (Vec<Spec>, Vec<bool>) = read(list)?.into_iter().unzip();
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let start = Instant::now();
    let kinds = export::kinds(dir)?;
    let gathered = Mutex::new((vec![Value::Null; specs.len()], Packed::default(), [0; 4]));
    each(&specs, threads, |i, spec| {
        let near = real[i];
        let name = format!("tree-{i}");
        let mut one = export::tree(dir, &name, i as u32, spec, &kinds[spec.species], near)?;
        one.entry["real"] = json!(near);
        let mut all = gathered.lock().unwrap();
        let (entries, sums, totals) = &mut *all;
        entries[i] = one.entry;
        sums.add(i as u16, one.sums);
        if near {
            totals.iter_mut().zip(one.counts).for_each(|(t, c)| *t += c);
        }
        Ok(())
    })?;
    let (trees, sums, totals) = gathered.into_inner().unwrap();
    let manifest = json!({ "species": kinds, "trees": trees, "sums": sums.write(dir)? });
    fs::write(dir.join("stand.json"), manifest.to_string()).map_err(|e| e.to_string())?;
    println!(
        "{} trees; written {} leaves, {} wood points, {} and {} groups; {:.1} s",
        trees.len(),
        totals[0],
        totals[1],
        totals[2],
        totals[3],
        start.elapsed().as_secs_f64(),
    );
    Ok(())
}
