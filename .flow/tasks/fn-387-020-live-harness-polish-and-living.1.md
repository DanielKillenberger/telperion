---
satisfies: [R1]
---
# fn-387-020-live-harness-polish-and-living.1 Fix WebGrowth closed-loop routing, mid-distance bark relief, and Picea abies validation

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Landed post-fn-386 live-harness polish commits on `rung-2-020`:
- `89e1656e7`: Routed `WebGrowth` through closed-loop `mesh::drawn`, stripping legacy `telperion-space` from `telperion-render.wasm` (-544 KB).
- `3ef8a3eac`: Added C^1 scale-invariant coarse bark furrow band preserving mid/far relief across all 4 bark GPU contracts.
- `9b299b16c`, `9def9fd11`, `f2e1a601e`: Validated *Picea abies* needles (parallel 4-sided 2-ring LOD, 14.8-23.1 mm x 1.37-2.12 mm, 25-56 deg angles), added organic whorl stagger + inter-whorl branches + 1st/2nd-degree volume (622-654 branch runs, 28k-30k twigs), guarded twig OOM by name, and passed 3/3 official `species_measure` gates (`height_m`, `crown_width_m`, `foliage_length_m`) on seeds 1, 7, 42.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 89e1656e7, 3ef8a3eac, 9b299b16c, 9def9fd11, f2e1a601e
- Tests: species_measure spruce-1/7/42 (3/3 pass), cargo test --profile ci -p telperion-render --test bark_resolution, cargo test --profile ci -p telperion-core --test generation_limit_guard, npx vitest run harness/parity.test.ts (8/8), npm run test:bindings (10/10), node scripts/test-dist.mjs --case norway-spruce 1/7/42 + --refused
- PRs: