# Creek growth from seed

The native benchmark grows the 153 trees from `landscape_specs(153)` independently, including 74 Norway spruces. The live forest includes competition between neighbours. [#515](https://github.com/DanielKillenberger/telperion/pull/515) uses planting overrides that leave 34 spruces. The measured gains apply only to independent native growth. We claim no improvement in browser timing or images.

## Where work repeats

The baseline is b223e200fb47a37bfd54ec76b59d65a61e7bf9cd. The first run under build load used 55.42 CPU seconds in growth, 49.71 of them in the 74 spruces. The earlier study on the trial branch (09b6685a9, detail-on-request/GROWING.md) reported 51 and 45 seconds. Neither single reading decides the gain.

In a separate instrumented run of all 74 spruces, 3,175 annual bends accompanied 17,786 proposals. Each probe marked every bearer with added shoots and each parent of new wood, then propagated the marks to the root in reverse index order. 99,084,675 marks against 114,651,959 live existing sections plus 14,087,411 new sections leave little scope for skipping whole subtrees relative to the base solve. Only two probes made no marks. The marks are potential changes relative to the base, not a count of differences between adjacent probes. Timers inside that run summed to 7.77 seconds in section solves and 10.27 seconds in bending across four threads (elapsed intervals, including scheduling). Bending reads the new geometry and load each year and runs unchanged.

- Share the stress coefficient and its reciprocal across a solve. Disassembly of the baseline showed division inside each mechanical call. Skip dormant deposit calculations and clearing two vectors whose slots are all overwritten. Accumulators and storage still start clear.
- Delay transporting a shoot's side until a turn, a lateral bud or the final record needs it. Only the heading enters a trial tip. A paired bud still turns at its own height and the committed side follows both rotations in order.

## Reproduction

Use the same Linux host and four physical CPUs in both checkouts. Use separate clean target directories for the baseline and the verified candidate below. Save the [driver](#cpu-driver) as `target/creek.rs` in each checkout after the Cargo build and before running rustc.

```sh
cargo build -j4 --profile ci -p telperion-render
rustc -O --edition 2021 -L dependency=target/ci/deps \
  --extern telperion_core=$(ls target/ci/deps/libtelperion_core-*.rlib) \
  --extern telperion_render=target/ci/libtelperion_render.rlib \
  target/creek.rs -o target/creek
taskset -c 12-15 target/creek
```

Each of four threads grows every fourth tree of landscape_specs(153) using the fly-through preset, slope adjustment, age and seed. Sum the thread CPU seconds around GrowthSession::begin and grow_to by stand. The last line gives elapsed seconds including family preparation, output and thread scheduling. Compare the same two binaries in alternating order. Pass an existing empty directory as the sole argument for separate byte checks and compare directories with diff -qr. Saving the carried tree is outside the CPU interval and inside that run's elapsed time. Neither packing nor drawing enters this comparison.

## Paired runs

31 Dec 2026, 01:43–01:45 CET, 98–99% idle in the two one-second samples before starting. A is baseline, B is candidate. Order ABBA ABBA. Medians in seconds with minimum and maximum in parentheses. Each species row sums CPU seconds, as does the stand CPU row. Improvement is relative to the baseline median.

| Growth | A | B | Improvement |
| --- | ---: | ---: | ---: |
| 74 Norway spruces | 34.897 (34.791–34.999) | 34.501 (34.476–34.657) | 1.13% |
| 46 European beeches | 2.235 (2.226–2.250) | 2.204 (2.187–2.240) | within spread |
| 20 silver birches | 1.250 (1.243–1.291) | 1.243 (1.233–1.247) | within spread |
| 13 Oregon white oaks | 0.669 (0.666–0.671) | 0.670 (0.668–0.703) | within spread |
| Stand CPU | 39.073 (38.927–39.166) | 38.623 (38.586–38.817) | 1.15% |
| Stand elapsed | 10.818 (10.732–10.828) | 10.686 (10.610–10.702) | 1.22% |

The candidate saved 0.98%, 1.44%, 0.83% and 0.90% of spruce CPU time in matched pairs. Stand elapsed savings were 1.25%, 1.22%, 1.97% and 0.28%. The three headline ranges do not overlap. These four pairs compare the combined patch on one host. They cannot attribute a gain to either change alone or predict time to a drawn frame.

## Equality and scope

Compared the complete RestingSession::carried files by seed with diff -qr. Two independent candidate runs matched one another and the baseline for all 153 trees. All 74 spruces had distinct byte lengths. Even at age 50 the three seeds 10002, 10006 and 10019 held 3,878,308, 3,487,561 and 2,973,945 bytes respectively, just as before. The comparison covers the final persistent growth state including wood, with unchanged inputs and pipeline. It does not compare images, individual intermediate years, GPU work or browser startup. No foliage packing, rendering, solver stop, growth law or contact rule changed.

## Checks

The following focused tests passed. The storage test poisons reused section buffers before comparing them with a fresh solve across active, retained, dormant and newly depositing tissue. The generation limit guard passed three checks and skipped its existing inventory listing helper.

```sh
cargo test --profile ci -p telperion-core --lib -- reused_sections_follow_storage capped_storage_preserves a_dormant_deposit solve_mechanical_section_handles orthotropy_lifts_a_downward first_lateral_and_relay relay_walk_keeps a_young_spruce_does descending_branch_skips_contact whorl_dormancy_endpoint
cargo test --profile ci -p telperion-core --test generation_limit_guard
```

The render guards passed three checks with one existing measurement helper ignored (`cargo test --profile ci -p telperion-render --lib -- compile_size every_shader_parses_and_validates`). Rustfmt and git diff --check passed.

At `d45dad3faadf18b243b15b60bc37cd561f581476`, [GitHub Tests 52874477163](https://github.com/DanielKillenberger/telperion/actions/runs/52874477163) passed. The drawing gate passed all 14 parts on its first run, using 906 of 1,020 processor seconds, 970 seconds summed across parts and 9m 05.804s elapsed. Opus 5.6 passed independent QA on that head. The QA verdict covers this native growth result. It establishes no gain for live neighbour competition, the #515 planting, browser startup or image quality. The later records-only commit had no new test run.

## CPU driver

```rust
// Linux. Run with an output directory to compare carried growth bytes outside the timer.
use std::time::Instant;
use telperion_core::{
    mesh::{GrowthSession, RestingSession},
    presets::Preset,
};
use telperion_render::landscape::{landscape_specs, Stand};

fn cpu() -> f64 {
    extern "C" {
        fn clock_gettime(id: i32, at: *mut [i64; 2]) -> i32;
    }
    let mut t = [0; 2];
    assert_eq!(unsafe { clock_gettime(3, &mut t) }, 0);
    t[0] as f64 + t[1] as f64 * 1e-9
}
fn main() {
    let trees = landscape_specs(153);
    assert_eq!(trees.iter().filter(|t| t.stand == Stand::Ridge).count(), 74);
    let start = Instant::now();
    std::thread::scope(|scope| {
        for k in 0..4 {
            let chunk = trees.iter().skip(k).step_by(4);
            scope.spawn(move || {
                for tree in chunk {
                    let mut f = match tree.stand {
                        Stand::Knoll => Preset::OregonWhiteOak,
                        Stand::Glade => Preset::SilverBirch,
                        Stand::Shade => Preset::EuropeanBeech,
                        Stand::Ridge => Preset::NorwaySpruce,
                    }
                    .parameters();
                    f.skeleton.seed = tree.seed;
                    f.age = tree.age;
                    tree.apply_slope_root_retraction(&mut f);
                    let at = cpu();
                    let mut session = GrowthSession::begin(f).unwrap();
                    session.grow_to(tree.age).unwrap();
                    let seconds = cpu() - at;
                    println!("{:?} {} {} {:.8}", tree.stand, tree.seed, tree.age, seconds);
                    if let Some(dir) = std::env::args().nth(1) {
                        let bytes = RestingSession::new(session).carried().unwrap();
                        std::fs::write(format!("{dir}/{}", tree.seed), bytes).unwrap();
                    }
                }
            });
        }
    });
    println!("wall {}", start.elapsed().as_secs_f64());
}
```
