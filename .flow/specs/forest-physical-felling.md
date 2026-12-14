---
id: forest-physical-felling
title: Physical tree felling - a hinged fall on one descriptor lane, a rooted stump, and a crown that bends its neighbours
after: fast-live-forest-growth
---

## Goal

G2 of `living-forest-cinema-goal`. A tree in the forest can be picked, cut about 0.6 m above its root collar and felled: the tree over the cut turns on a hinge at the cut as a rod under gravity, lands on the slope it falls to, bounces once or twice and lies; its stump stays rooted; the log can later be cleared. While it falls its crown presses on the trees it passes, which bend and spring back. From the year it is cut it shades no one, so its neighbours grow into the light it leaves. No mesh is rebuilt for any of it.

## Acceptance Criteria

- **R1. The cut, the stump and the hinge.** `ForestTreeGpu.fell = (axis.x, axis.z, tilt, cut)` in the tree's own frame is the whole fall on the GPU: all zero while the tree stands (dormant), a negative tilt once the log is cleared. Every forest pass turns what is over the cut about the pivot `(0, cut, 0)` by the same rule (`shaders/forest_fell.wgsl`): the tessellated wood, the baked far wood of the shadow and mirror passes, the leaves, their selection and their shadows. The tessellator (`forest_curve.wgsl`) ends the rooted span that crosses the cut at the cut plane and closes both faces, the stump's top and the log's butt, as level faces in that plane the wood shader draws as sapwood round a warmer heart: each vertex of a cut's ring slides to the cut's height along the span of the trunk that crosses the cut, the same span for the stump and for the wood over it, so a leaning or bent trunk is sawn level too and the two faces are one ring; limbs that droop below the cut still turn, by a bit in their limb word. A cleared log collapses to nothing and the stump stays. `cut_height_m` defaults to 0.6 and is a quarter of the height for a tree too short for that.
- **R2. The fall.** `forest/felling.rs`, no device: `theta'' = (3g / 2L) sin(theta)` with `L` the height over the cut, stepped at 1/240 s whatever the frame time, every finite second of a frame stepped however long the frame was; a push sized so the first strike comes between 2.2 and 3.0 s; the aim the caller names, else downhill, else on level ground away from the eye; the rest angle where the tree's envelope (three bole spheres of 3 % of the height, between 0.25 and 0.6 m and never over a tenth of the height, and four crown spheres resting on a quarter of their radius) first touches the ground under it, uphill or down; restitution 0.18 until a strike slower than 0.06 rad/s. States `Standing`, `Falling`, `Resting`, `StumpOnly`.
- **R3. The crown bends its neighbours.** While it moves, a fall gives seven spheres along trunk and crown, each with the velocity `omega x r` of its centre. `ForestRenderer::step_felling` merges them, as contacts pushing 0.35 of a wind-drag unit per m/s, with the caller's own (`set_contacts`). Trees within a falling tree's reach are ranked first for Hero detail, and streamed ones are asked for first (`wanted_heroes`), so their limbs take the blow; they sway at the full limb wind however small they stand on screen, from the cut until the limbs it struck are still. A test proves a neighbour's limb bends more than 3 degrees and springs back.
- **R4. Picking, ground, the page's API, and the light it leaves.** `pick_tree` (the bole a cylinder with its two ends, the crown an ellipsoid, standing trees only), `terrain_height_at`, `fell_tree`, `step_felling`, `set_tree_stump_only`, `clear_fallen_logs`, `felling_contacts`, `felling_states`, and the same on `WebForestRenderer` (`pickTree`, `terrainHeightAt`, `fellTree`, `stepFelling`, `setTreeStumpOnly`, `clearFallenLogs`, `fellingContactsJson`, `fellingStatesJson`). `ForestGrowth.fellTree(id)` removes the tree's crown from the exchange at once, stops its growth at the last year its worker grew, shows it at that year, and disturbs its neighbourhood; a test on the real grower shows the neighbour's leaf area gain over the next fifteen years.
- **R5. Seen.** Native stills on the RTX 3080 of the fall at 40 degrees, the lying log with its stump on a slope, the cut faces, and the stump alone.

## Decisions

- **One lane, no second mesh.** The hinge is a degree of the tree's descriptor, zero where no tree is cut. The cut faces come from the tessellator the wood is already drawn by, so a standing forest's bytes and cost are unchanged.
- **The log stays on its hinge.** It turns about the cut and lies with its butt on the stump, as a tree held by its hinge wood does. It does not slide off or roll.
- **The crown rests on a quarter of its radius.** A rigid crown either floats or sinks into the ground; sunk reads as boughs folded under the weight, floating reads as wrong. The trunk of the still's oak lies 91 degrees from upright on an 8.5 degree downhill.
- **The 2.2 to 3.0 s window is kept by the push.** A 5 m tree needs a lighter push than the feller's 0.12 rad/s and a 45 m one a harder (0.32 rad/s); between them the push is 0.12. A real 45 m tree takes about twice as long. The window is the goal's.
- **A cut tree answers no contact and no wind above the cut.** Its own envelope would bend it, and a turned crown swaying about its old axis reads as broken.
- **A cut tree's flowers are not drawn.** The Hero flower pass draws through a look-at camera in the tree's frame, which cannot carry a turned tree; the leaves and wood, which are the forest's shared passes, do.
- **Reach, not distance to the eye.** A tree within `length + crown radius` of a falling one is Hero-ranked ahead of the nearest tree for as long as the fall lasts. The cost is bounded by the trees one crown can reach.
- **`fellTree` counts the years the tree will not grow as shown**, so a valley felled while it grows still reaches maturity. The worker may be years ahead of the screen when the tree is cut: the tree is then shown at the worker's last year (a pack that is waiting, or one asked for at that year, which grows nothing), and a Hero is answered only once the screen is at that year, so the placed tree and its Hero never differ in age.
- **The cut face leaves the wood shader after every screen derivative.** Chrome's compiler refuses a derivative after a branch that differs between pixels; naga and every native test accept it. Found by compiling the shipped modules in headless Chromium (`tint-compile.mjs`); a unit test now holds the order.

## Review round 1 (gpt-6.3-astra, 14 Dec 2026)

`NEEDS_WORK` on `9a7beb4c8`; all seven findings fixed, each with a test that is red on that commit.

- **S1. A promoted neighbour's limbs were not drawn bending under the valley's policy.** Its Hero glide starts at 121 px, so a smaller tree had a limb-wind share of zero and no limb range. A tree a fall bears on (`under_fall`: in a falling tree's reach, or in a landed one's with its limbs still moving) now has a limb-wind target of 1 whatever its distance; its leaf and twig detail still glide with distance. The streamed-neighbour test runs under the valley's policy and reads `wind_meta` as uploaded.
- **S2. A tree felled with its worker years ahead of the screen lost its Hero.** See the decision on `fellTree` above.
- **S3. A sapling settled almost upright.** The 0.25 m least bole radius stood a 0.8 m sapling's envelope in the ground. The bole is now at most a tenth of the height, which leaves every tree a fifth of its height clear while it stands, and the rest angle is searched from the first tilt that is clear. A 0.8 m sapling lies at 106.5 degrees: hinged a quarter of its height up, its tip is on the ground.
- **S4. A leaning trunk's cut was not level.** R1 above.
- **S5. A long frame lost fall time.** The 250 ms cap is gone; R2 above.
- **S6. Picking missed the bole from above.** R4 above: the cylinder has ends, and a ray that enters over the wall is followed to them.
- **S7. Clearing the forest mid-fall left the falls' contacts pressing.** `clear` now forgets the falls and rebuilds the merged contacts from the caller's own.

## Review round 2 (gpt-6.3-astra, 14 Dec 2026)

S1 to S7 confirmed fixed on `1f0eb1f6f`; two regressions of those fixes found and fixed, each with a test run red first.

- **S8. The fall could keep the previous year's geometry.** `ForestGrowth.fellTree` returns the tree's index while the forest may still show an earlier year than the worker's last, and a fall begun then took that year's height, envelope and rest angle and kept them when the last year arrived. Both sides now hold. The renderer refits: a cut tree drawn anew (`update_packed_tree`, `update_tree_streaming`) gives its fall the envelope of the tree now standing (`refit_fell`, `Fall::regrow`), so the bounds, the pressing spheres and the rest angle are that tree's; the cut height, the aim, the tilt and the state are the fall's own and stay (while angular speed is nudged up if a taller refit would otherwise miss the `2.2–3.0 s` first-strike window — S10), a lying log lies on its new envelope, and a falling one is not left past its new rest angle. The growth hands off cleanly: a last year that is waiting is placed inside `fellTree`, before the fall can begin, where the forest can take it that frame; one still with its worker arrives as that tree's next state and nothing else does. The fall may therefore begin at once, and `fellTree` keeps returning the index alone.
- **S9. A bent trunk's two cut faces parted.** The stump slid its ring along the span that crosses the cut, the wood over it along its own first span, which starts at the cut and ends a point higher; where the trunk bends there the two differ (3.0 cm on the fixture). Both now slide along the crossing span (`FellSegment.across`).

## Open

- **No page calls the API yet.** Click-to-fell, the per-frame `stepFelling`, and the HUD are not wired in `apps/landscape/landscape.tsx`, so G2's browser test of the neighbour's deflection does not exist; the Rust tests stand for it (`RESULT.md`).
- **The live harness proof is `inconclusive`.** Neither MergeFoundry's session browser (`requestAdapter()` is null) nor headless Chromium (software adapter only) has a hardware WebGPU adapter on this host, so `landscape.html` was not seen drawing this change. What stands in: every native GPU suite on the RTX 3080, and every shipped WGSL module compiled by Chromium's own compiler.
- **The far wood's shadow at the hinge.** Shadow and mirror passes draw the baked far wood, which has no cut: a triangle that crosses the cut plane stretches from stump to log in the shadow map while the tree turns. Not seen in the stills; a cut in the far mesh would need a rebuild the spec forbids.
- **Falling through.** The fall presses on its neighbours but is not stopped by them: a tree felled straight at another passes through its trunk. Lodging against a neighbour is a different motion.
- **A tree that keeps growing after it is cut** keeps its fall and its cut height, refitted to each year's envelope (`refit_fell`); the cut moves only where that year's trunk would have it inside its last span, to that span's top ("Shipped to master"). `ForestGrowth.fellTree` stops the growth at the worker's last year, so the page sees at most that one refit; if it lands mid-fall, the log steps from the shown year to the last one where it is.

## Shipped to master (14 Dec 2026)

Extracted from `goal/living-forest-cinema` at `aef270243` (PR #226, closed unmerged) with `fast-live-forest-growth` and the four species. The goal's `/world` app, the page that calls this API, stays on that branch with `forest-cinema-visual-polish`; so do `heroBendDegrees`, `treeDiagnostics` and `topTree`, which were added for that page's checks. On the extracted branch the felling suites ran on the RTX 3080 inside the gate, and `npm run test:landscape` passed on `landscape.html`, which draws the changed forest shaders and fells nothing.

Decided in the extraction's review, rounds 1 and 2:

- **The ground callback is `Send + Sync`**, so the native `ForestRenderer` stays both, as it was before a forest could be felled; a test holds it.
- **The felled tree keeps its Hero rank.** It is the tree the eye follows and two tests hold its promotion (`a_fall_promotes_the_trees_within_its_reach`, `a_fall_streams_in_the_heroes_within_its_reach`). Every tree a fall bears on, the falling one among them, is ranked first alike, and among those the earlier tree in the forest's order takes a slot first. The default policy keeps four Heroes; with one slot a policy cannot show both the fall and a bending neighbour, and that order says which.
- **No cut crosses a trunk's last span.** The tessellator draws the wood between the cut and the top of the span it crosses from the trunk's next span, and the last has none: a cut inside it would lose that wood (up to 17 cm under the crown of a date palm in its first nine years, where a caller's own `cut_height_m` can reach it; no other shipped family's trunk ends under a quarter of its height). So a cut that would land inside the last span is made at its top: the whole trunk stays as the stump, closed by its face, and the crown turns from there. `Fall::begin` and a refit both hold it, from the two heights each packed tree carries (`trunk_top`). `no_cut_crosses_a_grown_trunks_last_span` asks for the default cut, sixty heights up the tree and the middle of the last span of every shipped family at nine ages from 1 to 40, at both details, with root collars and without, and finds wood over every cut; both details pack the same trunk, so a Hero is cut where its forest curve is. A cut over the trunk's top is still made where asked, as before. The shader is unchanged; a GPU test draws the stump of a cut at the top.

## Evidence

`.flow/evidence/forest-physical-felling/RESULT.md` and `FRICTION.md`. `felling-sheet.jpg`, the four stills beside it and `tint-compile.mjs` are at `aef270243` under the same directory.
