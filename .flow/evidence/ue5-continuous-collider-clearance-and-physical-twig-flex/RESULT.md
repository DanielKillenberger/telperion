# UE 5.9 live collider verification

The 35 cm brush went through two maple crowns in Cut A. Both contacts use the current center, including when the nearest retained impulse is more than 18 cm away. Clearance translates the attachment once. The blade contributes its rotated offset after that translation.

## Every frame

[Baseline](before.jpg) · [Revised](after.jpg) · [Peak comparison](comparison.jpg) · [Before data](before.csv) · [After data](after.csv)

| 66 consecutive frames, two trees | 752d4084a | Revised |
| --- | ---: | ---: |
| Frames penetrating | 6 | 0 |
| Closest wood vertex, cm | 6.026 | 51.247 |
| Closest leaf vertex, cm | 1.103 | 36.839 |
| Maximum blade edge ratio | 3.084865 | 1.000000 |

Inspected every tile in both sheets. The baseline snaps back at k=85, 89, 93, 97, 101 and 105. The clearest example is 516–518 (k=96–98). At k=97 the 20.496 cm lag persists in both runs. With the fix the crown clears the view smoothly, the closest wood and leaf vertices stay 51.251 cm and 37.920 cm from the center, and the branch continues across the top of the frame.

The [commandlet probe](contact-probe.inl) runs inside the grove's per-tree loop immediately after pose upload. The isolated copy of the PR #309 grove ran with `-Hwrt -Brush -Movie -First=490 -Last=555`, 1920×1080 Vulkan HWRT Lumen on RTX 3080, 48 trees plus perimeter. Raw captures stay under ignored `raw/`. CSV pairs are local centimeters, with an empty lag when no slot is active. The probe uses UE's CPU evaluation of the solver pose, all wood vertices and actual element triangle edges for nearby leaves. It skips leaves whose deformed pivot minus the scaled element radius is already farther than both the nearest leaf and 120 cm. These are vertex measurements before material-specific curl and bark relief. They do not measure triangle interiors or read back the full rendered mesh.

## Regression and material checks

- Base UE commandlet failed with `Collider sweep failed speed=6.8 phase=0 frame=3 clearance=34.64333 stretch=1.000000`.
- The fixed-pose UE test isolates clearance without generating any spring slot. The Vulkan compute pass reads the actual pose texture, executes the same HLSL function as WPO and checks against the CPU pivot within 0.0001 cm. The test checks both material bindings, attachment, tip distance, edge ratio and monotonic displacement across three sweep tracks (both shoulders and center), four phase offsets, 6.8 and each integer speed from 1 through 15 cm/frame. It also tests overlap and release. All 4,428 sweep samples passed.
- Scripts ran from an isolated staging copy with only the staging and lock paths relocated beneath `/tmp/telperion-ue-collider-fix/`. GPU runs used `flock /tmp/telperion-gpu.lock`. `scripts/ue-visual-qa.sh --skip-cargo --recook-defaults` regenerated all four default assets. Both the cook and `--skip-cargo` QA commandlets reported zero errors and warnings. All 14 visual checks passed including the 128.3 FPS age-40 oak. The engine separately logs an existing 512-byte Vulkan image allocation at shutdown, also seen on the original build.
- Live data starts at column 8, independently of the eight retained impulses. A 2 cm C1 transition surrounds the physical radius plus the tree's maximum scaled element reach, shared between foliage and wood so pivot and twig move together. Stable custom indices and actor IDs associate consecutive live centers only for travel direction. Pose buffers are retained until the render copy finishes, then reused. New capacity can be allocated on first use or growth. No heap trace of UE internals was taken.

## Runtime

The separate real-time run used the same grove with `-Hwrt -Brush -Burst -First=210 -Last=995`, no frame saves or vertex probes and a pipeline drain for each 60-frame wall measurement. After the local gate exited, 240 timed frames took 5,377.275 ms (44.63 FPS overall). Both contact shots met 40 FPS. The wind corridor by itself remained below 40 FPS, as in [PR #309](../ue5-real-time-forest-performance-gpu-twig-flex-and-zero-rebuild-seasons/RESULT.md) at 39.76 FPS.

| 48-tree shot | Wall ms | Wall FPS | With gate CPU load, FPS |
| --- | ---: | ---: | ---: |
| Wind corridor | 1,540.805 | 38.94 | 38.39 |
| First-person brush | 1,374.337 | 43.66 | 42.62 |
| Chase | 1,262.686 | 47.52 | 46.45 |
| Seasons | 1,199.447 | 50.02 | 46.92 |

Timed CPU twig and bake counters stayed at 0 ms. The season batch took 0.0528–0.3520 ms (median 0.1096, p95 0.1568) across frames 931–990. An earlier run overlapping the CPU gate reached 0.6514 ms. The default bark and foliage material instances were bound, with no failed material compiles and zero environment material fallbacks across 27 components. UE logged an RT pipeline warm-up fallback before timing. The scene contained 2,943,813 wood vertices, 451,029 leaves and 11,402 flowers.

## Workspace

The full cold gate started on ad98f866b before the UE build. The subsequent FFI buffer change affects the rust-wasm key, so the five packages in that group ran again under nextest's gate profile. All 64 passed. The direct FFI suite passed 9 tests, C++ smoke passed all 7 groups, both size guards passed, and `cargo fmt --all --check` passed.

`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` failed. Package, Node (767/767 in 70 files), typecheck and core without geometry (198 passed) were green. Nextest passed 1,487 of 1,492 tests and skipped 68. The run took 1,777 s against 1,560 s, so the gate withheld all four Rust receipts. These five RTX 3080 pixel failures match PR #309. The Rust renderer, materials and test limits are unchanged.

- `bark_resolution::grazing_trunks_agree_with_a_box_reduction_at_half_resolution`
- `lobe_shade::a_lobe_s_face_keeps_its_light_and_its_underside_falls_into_shade`
- `petal_white::a_white_petal_draws_near_white_at_the_whole_tree_view`
- `prefix_lod::crown_coverage_is_preserved_across_prefixes`
- `thinning::a_crown_of_small_leaves_draws_fewer_and_covers_the_same`

Setup notes and dispositions are in [FRICTION.md](FRICTION.md).
