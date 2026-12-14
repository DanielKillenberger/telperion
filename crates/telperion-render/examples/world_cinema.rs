//! Native RTX 3080 cinema capture (`01`–`09`) and real hardware metrics for
//! Living Forest (`living-forest-cinema-goal`, Wave 3 Child 8).
//!
//!   flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan \
//!       cargo run --profile ci -p telperion-render --example world_cinema -- <output-directory>
//!
//! Writes `<output-directory>/native.json` and `<output-directory>/stills/01..09-*.png`.
use std::path::PathBuf;
use std::time::Instant;

use serde_json::json;
use telperion_render::Gpu;

#[path = "world_cinema/clearing.rs"]
mod clearing;
#[path = "world_cinema/competition.rs"]
mod competition;
#[path = "world_cinema/grow.rs"]
mod grow;
#[path = "world_cinema/palette.rs"]
mod palette;
#[path = "world_cinema/valley.rs"]
mod valley;

use palette::{ValleyPalette, PALETTE_PATH};

const DEFAULT_TREES: usize = 1024;
const DEFAULT_WIDTH: u32 = 1920;
const DEFAULT_HEIGHT: u32 = 1080;
const DEFAULT_FLYTHROUGH_SAMPLES: usize = 130;

const CANONICAL_STILLS: [&str; 9] = [
    "stills/01-hero-opening.png",
    "stills/02-closeup-10cm-roots-bark.png",
    "stills/03-mid-fell-domino.png",
    "stills/04-post-fell-regrowth-15yr.png",
    "stills/05-spring-new-species.png",
    "stills/06-autumn-golden.png",
    "stills/07-winter-skeleton.png",
    "stills/08-storm-wind.png",
    "stills/09-1024-panorama.png",
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct CliArgs {
    out_dir: PathBuf,
    trees: usize,
    width: u32,
    height: u32,
    flythrough_samples: usize,
}

fn parse_args(args: &[String]) -> Result<CliArgs, String> {
    let mut out_dir: Option<PathBuf> = None;
    let mut trees = DEFAULT_TREES;
    let mut width = DEFAULT_WIDTH;
    let mut height = DEFAULT_HEIGHT;
    let mut flythrough_samples = DEFAULT_FLYTHROUGH_SAMPLES;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--trees" => {
                i += 1;
                trees = args
                    .get(i)
                    .ok_or("--trees expects a positive integer")?
                    .parse()
                    .map_err(|_| "--trees expects a positive integer".to_string())?;
            }
            "--width" => {
                i += 1;
                width = args
                    .get(i)
                    .ok_or("--width expects a positive integer")?
                    .parse()
                    .map_err(|_| "--width expects a positive integer".to_string())?;
            }
            "--height" => {
                i += 1;
                height = args
                    .get(i)
                    .ok_or("--height expects a positive integer")?
                    .parse()
                    .map_err(|_| "--height expects a positive integer".to_string())?;
            }
            "--flythrough-samples" => {
                i += 1;
                flythrough_samples = args
                    .get(i)
                    .ok_or("--flythrough-samples expects an integer >= 2")?
                    .parse()
                    .map_err(|_| "--flythrough-samples expects an integer >= 2".to_string())?;
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown flag: {other}"));
            }
            pos => {
                if out_dir.is_some() {
                    return Err(format!("unexpected extra argument: {pos}"));
                }
                out_dir = Some(PathBuf::from(pos));
            }
        }
        i += 1;
    }

    let out_dir = out_dir.ok_or(
        "usage: world_cinema <output-directory> [--trees N] [--width W] [--height H] [--flythrough-samples N]",
    )?;
    if trees == 0 {
        return Err("--trees must be >= 1".into());
    }
    if width == 0 || height == 0 {
        return Err("--width and --height must be > 0".into());
    }
    if flythrough_samples < 2 {
        return Err("--flythrough-samples must be >= 2".into());
    }
    Ok(CliArgs {
        out_dir,
        trees,
        width,
        height,
        flythrough_samples,
    })
}

fn mib(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn main() -> Result<(), String> {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let args = parse_args(&raw_args)?;
    let started = Instant::now();

    let palette = ValleyPalette::load()?;
    let stills_dir = args.out_dir.join("stills");
    std::fs::create_dir_all(&stills_dir).map_err(|e| e.to_string())?;

    let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
    let adapter_name = gpu.adapter.name.clone();
    let backend_name = format!("{:?}", gpu.adapter.backend);
    println!(
        "world_cinema: adapter=\"{adapter_name}\" ({backend_name}), trees={}, res={}x{}, samples={}",
        args.trees, args.width, args.height, args.flythrough_samples
    );

    // 1. Hillside clearing (stills 03 & 04 + real domino & +15y regrowth metrics).
    //    Dropped before building the full valley so only one ForestRenderer holds VRAM.
    let clearing = clearing::run_clearing(gpu.clone(), &stills_dir, (args.width, args.height))?;
    println!(
        "clearing: domino peak={:.2} deg (recovery={:.3} deg, midTilt={:.1} deg, rest={:.1} deg) | +15y leaf gain={:+.2}% ({:.2} -> {:.2} m2, shift={:+.3} m)",
        clearing.domino_max_deflection_deg,
        clearing.recovery_deg,
        clearing.mid_fall_tilt_deg,
        clearing.rest_tilt_deg,
        clearing.post_fell_leaf_area_gain_pct,
        clearing.control_leaf_area_m2,
        clearing.released_leaf_area_m2,
        clearing.crown_shift_m,
    );

    // 2. 12-species valley flythrough + cinema stills 01, 02, 05, 06, 07, 08, 09.
    let valley = valley::run_valley(
        gpu,
        &palette,
        args.trees,
        &stills_dir,
        (args.width, args.height),
        args.flythrough_samples,
    )?;

    let peak_vram_bytes = valley.peak_vram_bytes.max(clearing.peak_vram_bytes);
    let peak_vram_mib = mib(peak_vram_bytes);
    let total_wall_sec = started.elapsed().as_secs_f64();

    // Verify all 9 canonical stills were written and are non-empty.
    for rel in CANONICAL_STILLS {
        let p = args.out_dir.join(rel);
        let meta = std::fs::metadata(&p)
            .map_err(|e| format!("expected still {} missing: {e}", p.display()))?;
        if meta.len() == 0 {
            return Err(format!("still {} is empty", p.display()));
        }
    }

    let mem = valley.peak_memory;
    let report = json!({
        "treeCount": valley.tree_count,
        "speciesCount": valley.species_counts.len(),
        "palettePath": PALETTE_PATH,
        "speciesCounts": valley.species_counts,
        "adapter": adapter_name,
        "backend": backend_name,
        "resolution": [args.width, args.height],
        "flythroughSamples": valley.flythrough_samples,
        "flythrough1024P95Ms": round3(valley.flythrough_p95_ms),
        "meanGpuMs1024": round3(valley.flythrough_mean_ms),
        "flythroughP50Ms": round3(valley.flythrough_p50_ms),
        "flythroughMaxMs": round3(valley.flythrough_max_ms),
        "peakVramMiB": round3(peak_vram_mib),
        "gpuMemoryBreakdownMiB": {
            "total": round3(mib(mem.total)),
            "woodArena": round3(mib(mem.wood_arena)),
            "foliageArena": round3(mib(mem.foliage_arena)),
            "foliageResident": round3(mib(valley.foliage_resident_bytes)),
            "foliageSelector": round3(mib(valley.foliage_selector_bytes)),
            "gpuTable": round3(mib(mem.gpu_table)),
            "heroPool": round3(mib(mem.hero_pool)),
            "materialAtlas": round3(mib(mem.material_atlas)),
            "terrain": round3(mib(mem.terrain)),
            "undergrowth": round3(mib(mem.undergrowth)),
            "post": round3(mib(mem.post)),
        },
        "dominoNeighborMaxDeflectionDeg": round3(clearing.domino_max_deflection_deg),
        "recoveryDeg": round3(clearing.recovery_deg),
        "dominoMidFallTiltDeg": round3(clearing.mid_fall_tilt_deg),
        "dominoRestTiltDeg": round3(clearing.rest_tilt_deg),
        "postFellNeighborLeafAreaGainPct": round3(clearing.post_fell_leaf_area_gain_pct),
        "postFellControlLeafAreaM2": round3(clearing.control_leaf_area_m2),
        "postFellReleasedLeafAreaM2": round3(clearing.released_leaf_area_m2),
        "postFellCrownShiftM": round3(clearing.crown_shift_m),
        "stills": CANONICAL_STILLS,
        "buildWallSec": round3(valley.build_wall_sec),
        "totalWallSec": round3(total_wall_sec),
    });

    let json_path = args.out_dir.join("native.json");
    let pretty = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    std::fs::write(&json_path, format!("{pretty}\n")).map_err(|e| e.to_string())?;

    println!(
        "valley ({} trees, {} species): p95={:.2} ms, mean={:.2} ms, peakVRAM={:.2} MiB | wrote {} + 9 stills in {:.1} s",
        valley.tree_count,
        valley.species_counts.len(),
        valley.flythrough_p95_ms,
        valley.flythrough_mean_ms,
        peak_vram_mib,
        json_path.display(),
        total_wall_sec,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::presets::CATALOGUE;
    use telperion_render::landscape::landscape_specs;

    #[test]
    fn shared_palette_covers_all_12_species_and_maps_valley_stands() {
        let palette = ValleyPalette::load().expect("apps/world/palette.json loads and validates");
        for count in [256, 1024] {
            let specs = landscape_specs(count);
            let counts = palette.species_counts(&specs);
            assert_eq!(
                counts.len(),
                CATALOGUE.len(),
                "valley({count}) must place all {} shipped species, got {:?}",
                CATALOGUE.len(),
                counts
            );
            for &(_, id, _, _) in CATALOGUE {
                assert!(
                    counts.get(id).copied().unwrap_or(0) > 0,
                    "valley({count}) missing species {id}"
                );
            }
        }

        // Verify the 8 curated Hero trees showcase oak, willow, cherry, maple, and beech.
        let heroes = landscape_specs(8);
        let hero_species: Vec<&str> = heroes
            .iter()
            .enumerate()
            .map(|(i, s)| palette.species_id(s.stand, i))
            .collect();
        assert_eq!(
            hero_species,
            vec![
                "oregon-white-oak",
                "weeping-willow",
                "yoshino-cherry",
                "japanese-maple",
                "japanese-maple",
                "oregon-white-oak",
                "yoshino-cherry",
                "european-beech",
            ]
        );
    }

    #[test]
    fn cli_args_parse_positional_output_dir_and_reject_invalid_values() {
        let parsed = parse_args(&["/tmp/out".into()]).unwrap();
        assert_eq!(
            parsed,
            CliArgs {
                out_dir: PathBuf::from("/tmp/out"),
                trees: DEFAULT_TREES,
                width: DEFAULT_WIDTH,
                height: DEFAULT_HEIGHT,
                flythrough_samples: DEFAULT_FLYTHROUGH_SAMPLES,
            }
        );

        let custom = parse_args(&[
            "/tmp/small".into(),
            "--trees".into(),
            "24".into(),
            "--width".into(),
            "960".into(),
            "--height".into(),
            "540".into(),
            "--flythrough-samples".into(),
            "10".into(),
        ])
        .unwrap();
        assert_eq!(custom.trees, 24);
        assert_eq!((custom.width, custom.height), (960, 540));
        assert_eq!(custom.flythrough_samples, 10);

        assert!(parse_args(&[]).is_err());
        assert!(parse_args(&["/tmp/out".into(), "--trees".into(), "0".into()]).is_err());
        assert!(parse_args(&["/tmp/out".into(), "--width".into(), "0".into()]).is_err());
        assert!(
            parse_args(&["/tmp/out".into(), "--flythrough-samples".into(), "1".into()]).is_err()
        );
    }

    #[test]
    fn controlled_post_fell_regrowth_shows_positive_leaf_area_gain_and_clearing_shift() {
        let (gain_pct, control_m2, released_m2, shift_m) =
            clearing::measure_regrowth_competition().expect("regrowth competition succeeds");
        println!(
            "clearing +15y: control={control_m2:.3} m2, released={released_m2:.3} m2, gain={gain_pct:+.2}%, shift={shift_m:+.3} m"
        );
        assert!(
            gain_pct > 0.0,
            "expected positive +15y neighbor leaf-area gain, got {gain_pct:.2}%"
        );
        assert!(
            shift_m > 0.0,
            "expected crown shift into sunlit clearing, got {shift_m:.3} m"
        );
    }
}
