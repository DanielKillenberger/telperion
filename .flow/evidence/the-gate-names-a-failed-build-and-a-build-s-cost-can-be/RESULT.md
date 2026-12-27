# Result

| | |
|---|---|
| R1 | Met. The gate names the crate and the target that did not compile and shows the first error. `scripts/test_gate.py` covers a failed build before the first part, inside a part and after one, and a card that does not answer or stops answering. All three build cases were red before the change. |
| R2 | Met. `python3 scripts/count_instructions.py TREE... [--against OLD]`. Five runs at load 9 to 10 agree to the last printed digit, at worst 0.01 %. |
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

Ryzen 9 5950X, 27 Dec 2026, load 9.6 to 8.9 from other work, release build. Millions of instructions:

| Tree | Run 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|
| norway-spruce | 8001.9 | 8001.9 | 8001.9 | 8001.9 | 8001.9 |
| silver-birch:7 | 2652.3 | 2652.3 | 2652.3 | 2652.3 | 2652.3 |
| date-palm | 971.2 | 971.2 | 971.2 | 971.2 | 971.2 |
| european-beech | 3060.4 | 3060.4 | 3060.4 | 3060.4 | 3060.4 |
| scots-pine with `slow-tree.json` | 17628.7 | 17628.7 | 17628.7 | 17628.7 | 17628.7 |

## Two binaries

`3447c9319` against its parent `04750e343`, both built in one folder:

| Tree | Release | `ci` |
|---|---|---|
| norway-spruce | -0.017 % | +0.856 % |
| silver-birch | -0.112 % | +0.651 % |
| date-palm | -0.126 % | +0.784 % |
| european-beech | -0.192 % | +0.859 % |
| scots-pine with `slow-tree.json` | -91.473 % | not counted |

The two profiles disagree in sign, so the command counts the one that ships.

## A refusing kernel

Run under `systemd-run -p SystemCallFilter=~perf_event_open`, so the kernel itself refuses:

```
count: the kernel refused perf_event_open: Operation not permitted (perf_event_paranoid is 2)
exit 1
```
