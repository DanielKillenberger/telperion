# Generation-time LOD, async Hero streaming, and pop-free forest transitions (Result)

Combined with `fn-393-high-fidelity-forest-landscape-overhaul` in one PR onto `master`. Mature tree output at `Detail::default()` (`min_wood_radius = 0.0`, `foliage_prefix = 1.0`) and `step_year()` growth remain byte-identical to `master`.

## Delivered

- **R1 & R2 (`telperion-core`, `telperion-wasm`):** Continuous `Detail { min_wood_radius, foliage_prefix }` on `pipeline::Request`, `mesh::drawn_with_detail`, `GrowthSession::drawn_with_detail`, and Wasm `detail` input + `foliageSourcePrefix` metadata. Coarse detail (`min_wood_radius = 0.014`, `foliage_prefix = 0.30`) skips fine twig synthesis while preserving crown spans (`omitted_wood`), reduces curve runs (`53,698 → 217` on Norway spruce) and foliage (`73,509 → ~20k` leaves, exact `source_prefix` within `0.0082%`), cuts `drawn` time `2.3–3.3×`, and refines retained `GrowthSession`s to full Hero detail without re-running `grow_to(age)`.
- **R7 (`step_year()` hot-loop optimization):** `ProposalPlan` caching `s`-invariant steering/frames per year, lazy commit-record construction for the winning probe only, and `SolverScratch` / `SagScratch` reuse across years (`grow_to(50)` dropped `49.2→45.2`, `81.5→76.0`, `148.5→136.5`, `190.6→175.4 ms`, byte-identical output).
- **R3 & R4 (`telperion-render`):** `HeroSource::Streaming`, `wanted_heroes`, `submit_hero_mesh` (`<= 1` GPU upload/frame, bounded pending queue with look-ahead grace window, zero synchronous `mesh::drawn()` inside `draw()`), `TierPolicy` hysteresis (`hero_hold = 0.80`, `mid_hold = 0.85`), incumbent Hero distance-rank hysteresis, `hero_retiring` downward glide on capacity eviction, and continuous `glide_hero` foliage prefix ramping matching `mid_prefix_at(norm_px)` on promotion and demotion (preserving GPU Early-Z in Hero `depth_only`).
- **R5 (Browser `landscape.html`):** Compact zero-dependency binary `TreeMesh` wire codec (`forest/wire.rs`), `WebTreeWorker` retaining `GrowthSession`s inside a module Web Worker pool (`harness/landscape-worker.ts`, `harness/landscape-pool.ts`), non-blocking `addTreeMeshBytes` / `submitHeroMeshBytes`, `max_heroes = 4`, and explicit current-build error handling.
- **R6 (Native `forest_flythrough` & 1080p60 MP4):** Async `Refiner` worker pool retaining all 1,024 `GrowthSession`s (`examples/forest_flythrough/refiner.rs`); valley startup `24.0–24.7 s`, coarse leaves cut `52.08 M → 15.76 M` (`-70%`), `120–132` Hero meshes streamed over 26 s (down from `701` before look-ahead fix), spot-checked at `4.0 s` and `17.5 s`.

## Verification

- `telperion-core --test generation_limit_guard`: 2/2 passed
- `telperion-core --lib detail`: 10/10 passed (including Norway spruce `source_prefix` `rel_err = 0.000082 < 1e-3`)
- `telperion-render --lib`: 157/157 passed (including `compile_size` and `forest::wire` round-trip tests)
- `telperion-render --test forest`: 10/10 passed
- `telperion-render --test conformance`: 5/5 passed
- `npm run build && node scripts/artifact-budgets.mjs && npm run typecheck`: green (`dist/telperion.wasm` `927,591 B`, `dist/telperion-render.wasm` `2,315,632 B`, `dist/module.js` `61,300 B`)
- Codex review: `<verdict>SHIP</verdict>` (4 rounds; all 4 Round 1 MAJORs, 2 Round 2 findings, and 1 Round 3 P2 resolved).

## Friction Dispositions

Two entries were logged during implementation in `FRICTION.md` (removed on close per `docs/evidence-retention.md`):
1. **Part 1 worker slowed ~10 min / ~15k tokens by no-shell rule when locating struct literal sites:** Local harness dispatch policy (not a repository defect); resolved for future dispatches by providing construction-site lists or read-only search in worker briefs.
2. **Part 2 worker slowed ~5 min / ~8k tokens by brief assuming an existing mesh wire decoder in `web/forest.rs`:** Host brief error (`AGENTS.md`, "Gates and checked claims"); resolved in this PR by implementing `forest/wire.rs` + `WebTreeWorker` directly.
