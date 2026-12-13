# Spruce after integrating the needle supports

## What changed at the coarse wood floor

On d6005ab6e, the seed-101 spruce with 14 mm wood detail and a 30%
foliage prefix inferred 62,882.9979 sprays at age 50. The unthinned
coarse tree had 62,883. The full tree had 84,222. This isolated the loss
to the wood pass. A diagnostic draw with only fork probability set to
zero reduced the full count to 56,545. A coarse primary collapses to one
step, so it cannot enter the interior-joint loop that builds the forks.

| Age | Full | Full, forks off | Coarse before | Coarse after |
|---:|---:|---:|---:|---:|
| 8 | 310 | 164 | 265 | 331 |
| 25 | 11,193 | 7,429 | 9,220 | 12,050 |
| 50 | 84,222 | 56,545 | 62,883 | 84,200 |

For a collapsed primary longer than one step, the surviving edge now
carries the expected contribution of one flank over the remaining length.
The extra weight varies continuously with fork probability and excess
length. It adds no geometry. The same packer checks each actual fit.
The 5 cm, zero-fork case produced 53, 2,926 and 23,343 sprays at both
wood floors. All original density and prefix assertions passed.

## Refusal and recovery

The extreme seed-42 spruce in the old test built successfully at ages
70, 100, 150 and 250. Raising the age alone was unreliable. Wasm used
2,946,039,808 bytes at age 70 and 2,697,789,440 at 250. The stress
fixture now uses age 80 and apical control 0.55 to sustain wider laterals.
The probe refused a request for 857,639,744 bytes for the sag pose.
The next build on the same engine produced 67,752 nodes. The shipped
preset and every package assertion are unchanged.

## Contact and silhouette

The existing attachment, old-tree and coarse crown tests passed together
(19 tests under the ci profile). All measured packed bases had zero
exposed gap, including 331 × 144 coarse spruce bases at age eight.
The short, unforked case also had zero exposed gap.

The [new native still](after.png) and the [pre-rebase still](../old-tree-creep-and-crown-equilibrium/after.png)
show the same tapered outline with open upper tiers and a short exposed
tip. Both used seed 42 at age 250 on an RTX 3080, 900 × 1200. The
rebased draw had 595,095 foliage instances. The last substantial branch
starts at 39.338 m on a 39.507 m tree. The woody radius measured
5.915 m and 2.812 m in the top fifth. Seed 1 measured 5.819 m and
2.740 m respectively. All age-80 heights matched the [earlier measurements](../old-tree-creep-and-crown-equilibrium/RESULT.md).

## Package and gate

The Node v26.13.1 package run passed all 24 shipped cases at or below
3,584 MiB and reproduced the named refusal and recovery above. Both
guards passed. The initial gate on f7639af7b passed 1,336 of 1,337
nextest cases and all 148 core tests without geometry.

The additional GPU failure reproduced in a standalone run of
`cargo test --profile ci -p telperion-render --test curve a_view_past -- --nocapture`.
The device produced 14,013 vertices, 468 tube triangles and 10,056 ribbon
triangles. The reference produced 14,016, 474 and 10,056 respectively.
At 40 × 30 and scale 4, 14 vertices at the front and 13,997 at the back
match. The second trunk ring at 0.34 m is a triangle on the GPU and a
hexagon on the CPU.

The ring radius is 0.194348706 m or 1.843293 pixels. Its near-vertical
axis gives a gravity ellipse contribution of 5.27393 × 10⁻¹⁰. Adding
this to one in f32 rounds to one, so the device checks only circular
demand (2.8674 sides). The CPU's f64 retains the correction and checks
the curvature bound (3.0160 sides). This explains the one-ring change.

## GPU correction

`curve_walk.wgsl` now tests the oval contribution separately before
adding it to one. The bound still uses the same combined curvature.
The camera, CPU math, counts and tolerances in the test are unchanged.

`telperion-heavy 8 --threads 4 -- cargo test --profile ci -p telperion-render --test curve -- --nocapture`
passed all five GPU tests. The 40 × 30 view again chose scale 4.
Both sides emitted 14,016 vertices, 474 tube triangles and 10,056 ribbon
triangles. Maximum position error was 9.54 × 10⁻⁷ m. The minimum
normal cosine printed as 1.000000.

## Oval correction at the CPU rounding boundary

The first correction passed the existing test but the fifth review
identified the reverse mismatch at an even smaller tilt. The companion
test on 3570e7a65 failed with 26 GPU vertices against 14 CPU vertices.
The shader now compares the oval term with 2⁻⁵³, half the gap between
one and the next f64 value. At the midpoint the CPU rounds to one.
The six curve tests passed together with the same original counts.
The two new 20 mm ring cases produced six and twelve sides respectively
at one and two f32 epsilons of tilt, matching the CPU.

## Final verification · 13 Dec 2026

Final code commit `8af56a470ac370bc4714846a6583153a8117d298`.
Main Codex reviewed the full range through that commit and returned
SHIP in round 6 with no open findings. The sandbox blocked the reviewer's
queue lock. The builder ran all checks in the queue.

Both `generation_limit_guard` and `compile_size` passed. The run of
`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` reported
the following results. Core and Wasm reused green receipts. The 777
Rust tests included all six GPU curve tests.

```text
Summary [ 125.190s] 777 tests run: 777 passed, 14 skipped
gate: the test run 126 s against 1560 s
Test Files  35 passed (35)
Tests  278 passed (278)
gate: node 54 s
gate: green
```

The evidence-only commit that records this result can be identified with
`git log -1 --format=%H -- .flow/evidence/spruce-refinement-and-wasm-refusal/RESULT.md`.
