# Result

| | |
|---|---|
| R1 | Met. The gate names the crate and the target that did not compile and shows the first error. `scripts/test_gate.py` covers a failed build before the first part, inside a part and after one, and a card that does not answer or stops answering. All three build cases were red before the change. |
| R2 | Met. `python3 scripts/count_instructions.py TREE... [--against OLD]`. Five runs at load 11 to 12 agree to the last printed digit, at worst 0.01 %. |
| R3 | Met. The refusal names `perf_event_open`, the kernel's reason and `perf_event_paranoid`, and ends with 1. |

## A real failed build

`math` was taken out of an import in `examples/occupancy_audit.rs`, as happened on 27 Dec 2026, and `gate.draw` run with the real nextest:

```
gate: the build failed, first with:
error[E0433]: cannot find `math` in `crate`
  --> crates/telperion-core/examples/../src/pipeline/surface/paths.rs:22:48
   |
22 |     pub shifts: std::sync::OnceLock<Vec<crate::math::Vec3>>,
   |                                                ^^^^ could not find `math` in the crate root
```

What failed: `the build of telperion-core (example "occupancy_audit")`.

## The count repeats

Ryzen 9 5950X, 27 Dec 2026, load 12.3 to 11.4 from other work, release build. Millions of instructions:

| Tree | Run 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| norway-spruce | 8973.2 | 8973.2 | 8973.2 | 8973.2 | 8973.2 |
| silver-birch:7 | 2652.2 | 2652.2 | 2652.2 | 2652.2 | 2652.2 |
| date-palm | 950.8 | 950.8 | 950.8 | 950.8 | 950.8 |
| european-beech | 3412.6 | 3412.6 | 3412.6 | 3412.6 | 3412.6 |
| scots-pine with `slow-tree.json` | 17569.2 | 17569.2 | 17569.2 | 17569.2 | 17569.2 |

## Two binaries

`3447c9319` against its parent `04750e343`, each tree at its own seed; the `ci` column was counted at seed 1:

| Tree | Release | `ci` |
|---|---|---|
| norway-spruce | -0.007 % | +0.856 % |
| silver-birch | -0.109 % | +0.651 % |
| date-palm | -0.133 % | +0.784 % |
| european-beech | -0.184 % | +0.859 % |
| scots-pine with `slow-tree.json` | -87.868 % | not counted |

At seed 1 the release builds gave -0.017, -0.112, -0.126 and -0.192 % for the first four. The two profiles disagree in sign on the same trees, so the command counts the one that ships.

## A refusing kernel

Run under `systemd-run -p SystemCallFilter=~perf_event_open`, so the kernel itself refuses:

```
count: the kernel refused perf_event_open: Operation not permitted (perf_event_paranoid is 2)
exit 1
```
