# Friction

- 2026-12-22, UE loader check. A crown summary has Z up and an obstacle has Y up. The first competition check passed the crown's centre straight through, laid the neighbour on the ground and still passed, because it never compared the shaded tree with an unshaded one. Cost: one extra UE run and a probe, about 10 minutes. Would have removed it: the axis stated beside `TelperionCrownSummary` in `telperion.h`. `docs/unreal-plugin.md` now states the conversion.
- 2026-12-22, UE loader check. Unreal returns 1 from a commandlet that logged any error, even when `Main` returns 0, so a check that provokes refusals looks failed. Cost: one extra read of a 4,500-line log. Removed by `UseCommandletResultAsExitCode` in the check.
- 2026-12-22, UE loader check. Node 26 no longer has `--experimental-transform-types`, so it cannot import `library/schema.ts`, which uses parameter properties. Cost: one failed run. The check uses `bun`.
