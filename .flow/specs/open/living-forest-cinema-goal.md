---
id: living-forest-cinema-goal
title: Living Forest cinema showcase, fast growth, physical felling, and species expansion
kind: goal
---

## Goal

Replace Telperion's separate Grove (`/grove`) and Landscape (`/landscape`) pages with one flagship, playable, 60 fps WebGPU showcase — **Living Forest** (`/world`) — alongside **Tree Studio**, putting static-asset / instanced-clone tree generators to shame by demonstrating every botanical and engine superpower live in one cohesive valley:

1. **Fast year-by-year botanical growth** under real Beer-Lambert neighbor light competition (fixing the measured `94.2 s` / `336.6 s` round-robin bottleneck from `.flow/evidence/landscape-visual-overhaul/RESULT.md` with zero botanical shortcuts).
2. **Physical tree felling with domino branch contact** — cutting a tree leaves a rooted buttress stump on the hillside, tips the upper tree under real gravity pendulum physics onto the slope, feeds 6–8 moving `Contact` spheres into `WebForestRenderer.set_contacts` so neighboring trees physically bend and elastically whip back during the fall, immediately removes its shade from neighbor competition, and lets suppressed saplings and neighboring crowns explode into the sunlit clearing as you step forward in time.
3. **Playable ecological sandbox & Studio roundtrip** — interactive time clock (`Play/Pause`, `+1 yr`, `+5 yr`, `+10 yr`, `Reset`, `64 / 256 / 512 / 1,024`), **5 tools** (**Fell**, **Plant** any of 12 species + "My Studio Tree", **Prune/Top** reusing `#223` cuts for real epicormic regrowth, **Touch & 1.7 m Walk**, **Inspect** → Open in Tree Studio / Export GLB), **4 Seasons** (Spring Blossom → Summer → Autumn Gold → Winter Bare Wood + Frost), **Wind Storm**, **X-Ray** (Light/Shade Competition tint, LOD Tiers, Collision Capsules), and an optional interruptible **45s Auto Demo Reel**.
4. **Cinema-grade visual polish & 4 new species** — upgrade valley lighting, atmospheric depth, backlit translucency, bark micro-relief, root/stump contact shadows, creek reflections, shoreline ground cover, and existing species visuals to cinema quality, and onboard **4 new species** (**Yoshino cherry**, **Scots pine**, **Weeping willow**, **Japanese maple** — strictly one species per child spec per `AGENTS.md`, bringing Telperion from 8 to **12 shipped species**).

Orchestrated overnight by a **Neon (`gemini-4-neon`)** sub-orchestrator on integration branch `goal/living-forest-cinema`, reporting major milestones and any real blockers to the parent chat, and finishing with ONE clean, CI-green **Draft PR** to `master` (**NEVER merge to `master`** without explicit owner approval) plus a real headless-Chromium WebGPU benchmark report (`metrics.json`) and **10 inspected `1920x1080` cinema stills**.

## Acceptance Criteria

### G1 — Fast Live Growth (`fast-live-forest-growth`)
- Move `ForestTree::pack` (wood + foliage cluster hierarchy + band shares + bounds + `CrownSummary`) into `WebTreeWorker` in parallel across workers and transfer compact GPU-ready `ArrayBuffer`s to `WebForestRenderer`, eliminating the measured `17.16 GB` raw `TreeMesh` transfers and `126.9 s` synchronous main-thread decode/pack drain.
- Replace bump-append-plus-full-compaction churn during active growth with slotted / freelist span reuse in the forest arenas (at most 1 settle compaction after growth pauses/completes; zero pixel regressions, exact live bounds preserved).
- Decouple simulation-only annual stepping (`stepTreeYear` running full botanical growth + Beer-Lambert neighbor `CrownSummary` exchange — zero botanical shortcuts) from display mesh-pack cadence (pack every year for foreground/clearing trees and `+1 yr` steps; pack target year for `+5/+10 yr` jumps and every 2–4 years for far background ridges during fast Play; prioritize foreground and recently disturbed neighborhoods within 25 m of a fell/plant/prune event).
- **Measured Browser WebGPU Proof:** 256-tree valley maturity drops from `94.2 s` to **`<= 20.0 s`**, first sprout **`<= 1.0 s`**, `+5 yr` clearing update **`<= 1.5 s`**, presented **`p95 <= 16.8 ms`**.

### G2 — Physical Tree Felling & Domino Branch Contact (`forest-physical-felling`)
- Clean horizontal cut at `~0.6 m` above root collar leaves a **rooted buttress stump** anchored on the terrain slope while the upper tree hinges cleanly via a per-tree pivot + tilt quaternion in the instance transform.
- Real gravity pendulum fall kinematics (`theta_ddot = (3g / 2L) * sin(theta)`, directional aim defaulting downhill / away from camera or along user drag vector) smoothly accelerates over `~2.2–3.0 s` and settles flush onto the local terrain slope with a brief damped bounce; fallen log clears cleanly after stepped regrowth years while the rooted stump remains visible.
- During the fall arc, emit **6–8 moving `Contact` spheres** along the falling trunk + crown envelope carrying instantaneous tangential velocity (`omega x r`) directly into `WebForestRenderer.set_contacts` alongside any walker/user contacts — proving in an automated Rust + browser test that a tree falling past a neighbor produces measurable neighbor limb deflection (**`> 3°`**) followed by elastic cantilever recovery.
- Expose `pickTree(rayOrigin, rayDir)` and `terrainHeightAt(x, z)` to Wasm/JS; immediately remove the felled tree's `CrownSummary` from neighbor competition and prove measurable neighboring leaf-area gain and crown shift into the sunlit clearing over `+15 yrs`.

### G3 — Cinema Visual Fidelity & 4 New Species
- **Track A (`forest-cinema-visual-polish`, visual lead Astra 6.3 `gpt-6.3-astra`):**
  - Enhance sky/sun scattering, warm backlit leaf translucency, subtle aerial ridge depth haze, dappled canopy-to-ground light, and 5 rich seasonal/weather mood presets (**Spring Morning**, **Summer Golden**, **Autumn Amber**, **Winter Frost**, **Storm Overcast**) with crisp natural contrast and zero highlight blowout.
  - Upgrade soft ambient-occlusion grounding around sculpted buttress roots and cut stumps, refine creek/lake planar reflections and wet shoreline/rocks/reeds/ferns/moss transitions, eliminate dark base halos or flat ridge silhouettes.
  - Refine bark fissure micro-relief, twig/shoot shading, and leaf colour/translucency variation across existing shipped presets (Oak, Birch, Beech, Spruce, Date palm) strictly through continuous parameters and shared shaders (zero species branches; preserve `conifer-distance-lod-coverage` green parity).
  - Sustain `<= 15.5 ms` mean GPU at 1,024 trees and `<= 1,100 MiB` VRAM, verified with side-by-side before/after `1920x1080` stills inspected via `read_file`.
- **Track B (4 New Species — strictly one species per child spec per `AGENTS.md`, zero species branches in core or renderer):**
  1. `species-yoshino-cherry` (*Prunus × yedoensis* — notched spring blossoms via `#217`, spreading relaxed crown via `#219`, horizontal-lenticel bark).
  2. `species-scots-pine` (*Pinus sylvestris* — reddish-orange upper bark over dark plated lower bark via `#220`, tall self-pruned crown via `#219`, green distant needles).
  3. `species-weeping-willow` (*Salix babylonica* — pendulous creekbank curtains, narrow lance leaves, dramatic touch/wind sway).
  4. `species-japanese-maple` (*Acer palmatum* — sculptural low-forking crimson/scarlet understory & lakeside specimen with backlit translucency).
  - Each species registers cleanly in `telperion-core`, regenerates `src/browser/presets.generated.ts`, updates `catalogue_identity` / `parameter_reference` / preset tests, keeps `dist/telperion.wasm` within `scripts/artifact-budgets.json`, builds cleanly across Studio + Forest + GLB + `telperion/three`, and passes multi-angle visual proof (sapling, mature, close-up detail, winter bare skeleton). If a genuine core capability gap prevents realism on any species, report exact proof to the parent chat instead of faking it.

### G4 — Unified `Living Forest` Showcase App & Browser Cinema Benchmark (`living-forest-world`)
- Build `apps/world` (route `/world`) replacing `apps/grove` and `apps/landscape`:
  - Simplify primary site nav to **`Tree Studio` | `Living Forest`**.
  - Redirect `/grove` and `/landscape` cleanly to `/world` so no external links break; preserve `?bench=1` for deterministic benchmarking.
  - Quiet top-left badge: unique tree count, `0 clones · 0 billboards`, current year, and FPS.
  - Bottom simulation time bar: auto-grows cleanly Year 1 → ~Year 25 on first load, then full control (`Play/Pause`, `+1 yr`, `+5 yr`, `+10 yr`, `Reset`, `64 / 256 / 512 / 1,024`).
  - Compact human-centric tool dock (desktop `1280x900` & mobile `390x844` verified, calm clutter-free full-bleed canvas):
    1. **Fell (Axe):** click/drag to fell with gravity pendulum + domino branch whip + rooted stump + sunlit gap regrowth.
    2. **Plant (Seed):** any of the **12 species** OR **"My Studio Tree"** (custom hybrid bridged from Tree Studio via localStorage/URL) planted as a Year-1 sapling on sloped terrain with slope-adapted roots.
    3. **Prune / Top (Shears):** cut a branch or top a foreground tree (reusing `#223` cuts) so it regrows real epicormic shoots as time advances.
    4. **Touch & Walk (`1.7 m`):** eye-height walk (`WASD`/drag) or cursor brush wired to `forest/contact`.
    5. **Inspect:** click any tree for live stats (species, seed, age, height, shade/light) + one-click **`Open in Tree Studio`** or **`Export GLB`**.
  - Top-right subtle pills: **Seasons** (Spring Blossom → Summer → Autumn → Winter Bare Wood + Frost), **Wind** (Calm mirror lake → Breeze → Gale Storm), **X-Ray** (**Light/Shade Competition tint**, **LOD Tiers**, **Collision Capsules**), and an optional interruptible **45s Auto Demo Reel**.
- **Unified Browser WebGPU Benchmark & Cinema Capture (`npm run bench:world`):**
  - Runs ONE deterministic headless-Chromium hardware-WebGPU launch (serialized via `flock /tmp/telperion-gpu.lock`) that:
    - Verifies hard pass/fail JSON gates in `.flow/evidence/living-forest-cinema/metrics.json`:
      - `firstSproutMs <= 1000`
      - `maturity256Sec <= 20.0`
      - `clearingStep5YrSec <= 1.5`
      - `flythrough1024P95Ms <= 16.8`
      - `peakVramMiB <= 1100`
      - `dominoNeighborMaxDeflectionDeg > 3.0` (with elastic recovery afterward)
      - `postFellNeighborLeafAreaGainPct > 0.0` (after `+15 yrs` following fell)
      - `consoleErrors == 0 && pageErrors == 0 && webgpuErrors == 0`
    - Captures **10 canonical `1920x1080` cinema stills** into `.flow/evidence/living-forest-cinema/stills/`:
      1. `01-hero-opening.png` — Sunlit lakeside valley establishing shot
      2. `02-closeup-10cm-roots-bark.png` — 1.7 m eye-height close-up: buttress roots gripping slope, bark micro-relief, smooth twigs
      3. `03-mid-fell-domino.png` — Mid-fall action shot (~40° tilt) actively bending neighboring branches
      4. `04-post-fell-regrowth-15yr.png` — Same clearing `+15 yrs` later: rooted stump surrounded by surging saplings & leaning crowns
      5. `05-spring-new-species.png` — Yoshino cherry blossoms, weeping willow over water, Scots pine ridge, Japanese maple accent
      6. `06-autumn-golden.png` — Autumn golden-hour water reflections & backlit foliage translucency
      7. `07-winter-skeleton.png` — Winter bare wood + frost (botanical honesty test)
      8. `08-storm-wind.png` — Gale-force cantilever wind curvature across the valley
      9. `09-1024-panorama.png` — High overlook proving 1,024 unique trees, zero clones, zero LOD seams, green distant conifers
      10. `10-ui-desktop-and-mobile.png` — Desktop (`1280x900`) and mobile (`390x844`) HUD legibility check

## Fast 3-Tier Verification Protocol

1. **Tier 1 (Fast Inner Loop, ~20–45 s, CPU-only, runs while iterating):**
   - `cargo fmt --all --check`
   - `cargo test --profile ci -p telperion-core --test generation_limit_guard`
   - `cargo test --profile ci -p telperion-render --lib compile_size`
   - Targeted Rust math/physics/packing tests (`telperion-core`, `telperion-render`, `telperion-wasm`)
   - `npm run typecheck`, targeted `vitest`, `node scripts/artifact-budgets.mjs`
   - *Never* run `scripts/gate.py --full` mid-iteration.
2. **Tier 2 (Browser Benchmark & 10 Cinema Stills, ~60–90 s, ONE Chromium launch under `flock /tmp/telperion-gpu.lock`):**
   - `flock /tmp/telperion-gpu.lock npm run bench:world`
   - Writes `metrics.json` + all 10 `1920x1080` stills in one launch (zero repeated browser cold-starts).
3. **Tier 3 (Visual Cinema Rubric + Cross-Family Code Review):**
   - Both **Astra 6.3** and **Neon** MUST inspect EVERY still via `read_file` against the **Absolute Cinema Rubric**:
     - Natural organic silhouette & branch taper (zero wire-kink twigs, zero rubber tubes)
     - Green-dominant conifers from close-up through 200+ m distance
     - Seamless trunk-into-roots ground contact on hillside slopes (zero floating roots, zero dark base halos)
     - Believable dappled lighting, warm backlit leaf translucency, rich bark micro-relief, crisp shoreline & water reflections
     - Dramatic, legible mid-fell domino bend + unmistakable post-fell clearing regrowth around the rooted stump
     - Calm, legible desktop & mobile UI that lets the 3D forest shine
   - Any failing still triggers concrete, targeted visual rework before closing.
   - Every child track clears cross-family code review (`Main Codex` `gpt-6.3-astra` / `Main Claude` `claude-fable-5-2`; **NEVER `GF-Claude` or `GF-Codex`**) before integration into `goal/living-forest-cinema`, plus a final holistic review on the consolidated Draft PR.

## Operational Rules & Boundaries

- **Integration branch:** Create `goal/living-forest-cinema` from `origin/master` (`23080aa02e9c4d340d36b68e94b71eaf6d4c4c39` or latest `origin/master` if `smooth-organic-twigs` merges first). Land each reviewed child track onto `goal/living-forest-cinema`, and open **ONE final consolidated Draft PR** from `goal/living-forest-cinema` → `master` with CI green. **NEVER merge to `master`!**
- **Strict GPU Serialization:** ALWAYS wrap every Vulkan / headless GPU / Playwright Chromium WebGPU command in `flock /tmp/telperion-gpu.lock <cmd>` so only ONE process accesses the RTX 3080 at a time! Never launch two GPU captures or browser benchmarks in parallel.
- **Strict Account & Model Policy:**
  - **NEVER** use `GF-Claude` (`claude:claude_gf`) or `GF-Codex` (`codex:codex_gf`)!
  - **ONLY** Main accounts:
    - Technical Rust/Wasm/engine tracks (`fast-live-forest-growth`, `forest-physical-felling`): **Neon** (`acp:antigravity:antigravity_local`, `gemini-4-neon`) or **Fable 5.2** (`claude:claude_local`, `claude-fable-5-2`)
    - Visual / lighting / cinema / UI / species visual polish (`forest-cinema-visual-polish`, `living-forest-world` UI, visual audits): **Astra 6.3** (`codex:codex_local`, `gpt-6.3-astra`)
    - Mechanical / preset wiring: **Opus 5.5** (`claude:claude_local`, `claude-opus-5-5`) or **Fable 5.2**
    - Reviews: strictly cross-family on **Main Codex** (`codex:codex_local`, `gpt-6.3-astra`) or **Main Claude** (`claude:claude_local`, `claude-fable-5-2`)
- **Zero species branches, zero billboards, zero clones, zero artificial growth caps, `telperion.wasm` within artifact budgets.**

## Children & Execution Waves

- **Wave 1 (Parallel on isolated worktrees from `goal/living-forest-cinema`):**
  - Child 1: `fast-live-forest-growth` (Fable 5.2 / Neon — owned: `forest/{arena*,curve_arena*,streaming.rs,renderer.rs,tree.rs}`, `web/forest*`, worker pool)
  - Child 3: `forest-cinema-visual-polish` (Astra 6.3 — owned: `forest/{sky.rs,post.rs,reflection*,terrain*,undergrowth*,landscape*,passes*}`, `shaders/`)
  - Child 4: `species-yoshino-cherry` (single species preset — serialized preset-table integration onto `goal/living-forest-cinema`)
  - Child 5: `species-scots-pine` (single species preset)
- **Wave 2 (After Child 1 lands on `goal/living-forest-cinema`):**
  - Child 2: `forest-physical-felling` (Fable 5.2 / Neon — stacked on Child 1's fast growth & arenas)
  - Child 6: `species-weeping-willow` (single species preset)
  - Child 7: `species-japanese-maple` (single species preset)
- **Wave 3 (After Waves 1 & 2 integrate cleanly onto `goal/living-forest-cinema`):**
  - Child 8: `living-forest-world` (Astra 6.3 + Neon — unified `apps/world` replacing `apps/grove` + `apps/landscape`, Studio bridge, `npm run bench:world`, 10-still cinema capture + visual polish iteration loop until every still passes the Absolute Cinema Rubric!)

## Goal Log

- 2026-12-13: Authored comprehensive overnight goal spec after merging PR #224 (`conifer-distance-lod-coverage`, `23080aa02`). Verified RTX 3080 Vulkan 1.4 live on Omarchy (`NVIDIA GeForce RTX 3080`, 7.4 GiB free VRAM).
- 2026-12-14: Folded PR #225 (`smooth-organic-twigs`, `352991152`) onto `goal/living-forest-cinema` (`9a3c959a8`). Verified on live RTX 3080 (`VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan --test-threads=1`): `twig_coverage` 2/2 PASS (2.91 s), visually inspected Silver birch stills (`bare.png`, `crown.png`, `bark.png`).
- 2026-12-14: Integrated Wave 1 Child 2 (`forest-cinema-visual-polish`, `17100b85c`, Main Codex `gpt-6.3-astra`). Measured on RTX 3080 1,024-tree 1080p benchmark: `15.23 ms` mean GPU (`<= 15.5 ms`), `1,035.73 MiB` peak VRAM (`<= 1,100 MiB`). Inspected all 5 seasonal moods + root AO + 210 m conifer parity.
  - `Flow-Review: b4e900f1f17b493b2fac146023b89fe8d6628287 SHIP round=1 by=anthropic/claude-fable-5-2 family=other lenses=1/1 declined=-`
- 2026-12-14: Integrated all 4 new species (strictly 1 per spec, zero species branches; 8 -> 12 shipped presets, `dist/telperion.wasm` 1,069,088 / 1,338,000 B, `dist/presets.js` 135,106 / 200,000 B):
  - `species-scots-pine` (ABI 9, `c18ccd353`, RTX 3080 stills inspected): `Flow-Review: a602eed681c243ce4cf371c2f0f026f3879fb089 SHIP round=1 by=anthropic/claude-fable-5-2 family=other lenses=1/1 declined=-`
  - `species-japanese-maple` (ABI 11, `9fd3648c1`, RTX 3080 stills inspected): `Flow-Review: 1716352ea4cd7cb6980054edf5de9a8c819018ad NEEDS_WORK round=1 by=anthropic/claude-fable-5-2 family=other lenses=1/1 declined=-` -> `Flow-Review: 7d9f096ef9b1b815e2b8dfc61a4edd3bbc28d8cd SHIP round=2 by=anthropic/claude-fable-5-2 family=other lenses=1/1 declined=-`
  - `species-weeping-willow` (ABI 10, `89cc37f8e`, 7 RTX 3080 stills inspected): `Flow-Review: 50aed35765f2fde9b2de9ddd0e734dd61ac160a2 NEEDS_WORK round=1 by=anthropic/claude-fable-5-2 family=other lenses=1/1 declined=-` -> `Flow-Review: 1350ee751d3e4d81034b20c60f2275a3fe8aae81 SHIP round=2 by=anthropic/claude-fable-5-2 family=other lenses=1/1 declined=-`
  - `species-yoshino-cherry` (ABI 8, `fc0879a5c`, RTX 3080 stills inspected): `Flow-Review: 6f4f1fce903c4c3f47ef49e0a7deda067a8d45c3 SHIP round=1 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
- 2026-12-14: Integrated & cross-family reviewed Wave 1 Child 1 (`fast-live-forest-growth`, `03d09a94b`). Worker-packed `TPK1` wire (full span/collar/wood/cluster/element-hash validation), coalescing freelist hole reuse, decoupled simulation vs display cadence + inclusive 10-year disturbance priority. Measured: 256-tree valley maturity `94.2 s -> 13.05 s` warm (`15.82 s` w/ 8 Heroes), `+5 yr` all-5 clearing IDs `1.20 s` (12 workers), transfer `17.16 GB -> 1.54 GB`, render-thread apply `126.9 s -> 17-66 ms`. Live RTX 3080 GPU tests: 30/30 lib (`forest::streaming`/`tree::packed`/`wire::packed`/`arena`/`mood`) PASS + 11/11 `tests/forest.rs` PASS.
  - `Flow-Review: 8f84f7d18d0b4a87ec72b925cde5163787fb3bce NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
  - `Flow-Review: 1da7fcf1eb4e394c689c3f9209c70fcadbaa9372 NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
  - `Flow-Review: 03d09a94b1299d6a89729df60fba2798d55a298d SHIP round=3 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
- 2026-12-14: Integrated & cross-family reviewed Wave 2 Child 5 (`forest-physical-felling`, `4369ed4f0`, Main Claude `claude-fable-5-2`). Clean 0.6 m horizontal cut with pale heartwood cut face on stump & hinged log butt (zero mesh rebuild, level across leaning & bent trunks), gravity pendulum fall inside `2.2–3.0 s` settling flush on slope, 6–8 moving `Contact` spheres with `omega x r` merged into `ForestRenderer.contacts` + distance-independent Hero limb wind for fall-struck neighbours, ray `pickTree`, `terrainHeightAt`, `fellTree`, `stepFelling`, `clearFallenLogs`, and immediate `ForestGrowth.fellTree` shade-competition release. Measured on live RTX 3080: neighbour limb deflection **18.34°** (solver 15.73°), elastic recovery to 0.011°; `+15 yr` neighbour leaf-area gain **+29.32%** (crown centre +0.297 m into clearing); 22/22 WGSL modules compile cleanly in Chromium Tint; 315+ lib tests + 11/11 `tests/forest.rs` + 183/183 vitest PASS; all 4 RTX 3080 stills visually inspected.
  - `Flow-Review: 9a7beb4c84d102eb70366ad48fb308c473ca7e82 NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
  - `Flow-Review: 1f0eb1f6f552cec3b76e50dcad7305d92dbad989 NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
  - `Flow-Review: 29ebe53dbf7f8e67340c55c0bcd48e14c3761e7d NEEDS_WORK round=3 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
  - `Flow-Review: 4369ed4f064b674015b0b506707c95872ab7621b SHIP round=4 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
- 2026-12-14: Integrated & cross-family reviewed Wave 3 Child 8 (`living-forest-world`, `a0def4577`, Main Codex `gpt-6.3-astra`). Built unified `apps/world` (`/world`, `/world.html`, clean redirects from `/grove` & `/landscape`, primary nav `Tree Studio | Living Forest`), 5 interactive tools (Fell, Plant all 12 species + "My Studio Tree", Prune/Top, Touch & 1.7 m Walk, Inspect -> Open in Tree Studio / Export GLB), 4 Seasons + Storm + X-Ray + interruptible 45s Demo Reel, fixed forest Hero flower colour & winter-drop (`foliage.wgsl`, `tree.rs`, `scene/frame.rs`, `mood.rs`), and added unified `npm run bench:world`. Live measurements (`metrics.json`, `allPassed: true`): `firstSproutMs = 67 ms`, `maturity256Sec = 1.53 s`, `clearingStep5YrSec = 0.30 s` (`0.60 s` full 255-tree forest), RTX 3080 1,024-tree 1080p `p95 = 13.263 ms` (`mean = 10.363 ms`, `max = 13.869 ms`), `peakVramMiB = 776.58 MiB`, `domino = 16.13° -> 0.007°`, `+15 yr leaf gain = +25.53%`, `0 / 0 / 0` browser errors. Both Astra 6.3 and Neon opened and passed all 10 `1920x1080` stills against the 6-point Absolute Cinema Rubric; copied to `/tmp/telperion-gallery/living-forest-cinema/`.
  - `Flow-Review: ec79db8df0f4ab29ea3f314e0666764e419e602a NEEDS_WORK round=1 by=anthropic/claude-fable-5-2 family=other lenses=1/1 declined=-`
  - `Flow-Review: 043468f011efa070879ec4cd0b33fb11c30f612c NEEDS_WORK round=2 by=anthropic/claude-fable-5-2 family=other lenses=1/1 declined=-`
  - `Flow-Review: a0def4577373312c175487367558e36e3460c336 SHIP round=3 by=anthropic/claude-fable-5-2 family=other lenses=1/1 declined=-`
- 2026-12-14: Holistic goal-final cross-family review (`s-723`, Main Codex `gpt-6.3-astra`) cleared **SHIP** on `7e1e5ad82` after fixing `suite/sweep.rs` + `attachment_tests.rs` (585/585 `telperion-core --lib`, all 14 integration binaries, 165/165 `--no-default-features`, 23/23 `telperion-export`, 15/15 `telperion-wasm`), ancestor-FD `flock` lock detection (`flock /tmp/telperion-gpu.lock npm run bench:world` verified live with zero deadlock), honest `hardwareBrowserStatus: "inconclusive"` / `allPassed: false` / exit code `2` on NVIDIA 620.85.02 SwiftShader fallback, and full hardware-WebGPU browser growth / Calm 12.78 m overlap domino `heroBendDegrees` / clearing / 1,024-tree Demo flight path (`world-browser.mjs`).
  - `Flow-Review: b6badf2f52a96a5c518d8fc29c2d48ca5a7a9839 NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
  - `Flow-Review: 926fa288faf6a4a538d96583dd698b595a23f24f NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
  - `Flow-Review: d7b254fb93a85d37a673da3bf2ef2d70ec1a5d8a NEEDS_WORK round=3 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
  - `Flow-Review: 7e1e5ad82ae8fd46ac30ddd3a9eb984c3e02d48a SHIP round=4 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-`
