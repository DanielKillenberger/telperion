---
id: fn-16-environment-and-damage-response
title: Environment and damage response
after: fn-11-growth-over-time
---

# Environment and damage response

## Conversation Evidence

> user: "those specs are excellent can you $flow-next-capture them?"

This approves the preceding seven-item roadmap, including this outcome. [paraphrase]

## Goal

A growing tree answers what stands beside it and what is cut from it. A solid obstacle takes sky light from the years that follow, and a cut removes wood and changes how the survivor grows on: it sprouts, a lateral takes over a lost leader, or it dies, as the species' own traits decide. Both act on a `GrowthSession` between years, so a consumer applies an event and grows on through the one cycle.

Canopy competition, the first half of R1, is already on `master` (`grow/competition.rs`, `ExternalCanopy`). This spec adds solid obstacles and cuts. Fable scout `s-497` refined it on 13 Dec 2026 and the host locked the calls under Decision Context.

## Architecture

All of it lives in `telperion-core`, engine-independent, behind three types and two session calls.

```rust
// crates/telperion-core/src/lib.rs
pub use pipeline::grow::{CutOutcome, Occluder, Solid};

// crates/telperion-core/src/mesh.rs
impl GrowthSession {
    /// Replace the solid obstacles for subsequent years. Empty restores open sky.
    pub fn set_occluders(&mut self, occluders: Vec<Occluder>);
    /// Remove every part of the tree inside `region`, as drawn in summer.
    pub fn cut(&mut self, region: &Solid) -> Result<CutOutcome>;
}
```

```text
crates/telperion-core/src/pipeline/grow/
  solid.rs              new  Solid: convex, points p with n·p <= d per face, in the
                             receiving tree's Z-up growth coordinates. World
                             constructors take the tree's position and yaw like
                             ExternalCanopy::from_world. One face is a half-space,
                             six a box. validate, ray chord, first segment point inside.
                             Occluder: a Solid and an attenuation per metre
                             (f64::INFINITY is opaque).
  damage.rs             new  cut: sever, remove, compact, restate stocks and reserve.
  light.rs                   occluder optical depth beside the neighbours' on all
                             nine sky rays and on samples outside the lattice.
  arena.rs                   Segment.wound: u8 in a spare padding byte; FLAG_SEVERED.
  sinks.rs propose.rs
  traits.rs                  wound release and reiteration, each exactly zero on an
                             uncut tree. Promotion is applied by damage.rs at the cut.
  convert.rs                 names the stem apices a cut ended (Tree::severed), which
                             foliage/rosette.rs draws no crown on.
  environment_tests.rs  new  occluder tests and what the cut tests share
  cut_tests.rs          new

crates/telperion-render/examples/environment_scenarios.rs
                        new  R14's paired runs, timings and panels.
```

A cut is tested against the drawn summer pose (the sag pass at full leaf load). An axis is severed where its centreline first enters the region. The wood beyond that point goes, with every branch attached to it. The severed segment keeps the cohorts and dormant buds of the share that stays. The arena is compacted, the stocks restated, and the reserve scaled by the share of sapwood carbon that survives.

Three response terms follow a cut:

1. **Wound release.** `wound` is `0..=255`, set at a cut and halved every year. The epicormic wake probability gains `branch_activity * r_release * (wound / 255) * length * light * hydraulics`, with `ModelConstants::r_release = 3.0`.
2. **Reiteration.** A sprout on a severed segment inherits that segment's order, so a sprout on a topped trunk is a new leader.
3. **Promotion.** In the nearest surviving whorl of a severed axis, the lowest-order living apex, then the highest, takes that axis's order — so a primary whorl branch takes over rather than a secondary side twig a few mm higher (confirmed against Norway spruce seed 123 after #193).

## Acceptance Criteria

R1–R3 are the captured outcome. R4–R14 replace them with testable criteria: R4–R6 for R1, R7–R11 for R2 and R11–R14 for R3.

- **R1:** Defined light and competition conditions change subsequent growth in observable, species-plausible ways; no error surface beyond R3. [paraphrase] *Superseded by R4–R6.*
- **R2:** Pruning and breakage alter structure and future development while preserving the surviving specimen; no error surface beyond R3. [paraphrase] *Superseded by R7–R10.*
- **R3:** Compare controlled scenarios with identical starting specimens and documented event histories. Repeated or invalid damage, empty surviving structures and resource limits have explicit behavior; report fidelity and runtime limits. [inferred] *Superseded by R11–R14.*

Obstacles:

- **R4:** The light an occluder takes is exact on all nine sky rays. A sample's loss equals the sum of `share * (1 - exp(-a * chord))` over the rays to `1e-6`, at a lattice node and outside the lattice. A sample inside an opaque solid reads `0`.
- **R5:** Ordinary at seeds 1001, 42 and 123, grown 30 years beside an opaque wall 3 m away, moves its crown centre away from the wall and carries fewer live shoots on the wall side than the same seed in the open, in count and in share.
- **R6:** An invalid occluder (no face, a non-finite number, a zero normal, a negative or NaN attenuation) fails the next `grow_to` with `Error::InvalidInput("occluder")`. An opaque solid that contains the root collar fails it with `Error::InvalidInput("occluder encloses the tree's base")`. Both leave the session unchanged.

Damage:

- **R7:** Every segment that survives whole keeps its key, base, tip, heading, side, length, section, sapwood, age and cohorts bit for bit; only `wound`, and the `order` of a promoted apex, may change. No surviving segment has a removed parent, and `drawn(committed)` builds.
- **R8:** `CutOutcome::removed_carbon` equals the fall in the stocks to `1e-9` relative. Over the 15 years after a cut `max_eps_flow` and `max_eps_stock` stay below `1e-9`.
- **R9:** Ordinary at seeds 1001, 42 and 123, topped at 30% of its height in year 25, carries at least 3 sprouts on pre-cut wood within 2 years. By year 40 it is alive, at least 1.5 times the cut height, with an order-0 tip grown after the cut above the cut.
- **R10:** The traits decide the answer, with no species branch. A Date palm topped below its crown dies with 0 sprouts. A Norway spruce topped at 60% reaches at least 1.4 times the cut height through promotion with 0 sprouts. *The spruce's "0 sprouts" was replaced by the owner on 28 Dec 2026 ("Yes, check the growth instead of the number"): where a side branch takes the lead it stands above every woken shoot, and woken shoots carry at most a tenth of the needles, counted as living leafy shoots, on the tests' own spruce (`a-birch-cut-young-sprouts-again`).* Ordinary with `bud_stock_per_m = 0` sheds a leafless severed stub within 3 years.
- **R11:** An invalid region fails with `Error::InvalidInput("cut region")`. A region that contains the root collar fails with `Error::InvalidInput("the cut leaves no tree")`. A cut that misses, and the same cut repeated, return a zero outcome and leave later growth bit-identical. A cut on a dead tree succeeds.

Invariance, determinism and evidence:

- **R12:** An uncut tree with no occluder, and one whose occluders were set and then cleared, draws the curve and foliage of `master` byte for byte. `size_of::<Segment>()` is unchanged.
- **R13:** Repeat runs of one scenario are bit-identical. `Solid`, `Occluder` and `CutOutcome` serialize under the `json` feature.
- **R14:** `.flow/evidence/fn-16-environment-and-damage-response/SCENARIOS.md` covers the six natural presets: paired runs from one starting specimen, metrics 1, 2, 5 and 15 years after the event, microseconds per cut and per growth year with 0 and 8 occluders, paired stills for the owner's eye, and the recorded fidelity limits.

## Boundaries

- Prevailing wind is not in this spec. It waits for its own spec, `prevailing-wind-shapes-growth`.
- No Wasm binding, web worker, Studio or landscape UI. This PR is the core API, its tests and the paired stills.
- No package version bump and no `CHANGELOG.md` edit: `release/0.3.0` is in flight.
- A full ecosystem, a climate model, root and soil simulation and disease stay outside. [inferred]

## Decision Context

- **Depends on growth over time.** fn-11's first implementation was removed by fn-181 on 2026-10-02. The one cycle that replaced it (fn-384) and its incremental session (fn-387) are on `master`, so the dependency is met.
- **Host calls, 13 Dec 2026.** Keep lateral promotion, which a topped conifer needs. Scale the reserve with the surviving sapwood. Accept weak regrowth from a stump as a recorded limit until the model has a root reserve.
- **Consumer scope.** Core first; the browser surfaces follow once the owner has seen the stills.
- **Built, 13 Dec 2026.** What the build settled, for the host to confirm or overrule.
  - *Promotion happens at the cut.* `damage.rs` hands the order on when the wood is severed, so `pass2.rs` is untouched and no yearly pass reads a cut.
  - *The nearest lateral is the nearest whorl.* The search runs down the cut axis to the first segment whose laterals still bear a living apex, however far, and the lowest-order living apex among that segment's laterals, then the highest, takes the order. Taking the single lateral attached nearest the cut failed R10: on the spruce at seed 1001 it promoted a weak member of the whorl (recruitment 0.45), and the tree stood 5.45 m at year 40 against the 7.24 m R10 asks. The first build took the highest apex within one metre instead, and promoted nothing where the nearest lateral stood further off (review S4).
  - *Lowest order first, then highest (host, 13 Dec 2026).* Ranking by height alone promoted whatever tip stood highest, and an order-2 side twig often stands a few mm above its branch's own tip. After merging #193 (old-tree creep and crown equilibrium) the spruce at seed 123 stood about 5 cm lower at year 25, the cut plane at 4.750 m clipped its nearest whorl's highest branch tips, and a 1 cm order-2 twig born in year 23 (pa 0.291, recruitment 0.668, heading down) took the lead over two intact order-1 tips at 4.699 and 4.615 m. It reached 5.59 m by year 40, under R10's 1.4× the cut. Before the merge it had passed by 1 mm (branch tip 4.795 m, twig 4.794 m). Ranking the lowest-order living apex first, then the highest, promotes the whorl branch's own tip: seed 123 regrows to 10.44 m, and seeds 1001 and 42 keep their heirs and their trees unchanged (10.11 m and 9.50 m). #193's extension and renewal terms were checked year by year and do not hold the heir back.
  - *R7 and `FLAG_SEVERED`.* The wood within one metre of a cut end along its own axis is flagged, whole survivors included, so a sprout there repeats the axis. R7's bit-for-bit list holds; `flags` gains that one bit beside `wound` and a promoted `order`.
  - *A stump bears no rosette.* The first date palm stills drew a dead stump under a full crown of fronds, because the rosette is drawn at every stem apex from the family's table. A stem apex a cut ended now bears none (`Tree::severed`). Leaf bases stay on the stump. Nothing changes on a tree never cut.
  - *Occluders are checked as `grow_to` is entered* (R6), before a pending creep and before a dead tree's year is skipped, so a call that asks for no year refuses too (review S2).
  - *R4 at the lattice's face.* R4 names the two ways a sample is made, a lattice node and the nine-ray sky outside the lattice, and each is exact. Within one cell outside the lattice a sample blends the two, as it blends two nodes inside, so the field has no step at the face and the crown's own shade on the boundary nodes still counts. Review S1 asked for the bare sky there and was declined; `occluder_depth_is_exact_…` pins the blend.
  - *`CutOutcome::severed` counts the axes the cut went through*: one for an axis shortened or cut flush at its joint, a lateral included, and one only for an axis the cut meets again as the wood springs back (review S3, S9).
  - *Three readings of an input.* A line within `1e-12` rad of a face runs beside it, since a sky ray due north carries an east component of `6e-17` and entered a half-space wall to its east (review S8). A box reaches its half extents either way, whatever their sign (S6). A NaN or negative-infinite attenuation is not serialised, since JSON would write `null` and read it back opaque (S5).
- **Recorded limits.** `SCENARIOS.md` lists seven. Two bear on the contract: a cut tests the wood's centreline in the grown pose, so leaves on wood that stays may reach into the region; and a rosette palm's drawn stem stands below its grown stem by the establishment drop, so its stump is drawn lower than the cut plane (8.02 m cut, 6.83 m drawn).

## Requirement coverage

| Requirement | Where |
|---|---|
| R4–R6 | `solid.rs`, `light.rs`, `engine.rs`, `occluder_*` tests |
| R7–R11 | `damage.rs`, `arena.rs`, `sinks.rs`, `propose.rs`, `convert.rs`, `foliage/rosette.rs`, `cut_*` tests |
| R12–R13 | `occluder_*` and `cut_*` tests, `competition_*` unchanged |
| R14 | `.flow/evidence/fn-16-environment-and-damage-response/SCENARIOS.md`, `sheets.sh` and six sheets beside it |
