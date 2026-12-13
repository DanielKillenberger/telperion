# Short, forked spruce at the coarse wood floor

All readings are Norway spruce, seed 101, built with the `ci` profile on
13 Dec 2026. "Before" is `3cc8b1823`; "after" is `d99f7d680`. Each
number below was run and read unless marked computed.

## Red, then green

`twig_reach_m = 0.05`, `twig_fork_prob = 0.94` (the preset's value).
Coarse is the 14 mm floor. Implied is the 0.3-prefix count divided by
`source_prefix`.

| Age | Full | Coarse before | Coarse after | Implied after | Gap at 0 / 14 mm |
|---:|---:|---:|---:|---:|---|
| 8 | 3,071 | 53 | 3,071 | 3,071.0000 | 0.00000 / 0.00000 mm |
| 25 | 73,512 | 2,926 | 73,512 | 73,512.0018 | 0.00000 / 0.00000 mm |
| 50 | 423,037 | 23,343 | 423,037 | 423,036.9902 | 0.00000 / 0.00000 mm |

Before the fix the coarse crown was 1.7%, 4.0% and 5.5% of the full one,
equal to the unforked count. The extended test failed on the unchanged
code with `reach 0.05 fork 0.94 age 8: 53.00000200072932 vs 3071`.

The same reach with no forks was already right and is unchanged: 53,
2,926 and 23,343 sprays at both floors, gap 0.00000 mm.

Gaps cover every base of every spray (12 per spray at this reach), so
5,076,444 bases at age 50, none outside the wood. At 1.5 and 2.5 mm the
forked tree also read 0.00000 mm at ages 8 and 25.

The age-50 implied count differs from the coarse count by 0.0098, inside
the 0.01 limit. `source_prefix` is an `f32`, which resolves a count of
423,037 only to about 0.02 (computed), so this reading has no margin.

## Wood cost

Tree nodes, twig nodes included.

| Age | Full | Coarse before | Coarse after | Added forks |
|---:|---:|---:|---:|---:|
| 8 | 704 | 461 | 704 | 243 |
| 25 | 17,951 | 11,860 | 17,951 | 6,091 |
| 50 | 105,342 | 70,003 | 105,342 | 35,339 |

The added nodes equal the added bearing spans (511 - 268, 12,799 - 6,708
and 74,013 - 38,674), so each retained fork costs one node. A twig node
takes 132 bytes across the four node stores, so age 50 adds 4.7 MB
(computed). The age-50 coarse draw takes 0.4 s against 0.3 s before and
0.4 s at full detail.

## Shipped presets

A hash of every node position and radius and every foliage matrix was
taken for all eight presets at ages 8 and 25 and floors 0, 1.5 and 14 mm.
All 48 hashes are identical before and after. Seven presets have a reach
of 78 cm or more and never take the changed path. The date palm's reach
is 25 cm, and its build gave one hash at all three floors. The preset
spruce at 14 mm keeps 193, 5,152 and 31,329 nodes for 331, 12,050 and
84,200 sprays at ages 8, 25 and 50.

Laurelin with flowering on kept the same bloom count before and after at
floors 0, 0.5, 1.5, 2.5, 3.5, 14 and 20 mm, for reaches 0.05, 0.359,
0.36 and 0.82 at ages 8 and 25. At reach 0.05 and age 25 that is 1,246
blooms up to 1.5 mm, then 676, 452, 0 and 0.

## Across twig reach

Coarse count over full count at age 25 and the 14 mm floor.

| Reach | Forks 0 | Forks 0.5 | Forks 0.94 | Before, forks 0.94 |
|---:|---:|---:|---:|---:|
| 0.05 | 1.000 | 1.000 | 1.000 | 0.040 |
| 0.15 | 1.000 | 1.000 | 1.000 | 0.139 |
| 0.30 | 1.000 | 1.000 | 1.000 | 0.258 |
| 0.359 | 1.000 | 1.000 | 1.000 | 0.296 |
| 0.36 | 1.435 | 0.720 | 0.427 | 0.427 |
| 0.45 | 1.423 | 0.810 | 0.514 | 0.514 |
| 0.60 | 1.409 | 1.092 | 0.833 | 0.833 |
| 0.82 (preset) | 1.241 | 1.196 | 1.077 | 1.077 |

Below 36 cm the coarse twig is the full twig and the counts are equal,
also at 1.5 and 2.5 mm. From 36 cm every cell equals its value before.
Birch and oak place by leaf area and read 1.000 in every cell before
and after.

## Not covered: long primaries

From 36 cm this change touches nothing, and two ranges stay outside 25%.

**Collapsed below the floor.** The primary becomes one edge. The merged
edge passes the packer's length ramp where its two natural internodes do
not, which adds sprays. The weight `1 + fork_prob * (len - 0.36) / len`
carries less than the dropped forks held, which removes them. They
balance near the preset's reach and nowhere else (table above).

**Above the floor with forks below it.** The forks are dropped and
nothing carries them. At 1.5 mm the preset spruce draws 190 of 310
sprays at age 8 and 9,266 of 11,193 at age 25.

The first fix on this branch (`0545179ed`) kept those forks and brought
the second case to 307 and 11,325 sprays. Review round 1 withdrew it
because it changes seven shipped presets at 1.5 mm.

Recommendation, not built: let a collapsed edge record the internodes
and forks it stands for, each with its natural length and weight, and
let the packer judge capacity and fit on that length while seating on
the real edge. The span list then equals the full twig's, and so does
the count. It needs a field on `CarriedSpan` and changes in
`foliage_pack.rs`, and it moves the shipped 14 mm spruce from 12,050 to
about 11,193 sprays at age 25, so it is the host's decision.

## Checks

The indexed contact helper was checked by moving every spray 2.8 mm off
its seat: `packed_bases_touch_emitted_wood` then failed with
`worst gap 0.0026641059550440277 m`.

## Verification · 13 Dec 2026

Code head `d99f7d680`; the commits after it change only `.flow/`.

`telperion-heavy 8 --threads 4 -- cargo test --profile ci -p telperion-core --lib -- attachment_tests`
passed 7 of 7; the extended density test took 10 s.
`generation_limit_guard` and `compile_size` passed, 2 tests each.

Main Codex (`gpt-6.3-astra`) reviewed the range through `dc32ac287`:
NEEDS_WORK in round 1 on S1, SHIP in round 2 with no open finding. Its
sandbox is read-only, so both rounds were static.

### Gate: one device test red, also red on the base

`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` ends
`gate: failed: rust-render`. Jev, Wasm, core, package, node (278 of 278)
and the core without geometry (148 passed) hold green receipts.

| Run | Time | Tests | Passed | Failed | Failure |
|---:|---|---:|---:|---:|---|
| 1 | 13:17 | 1,338 | 1,274 | 64 | 63 `Out of Memory`, 1 crash |
| 2 | 14:01 | 64 | 41 | 23 | `Parent device is lost` |
| 3 | 14:04 | 64 | 24 | 40 | `Parent device is lost` |
| 4 | 14:10 | 64 | 57 | 7 | `Parent device is lost` |
| 5 | 14:12 | 64 | 63 | 1 | `concurrent_request` |

Runs 2 to 5 rerun the failed set of run 1. In runs 1 to 3 another
session's training jobs (`step3_kart_probe.py`, `step4_fused_probe.py`)
held up to 8.3 GB of the 10 GB RTX 3080. Every test but one has passed
on this head: 1,337 of 1,338.

The one left is
`telperion-render::concurrent_request devices_asked_for_at_once_all_arrive`.
It requests 64 devices, eight at a time, and builds no tree. With the
card idle it failed 7 of 7 times alone on this head, and 3 of 3 on
`3cc8b1823` built from `git archive` into its own target directory, each
time with `the GPU device was refused on the device request: Parent
device is lost`. The kernel logs the refusal at the same second:
`NVRM: ... KernelChannelGroupApi alloc RPC to vGpu Host failed`,
`State in use [NV_ERR_STATE_IN_USE]`.

The NVIDIA driver went from 615.78.08 to 620.85.02 and the kernel from
7.2.15 to 7.3.6 on 12 Dec at 19:35, and the machine restarted on 13 Dec
at 01:24, after the last recorded green gate. Whether the new driver or
the day's GPU pressure causes the refusal is unknown; the kernel log has
no such line between the restart and 13:12.
