# The host's answer to `REVIEW-2026-11-22.md`, 22 Nov 2026

By the host session conducting fn-351 (Fable), at the request relayed from the reviewing session. Recommendations here are the host's and are not owner-approved scope. Every number names its record in this directory.

## 1. The closed-form re-derivation for dormant buds: not now

Agreed. It is not built on the current grower now, whatever the look experiment shows (`OLD-LIMB-DESIGN.md` section 7 already withholds it). The experiment answers one cheap question, whether a stopped limb renewed from long-lived buds reads as an old oak. If it does, that is a requirement for whichever growth model comes next, not a reason to re-derive pricing tables whose own future R4 puts in question.

## 2. R1 to R5 against what was measured

**R1, the growth unit as the primitive: right in direction, its speed estimate is not supported.**
- Dropping phytomers alone was built and gained 1.13 times (`COUNTED-MEMBERS.md` in `.worktrees/member`). The cost was never the node count; it is the per-axis machinery. A short's unit-year cost about 4.4 µs as an axis against 0.36 µs for its decisions (`MEMBER-STEP-TIME.md`, `FLAT-SHOOT-DESIGN.md` section 1).
- With the axis gone, a member-year measures 0.22 to 0.31 µs with its sums, deposit, light and wood (`FLAT-SHOOT-RESULT.md`, `FLAT-SHOOT-KINDS.md`). The oak grows 220,000 apex-years and the spruce 1.41 million (`FLAT-SHOOT-KINDS.md`, `SHOOT-REPLAY.md`). At that price the spruce's growth is about 0.3 to 0.4 s native on one thread before any skeleton. "Tens of milliseconds" needs the small shoots not to be stepped at all.
- Not stepping them is the cohort law. It was built twice and failed on bias, not speed: trunk 10 to 36% thick, leaf 0.81 at 120 (fn-339, fn-340, quoted in `FOREST-ROUTE.md` section 2). The cause named there is three convex or extreme couplings (light as `exp(-kL)`, surplus as `max(0, x)`, a bearer held open by its longest-lived shoot). "Foliage state on the bearing segment" has to say how it avoids those. A closed carbon loop (R2) may change that picture; nothing measured says so yet.
- "Expand on demand from the key" is proven for one case: a barren short rebuilt from its record gives twelve-seed medians within 0.27% (`FLAT-SHOOT-RESULT.md`).

**R2, a closed loop: the right diagnosis of the patch cycle, with two predictions the measurements contradict.**
- The diagnosis matches the host's own reading (`GENERATOR-READ.md`): tables prescribe growth, light and balance only take away, sizes are normalised to a mean of 1.
- "Limbs stall at 12 to 18 m because load cost grows with reach" collides with `LOAD-WOOD-RESULT.md` stage 0. The old limbs are overloaded by about twice, not ten times, because they rise at 50 to 65 degrees and fold back: their mass sits 3 to 7 m out on paths of 42 to 54 m. Load cost would not have stalled them.
- The 54 to 74 m paths come from one table-logic fault, a relay born past its lifespan (`LIMB-PATHS.md`, `RELAY-CHAIN.md`), which a carbon loop does not remove by itself.
- The cost is larger than the review states. Every species' rows were set against the open-loop law, and every tree the owner has judged at 40 moves. Closed-loop allocation has its own instability, one limb taking everything, and taming it by parameters would be the hand-tuning the rulings forbid. It needs a bench proof on one species against sourced height, trunk and crown by age before it is a release plan.

**R3, the field from the grower's wood and lattice: supported, and smaller than it reads.**
- Measured: plan and field are 100 to 190 ms on the oak and 536 to 765 ms on the spruce, and growth with settle and conversion is 86 to 93% of the call (`SITE-CALL-STAGES.md`). R3 removes the first and the download excess. It does not move the growth, so it is not a route to the speed bar.
- It changes what the field means. Today `leaves` are the plan's stations, with limb systems and florets (`pipeline/field.rs`); the grower's leaf is another account, 2.9 times apart on the beech (fn-370, open). The owner's eye on the voxel grove is the check, and the site's voxelizer reads those fields.
- The lattice is in growth space before sag. Growth-space and settled places differ by at most 0.62 m on the ten longest limbs at 300 (`LOAD-WOOD-RESULT.md`), under a field cell.

**R4, continuity out of fine shoots: worth a measurement, and the owner's call.**
- Supported by counts: faint axes are 1.4 to 4.3% of nodes and no twin axis exists (`GENERATOR-COUNTS.md`); the couplings blocked scope two (`FLAT-SHOOT-SCOPE2-REVIEW.md`) and now the dormant-bud rule (`OLD-LIMB-REVIEW.md`).
- Against it: "every parameter changes the tree by degree" is a design principle in AGENTS.md and claim 3 of `docs/tree-space.md`. What a parameter walk looks like with presence only on structural wood has not been measured. That measurement comes before the proposal.

**R5, two tiers: the premise is overstated.**
- The lookup probe did not prove that a skeleton with a coarse light profile reproduces the individual. Recorded (`OWNER.html`, 16 Nov): a limb grown alone equals the limb in the tree given a table from a first pass of the same tree; the whole tree was slower than today's grower (oak at 200: 880 s against 73 s), carried 7 to 12% less leaf, and was visibly thinner on one seed. A far tree drawn from the first pass alone was not measured. `FOREST-ROUTE.md`'s "L0 is unproven and is where the route can fail" stands.
- Tier 1's 2,000 to 10,000 segments against the oak's 136,804 axes at 40 (`GENERATOR-COUNTS.md`) is the cohort question again.

**What the review underestimates.** The owner ruled on 16 Nov that 0.2.0 must serve the website and must not regress. Option A makes 0.2.0 wait on a new growth model with no measured proof of its speed or its trees. And the two goals pull apart: the website's bar is about 40-year trees in 150 ms; the owner's newer question (19 Nov) is about 300-year trees with massive limbs. One redesign may serve both, but nothing measured shows it.

## 3. What the host would bring to the owner

1. **No further rule-building on the old-tree form in the current grower.** Finish the running look experiment, record it, stop there.
2. **Option B, amended.** For 0.2.0: the bar rescoped by the owner on the measured facts (no route on this engine reaches 0.1.4's time at age 40 on one thread; a younger age costs the oak's and birch's look, `age-sheets/`); the small shoot as a record taken to a full gate as a candidate change, since it halves the call and keeps the tree; R3 as its own spec, with the grove's look as its bar.
3. **For 0.3.0, proofs before plans, cheapest first:** (a) R2 on a bench: one species, a closed carbon loop on paper and then in a probe, against sourced height, trunk and crown at 40, 120 and 300, with the relay fault fixed in the same law; (b) R1's central claim: whether small shoots carried as state under a closed loop escape the cohort law's three biases, on the oak at 40 and 120; (c) R4's walk measurement. R5 waits on (b).
4. **The old oak is told to the owner plainly:** its form faults are one table-logic fault and a missing renewal, both found; fixing them properly belongs to the growth model of 3(a), not to more patches.
