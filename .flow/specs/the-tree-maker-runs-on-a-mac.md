---
id: the-tree-maker-runs-on-a-mac
title: The tree maker runs on a Mac
after: [the-tree-maker-is-ready-for-a-series]
---

## Goal

About 180 species are made in one go, and pictures of trees made at once wait for one graphics card. The MacBook has a card of its own, but the tool did not run there (host, 28 Dec 2026: name what stands in the way of making trees side by side, and how it is removed).

## Acceptance Criteria

- **R1** `bash scripts/tree-maker.sh` starts the server on macOS, whose bash 3.2 takes an empty list for an unset variable under `set -u`.
- **R2** On macOS each tree the solver tries grows in a process of its own, as on Linux. Before, that process was started by a path only Linux has, so every try failed.
- **R3** On Linux nothing changes: a try still runs the server's own build where another stands in its place by now.
- **R4** The order of the series and how it is run are written down: [SERIES.md](../evidence/the-tree-maker-is-ready-for-a-series/SERIES.md), [PLAN.md](../evidence/the-tree-maker-is-ready-for-a-series/PLAN.md).
- **R5** A species takes no build from its own earlier tree: `start` refuses it in `from`, also where only the sheet suggests it, and the solver takes no step towards it by itself. Its bark, leaves and flowers may be taken (host, 28 Dec 2026: the eight December trees serve other species, "their December rows are never taken over as the finished tree", and the plane's accepted bark stays). The website does not refuse: a visitor who asks for a beech gets the one there is.

## Boundaries

- No memory limit on macOS: it has no systemd. Named in `docs/tree-maker.md`.
- On macOS a rebuild while the server runs lets later tries run the new build. The runs of a series do not rebuild.

## Decision Context

- **Checked on the machine, no test added.** GitHub's Tests have no Mac, and both faults lie where a test on Linux passes. On 28 Dec 2026 the MacBook (macOS 27.2.1, M3 Max) built the tool, answered `initialize` through the script, and made look 1 of four species at once with pictures in 18, 18, 22 and 55 s, 93 to 437 trees grown for each.

## Open Questions

None.
