---
id: species-yoshino-cherry
title: Yoshino cherry as a shipped species
after: [petal-tip-notch-morphology, crown-maturation-and-self-pruning]
---

## Goal

`living-forest-cinema-goal` G3 Track B asks for four new species, one per
child spec. This is the first: Yoshino cherry (*Prunus × yedoensis*), a
low-forking, wide-spreading flowering tree for the lakeside and the
meadow edge. It ships as a value table only, at ABI id 8, and every
consumer of the catalogue (Studio, Forest, GLB, `telperion/three`, the
public library and MCP) builds it with no code naming it.

## Acceptance Criteria

- **R1** `Preset::YoshinoCherry` ships at ABI id 8, slug `yoshino-cherry`,
  name "Yoshino cherry", note "Prunus × yedoensis", with its own profile
  id. No generator or renderer file names the species.
- **R2** The table is `crates/telperion-core/presets/yoshino-cherry.values`,
  a fixpoint of the writer. Every `/traits/wood` row it states carries a
  citation in the file and in `brief.json`; every other row is fitted by
  eye on GPU stills.
- **R3** The mean of seeds 42, 1, 2 and 3 at age 40 stands inside the
  brief's targets: height 5 to 12 m, crown width 6.1 to 15.2 m, crown
  base 0.8 to 2.6 m, and wider than tall.
- **R4** Stills of the sapling, the mature tree in blossom, the blossom,
  bark and root close-ups and the bare skeleton are drawn from the
  shipped preset by one script and inspected.
- **R5** `catalogue_identity`, `preset_values`, `parameter_reference`,
  both guards, the export round trip, the Wasm entry, the renderer's
  one-path conformance, a forest placement test, `npm run build`, the
  artifact budgets, `test:dist`, `test:three` and Vitest pass.
- **R6** Where the engine cannot draw a real Yoshino cherry, the gap is
  reported with its still, and no row fakes it.

## Boundaries

No change to the generator, the renderer or any shader. No new row. The
forest pages plant no cherry yet; that belongs to the goal's world app.
No push, no pull request, no full gate from this child.

## Decision Context

The form was fitted with `tune` in two sessions, 49 iterations of
exploration and 9 of the final line; iteration 8 of the second was
promoted. Measured result, mean
of four seeds at 40: 7.15 m tall, 8.78 m wide, crown base 1.10 m, dbh
0.34 m, 63 m² of leaf. See [RESULT.md](../evidence/species-yoshino-cherry/RESULT.md)
for the stills, the checks and the artifact sizes.

Flowering uses `/supernatural/enabled` with `/supernatural/flowering/age14`,
the only flowering switch the engine has; the host approved that on
13 Dec 2026. The petals use `/bloom/petalNotch` 0.14 (#217) and the
relaxed leaders `/traits/form/apicalRelax` 1.0 (#219).

Four wood rows are cited, all from congeners, because no measurement of
*P. × yedoensis* wood was found (UF/IFAS ST523 gives its specific
gravity as unknown). `lmaC` stays at the default: no leaf mass per area
could be read from a source, and it is the row that sets the tree's
size.

Tests that pinned the old catalogue now say why they moved:
`catalogue_identity` re-pins the family and walk digests for the ninth
entry, `notch_tests` skips the one table that states a notch after
asserting it does, `material_detail` lists the cherry among the species
that state young wood, and the flowering lists and preset counts in the
Wasm, three, public-library, MCP and browser-binding suites gain it.
`tune promote` appends a variant after `Laurelin`; the cherry's now
stands before the Two Trees, as in the catalogue, so `promote`'s own
test still finds them last. A new renderer test, `forest_catalogue`,
places every catalogue family in a `ForestRenderer`, so the Forest claim
rests on a run.

## Open Questions

- **Season on the drawn path** *(owner: host)* — a drawn tree takes no
  season, so the blossom stands among summer leaves and the spring still
  needs a leafless overlay. RESULT.md, gap 1.
- **Blossom seats** *(owner: host)* — one umbel per realized twig tip,
  about 920 on seed 42; a real Yoshino cherry is wreathed along every
  branchlet. RESULT.md, gap 2.
- **`lmaC` source** *(owner: host)* — with a cited leaf mass per area the
  tree may grow to the 9 to 12 m NCSU gives; today it stops at 7 m.
  RESULT.md, gap 3.
- **Live Studio draw** *(owner: host)* — no browser on this machine gave
  a WebGPU adapter, so the cherry drawn in Tree Studio is inconclusive.
  RESULT.md, "Live Studio".
- **Forward serration** *(owner: host)* — the leaf margin is symmetric
  scallops at the row's bound of 8, not fine forward teeth. RESULT.md,
  gap 4.

## Friction

Eight entries in [FRICTION.md](../evidence/species-yoshino-cherry/FRICTION.md),
for the host to dispose.

## Shipped to master (14 Dec 2026)

Extracted from `goal/living-forest-cinema` at `aef270243` (PR #226, closed unmerged). The goal spec `living-forest-cinema-goal` and its `/world` app, which plants this tree in a forest, stay on that branch.
