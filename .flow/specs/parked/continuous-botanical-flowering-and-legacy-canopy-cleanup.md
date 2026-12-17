---
id: continuous-botanical-flowering-and-legacy-canopy-cleanup
title: Continuous botanical flowering, legacy canopy cleanup, and orphaned namespace consolidation
after: retire-80-dead-legacy-rows
---

# Continuous botanical flowering, legacy canopy cleanup, and orphaned namespace consolidation

## Goal & Context

Phase B (`retire-80-dead-legacy-rows`) retired the 75 dead legacy scaffold, radii, and shell-depth rows (`476 → 401`) and documented the remaining non-botanical debt in `.flow/evidence/retire-80-dead-legacy-rows/AUDIT.md` (Buckets 2–4). This parked Phase C spec tracks the next botanical cleanup pass across four areas that require deliberate product/botanical design and visual re-verification:

1. **Continuous botanical flowering (freeing normal flowering trees from `/supernatural/enabled` and replacing `age0..age14`):**
   - Today, even natural flowering trees (`yoshino-cherry`) must set `/supernatural/enabled = true` and populate discrete `/supernatural/flowering/age0..age14` slots (15 rows) to bear blossoms.
   - Replace the 15 discrete `/supernatural/flowering/age0..age14` rows with a continuous 2-parameter botanical flowering curve under `/bloom/` (e.g., reproductive maturity onset age and flowering share / intensity, dormant at 0) that runs cleanly on natural trees with `/supernatural/enabled = false`, while keeping Telperion and Laurelin's supernatural bloom light/scale overrides strictly on `/supernatural/*`.
   - Audit the remaining `/supernatural/internode/age0..age14` (15 rows), `/supernatural/primary/age0..age14` (15 rows), and duplicate `/supernatural/{bloom,material,canopy}/*` mirrors (30 rows) for retirement or consolidation once no production path depends on age-indexed tables.
2. **Post-hoc `/surface/flare*` audit and biomechanical root-buttress replacement:**
   - Audit `/surface/flareRadius`, `/surface/flareFalloff`, and `/surface/flareDepth` against the live biomechanical root-collar & buttress system (`/traits/roots/*`). Determine where basal flare should emerge from root plate & buttress mechanics rather than a post-hoc radial multiplier, and retire any redundant sculpted rows.
3. **Legacy canopy / element cleanup & artificial cap removal:**
   - Retire the 3 remaining deprecated `/canopy/{spacing,clump,clumpSpan}` rows into `catalogue::RETIRED` once backward-compatibility tests and migration fixtures no longer require them.
   - Audit `/canopy/limbClumping` (post-hoc leaf thinning vs emergent light-competition / crown-gap growth), `/element/card` (legacy mode switch vs continuous blade anatomy), and the hard 7-ray cap on `/element/palmate` (check against the "No artificial limits" rule in `AGENTS.md`).
4. **Orphaned namespace consolidation:**
   - Consolidate the 4 live leaf-box / phyllotaxis rows still living in legacy namespaces:
     - `/radii/trunkRadius` → derive from grown trunk or consolidate under `/canopy/` (leaf-box reference)
     - `/skeleton/twigs/twig/diameter`, `/skeleton/twigs/twig/internodeLength`, `/skeleton/twigs/twig/stationsPerInternode` → consolidate under `/canopy/` alongside phyllotaxis rows (`divergence`, `oppositeLeaves`, `shootRadius`)
   - Consider moving `/skeleton/bias/supernatural/*` (5 live writhe/spiral rows) under `/supernatural/writhe/*` so `/skeleton/` holds only `/seed` (or `/seed` moves top-level beside `/age`), with full `catalogue::RETIRED` migration errors and Studio `hydrate` support for frozen Library trees.

## Botanical Checks (`AGENTS.md`, 2026-12-15)

Before unparking and dispatching implementation:
- Every replacement flowering or buttress parameter must be a developmental cause or propensity, never a sculpted geometric outcome or age-table switch.
- Verify that normal flowering species (`yoshino-cherry` and future flowering presets) flower organically without touching `/supernatural/enabled`.
- Verify across-seed macro-structure divergence and live visual parity on all affected presets (`yoshino-cherry`, `telperion`, `laurelin`, `date-palm`, plus broadleaf/conifer controls).

## Boundaries

- Does not overlap with Phase A (`/surface/lobes`, `/surface/lobeDepth`, `/surface/twistRate`) or Phase B (`retire-80-dead-legacy-rows`).
- Remains parked until Phase A and Phase B land and the owner prioritizes Phase C.
