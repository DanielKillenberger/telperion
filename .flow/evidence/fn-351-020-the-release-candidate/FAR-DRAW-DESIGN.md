# How a thinned tree is drawn so it does not look thin, 15 Nov 2026

Host's design (Fable), from two code readings of 15 Nov (Fable, read-only, on `fn-351-dead-share`). Not built. A probe is dispatched; nothing enters the candidate before the owner has seen its result.

## What the readings changed

**1. The year already leaves unchanged wood alone.** No pass of the year walks the phytomers of a closed axis (`Working::closed`, `grow/cycle/working.rs:105`): the rough layout is incremental (`draw.rs:397`), girth returns 0 for a closed axis (`girth.rs:140`), the deposit and the balance skip it. Wholly dead wood costs the year per axis (the scans of Open, Balance's two vectors, girth's links, Compact) and costs the settle per phytomer, once. So "carry dead shoots cheaply" is mostly done; what is left of it is in the settle. Host's estimate, not measured: under 15 % of an oak's time at 80. **No design is written for it.**

**2. Where the oak's 0.945 s at 80, k = 32 goes (THINNED-PROFILE.md, regrouped by what it scales with):** living apexes (units, rough layout) 35 %; open phytomers (girth) 10 %; held axes (retire, compact, open, balance, allotment) 13 %; the light 16 %, of it 12 % a sweep that costs the same at every k; the settle, per held phytomer, once, 26 %. The cost of a year rises with age because the living tree is larger, 46 % of its growth units being branches (kind 9), which rule D showed cannot be thinned. **There is no single remaining cut for old trees in this list.** Unknown: a route to an old forest in real time.

**3. The renderer already thins leaves by distance** (fn-246, `shaders/leaf.wgsl:72-94`, `select.wgsl:128-143`): a leaf under `THIN_PIXELS = 2` across is kept with share `(across / 2)²` by a hash of its words, and a kept leaf is drawn `1 / sqrt(share)` larger, so the covered area holds.

## The design

A thinned tree is drawn by that same law, with the grower having made the choice instead of the shader.

- **The weight reaches the leaf.** The settle and the conversion carry each axis's weight (today in `AxisReading.weight` only, `reading.rs:13-37`; `Axis` and `pipeline/space.rs` have none). A leaf on wood of weight w is packed with its scale times `sqrt(w)`: w leaves' area in one.
- **k follows from the size on screen, by fn-246's own share.** At a distance where a leaf is `a` pixels across, the shader keeps `(a / 2)²`. Growing one in k is admissible where that share is at most 1 / k: `a <= 2 / sqrt(k)`, so 0.71 px at k = 8 and 0.35 px at k = 32. Nearer than that the tree is grown at a smaller k. A weighted leaf is already one of w, so the shader's share for it is `min(1, w × (a / 2)²)` on its unweighted size `a`, which is the share fn-246 gives a leaf of the weighted size `a × sqrt(w)`: packing the scale times `sqrt(w)` gives this with no shader change. At the admissible distance the share is 1; farther, the shader thins on.
- **Twig wood is left as drawn** in the first probe: at 0.71 px a leaf, a twig of 2 mm is under 0.02 px. Whether the far crown loses tone without it is one of the things measured.
- **No copies at the skipped buds' nodes.** That was the host's first answer to the owner; it needs base-relative shoot geometry, which does not exist (every record is in world coordinates after lay and sag), and the selection stands for an expected k, not for named siblings (`thin.rs:107-110`). Withdrawn for the law above.

## What can go wrong, and the check

The shader picks single leaves evenly; the grower picks whole shoots. At k = 8 a kept 0.9 m shoot is about 6 px long when its leaf is 0.71 px, so the crown may show clumps the evenly thinned crown does not. Expected on paper: covered area equal in expectation; variance higher by clumping; unknown whether visible.

**Probe (headless, feature `thinning`, a probe branch):** the oak, beech and spruce at 40, seeds 1001 and 1007. For k = 8 and 32, each tree is drawn at the admissible distance and at half and twice it, three ways: grown whole and drawn as today (the reference, shader thinning on); grown thinned and drawn with weighted leaves; grown thinned and drawn without the weight (to show what the weight buys). Measured with the measures the repository has (`tests/thinning.rs` `covered`, `examples/leaf_share.rs` crown share, `crown_truth` mean and p95): thinned against reference, beside reference against the other seed's reference at the same distance as the scale of what a different tree looks like. Sheets for the host's eye; the host gives the verdict.

## After the probe, 15 Nov: copies along the bearer, for the middle distance

The probe (FAR-DRAW-PROBE.md, two runs) showed the weighted leaf holds only where a 0.9 m shoot is under about 9 px (k = 8) or 4 px (k = 32): beyond about 90 m and 190 m in a 1080 px view. Nearer, the failure is where the leaf area sits (tufts, oversized leaves), not how much there is, and the skeleton already holds at k = 8 (THINNING-SLICE-2.md). So for the middle distance the kept shoot is drawn again where its skipped siblings would stand, as a rigid copy in world coordinates, which needs no base-relative geometry:

- For every top thinned axis X of weight w on bearer B at node n, the conversion emits X's whole subtree (wood and leaves, leaves at their own size) w − 1 more times. Copy j goes to node n + o_j of B, o_j running +1, −1, +2, −2, ..., kept inside B's phytomers (an offset that falls outside is taken on the other side).
- The copy's transform: the rotation that carries B's heading at n onto B's heading at the target node, then a turn about that heading by j × 137.5 degrees, then the translation that carries X's base to the target node's tip.
- Known wrong, accepted for a tree nobody stands under: a shoot's shape answers to gravity and light in its own place, and a copy keeps its original's.

Probe three draws whole against copies at 800 to 100 px a tree. If copies read as the whole tree at 400 px (a shoot about 30 px, about 28 m away), the ring grown whole shrinks from about 90 m to about 28 m, a tenth of the trees.

**Not in this probe:** the step when a tree changes k as the camera nears (a tree at k = 8 and at k = 1 share their limbs but not their twigs to the bit); the sag of a bearer, which carries one shoot's load where its girth counts k (`sag.rs:129`, `girth.rs:143`).

## Withdrawn, 15 Nov 2026: copies, and thinning wherever the tree is later replaced

The owner looked at the flips and rejected both (RULINGS.md, 15 Nov 2026). The whole tree against the tree grown one in 8 with copies: "so i'm looking two images that are basically different trees. Very visible.." The whole tree against its own tree with one in 8 small shoots kept and the rest copied, limbs identical: "the thing you're serving me still pops very visibly..? it's good that the limbs stay but the foliage varies too much inside the crown".

So nothing in this design enters the candidate. What stands from it as measurement: the weighted leaf holds beyond about 90 m (k = 8) and 190 m (k = 32) in a 1080 px view, and the skeleton holds at k = 8. What it cannot give is a far tree that becomes the near tree without a visible change, because a tree grown thinned and the tree grown whole do not share their twigs.

The work moved to the lookup tree (LOOKUP-TREE-SURVEY.md, LOOKUP-PROBE-DESIGN.md, and LOOKUP-PROBE.md on the probe branch `fn-351-lookup-probe`): every limb a function of its key, the year and a small table, so the part a view asks for is the same part at every distance by construction. The goal log carries each run's result.
