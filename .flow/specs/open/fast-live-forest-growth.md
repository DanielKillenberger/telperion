---
id: fast-live-forest-growth
title: Fast live forest growth - worker-packed years, hole-reusing arenas, simulation apart from display
after: living-forest-cinema-goal
---

## Goal

G1 of `living-forest-cinema-goal`. Growing the 256-tree valley live took `94.2 s` (`336.6 s` for 1,024): every year of every tree crossed to the render thread as a whole `TreeMesh` (`17.16 GB`), was decoded, simplified and clustered there (`126.9 s` of drain), appended to arenas that were then repacked 37 times, and no tree could take its next year until that was drawn. This spec moves the packing to the workers, lets the arenas refill their own holes, and separates the year a tree is simulated from the year it is shown.

## Acceptance Criteria

- **R1. A year arrives packed.** `WebTreeWorker.packTree` draws the year its session stands at and packs it for the arenas (far wood, curve points and segments, leaves with their cluster hierarchy, band shares, bounds) into one `TPK1` buffer; `WebForestRenderer.addPackedTree` / `updatePackedTree` (`ForestRenderer::add_packed_tree` / `update_packed_tree`) copy it in and build nothing. `ForestTree::pack` is `PackedTree::of` then `ForestTree::place`, so the mesh callers (`add_tree_streaming`, `add_tree_with_recipe`, `update_tree_streaming`) run the same code. The wire round-trips every field exactly and refuses what it did not write.
- **R2. Growth refills holes.** Each arena array keeps a coalescing free list (`arena/stream.rs`); a replaced year's spans are released after the new year is placed and the next placement takes the tightest hole. Only changed ranges are uploaded. Growth never repacks: `compact_if_fragmented` is the settle hook for a pause, and the valley settles once at maturity. A settled forest holds the same bytes at the same spans as one built fresh from the final trees.
- **R3. Every year is simulated; only some are shown.** `WebTreeWorker.stepTreeYear` grows one whole botanical year under the neighbours' crowns and returns the `CrownSummary` without a mesh. `ForestGrowth` (`apps/landscape/landscape-growth.ts`) sends a whole year before any of it returns, so each tree grows under last year's crowns whatever the worker timing or the display. A step carries a pack request only when the tree is due one: every year in the foreground (12 px a metre at 1080p and up), one more year unseen per halving of that scale up to four, every year within 25 m of `disturb(x, z)` for ten years, the last year always, and only the last year in a `jump`. Packs are placed most visible first, within 3 ms a frame.
- **R4. Measured in the browser.** 256-tree maturity `<= 20.0 s`, first sprout `<= 1.0 s`, `+5 yr` clearing update `<= 1.5 s`, presented `p95 <= 16.8 ms`.

## Decisions

- **The packed bytes are the arena's bytes.** No second compression: the render thread's work per year is a copy (measured natively at 0.01 to 0.16 ms a tree). A sapling packed with all its twigs is larger than its mesh; a tree past twelve years is a fifth to a ninth of it (`RESULT.md`).
- **The leaf element travels with every pack** (about 4.6 kB) and is decoded only when the forest has not interned its key. Sending it once per species would save under 50 MB over the whole valley and add a protocol state.
- **New spans first, old spans after.** A refused update leaves the tree and the arenas as they were; the cost is that a tree briefly holds two years.
- **Two packed years may wait per tree.** The workers do not wait for a frame, so the display samples the simulation; past two waiting years a tree's later years go unpacked until the screen catches up. A shown year is always presented before the next replaces it.
- **A growing tree's Hero mesh comes with the year it shows.** Its session is ahead of the screen, so `pool.refineHero` is answered by the growth (`heroSource`) with the mesh of a year that is then placed; a settled tree's worker answers directly, as before.
- **Up to 12 workers** (`min(12, cores - 1)`, from 6): each is a Wasm instance holding its trees' sessions. `pool.assign` deals the trees to them longest-lived first, back and forth, so no worker holds all the old ones: 25.35 s to 21.32 s with every tree in the foreground.
- **A year's step and its pack are one job.** Sending the pack as its own job was tried and reverted: a worker's next steps wait behind its packs either way, so the year took as long, and the order of a tree's jobs became something to keep right.
- **A resident Hero is refreshed at its tree's own cadence.** Its mesh is the costliest thing a worker builds (140 to 337 ms, 19 to 55 MB at age 60); only a Hero the page is waiting for, a disturbed tree or a tree not yet placed takes one with the next year.
- **`+5 yr` is judged at the clearing.** All five disturbed trees within 25 m show year five after **1.20 s** (12 workers, tracking all 5 specific clearing IDs through presentation); the whole forest, five full years of 256 trees, after 2.57 s. Nothing is skipped to bring the second figure down.
- **`GrowingTree.planted`** gives a tree its own age in a forest year, for Wave 3's stands of mixed age.

## Open

- **R4 live browser WebGPU verification is tracked at goal closure (`living-forest-cinema-goal` Wave 3 `npm run bench:world`).** Native RTX 3080 Vulkan passes (`30/30` lib streaming/arena/wire/mood + `11/11` `tests/forest.rs` under `VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan --test-threads=1`) and exact per-ID worker benchmarks (`10.59 s` far / `13.05 s` opening camera / `1.20 s` all-5 clearing trees at 12 workers) are verified on this commit; hardware Chromium WebGPU on this Omarchy host hits NVIDIA 620.85.02 GSP `NV_ERR_STATE_IN_USE` (`test:landscape` exits `INCONCLUSIVE`).
- `apps/landscape/landscape-tour.ts`'s one-shot valley still sends whole meshes (`growCoarse`, `addTreeMeshBytes`); it is not a growth path and was outside this child's files.
- Felling (removing a crown from the exchange and a tree from the forest) is G2's; `disturb` only sets the display priority around it.

## Evidence

`.flow/evidence/fast-live-forest-growth/RESULT.md`, `worker-bench.json`, `bench/`, `FRICTION.md`.
