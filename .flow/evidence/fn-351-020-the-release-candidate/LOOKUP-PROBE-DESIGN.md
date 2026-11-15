# The lookup tree, first measurement: do a limb's decisions need the fine light? 15 Nov 2026

Host's design (Fable), from LOOKUP-TREE-SURVEY.md section 6, analysis B. A probe; nothing enters the candidate.

## Why this number

The owner's ruling of 15 Nov 2026 (RULINGS.md): the year loop is a means; ideally a tree is resolved from age and parameters directly. The host's reframing: what makes a tree dear is not that a part depends on its own year before, it is that every part depends on every other part's fine state through the light. A limb stepped through its own 140 years is 140 steps. If its decisions need only its own key, its bearer's history and a coarse light, a view costs the parts looked at times their age, and the coarse light can itself be stepped year by year on a few hundred cells.

Every decision in the grower is `draw(key, year) < threshold(inputs)`, and the draw is a pure hash (`lineage.rs:37-54`, `advance.rs:24`). So the test is on the thresholds' inputs: replace the light a skeleton axis reads by a coarse one and count the decisions that come out differently.

## The measurement

- **Trees:** oak 40 and 80, beech 40, spruce 40; seeds 1001 to 1004.
- **Axes:** the skeleton, meaning every axis that is not a member (not a lateral of a kind closed by table and shorter than a light cell, COUNTING-PROBE.md). Reported by kind.
- **Decisions replayed, each axis, each year it is open:** every decision whose threshold reads the tip's light or a quantity derived from it in that year: the apex's survival, the unit's size where light sets it, the kinds its buds turn into where light enters, shedding where the light enters directly. The builder lists the decisions found in the code with file and line before replaying; a decision whose input is the subtree's surplus or the balance is listed and replayed with that input as recorded (it is not what this probe varies).
- **Three lights:**
  - (iii) the light the axis really read: must reproduce every recorded decision. This is the check; if it does not hold to the last decision, stop and report.
  - (ii) the coarse light: the tree's own recorded leaf field of that year averaged onto cells of 2 m and of 4 m, the light computed from that by the grower's own law (`exp(-k L)` along the grower's own directions), read at the axis's tip.
  - (i) the mean light of the axis's kind at that age after birth, over the fit seeds 1001 and 1002, applied to 1003 and 1004.
- **Open loop:** a flip's consequences are not followed. Each year's decision is replayed against the recorded tree of that year.

## What is reported

By tree, seed, kind, and age of the axis in bands (1 to 5, 6 to 20, 21 to 40, over 40):

- decisions replayed, and the share that flip under (ii) at 2 m, (ii) at 4 m, and (i);
- for flips of survival: the leaf area at the end age borne by the subtree of the axis whose decision flipped (counted once, at the first flip), as a share of the tree's leaf;
- the distribution of the difference between the fine and the coarse light at the tips (median, p5, p95), by height in the crown in thirds.

## Expected on paper

The light is convex in leaf (`exp(-k L)`), so an averaged leaf field reads darker inside the crown than the true one and brighter in none: flips should be one-sided, towards dying, and concentrated low and inside. The outer shell, where the limbs' leading tips are, reads the open sky either way. So few flips for leaders, many for the inner and lower skeleton. Unknown: the size.

## Bars (host)

- **A real route:** under the 2 m light, survival flips on under 1 % of skeleton axis-years, and the axes flipped bear under 5 % of the tree's leaf, on all four trees.
- **Not a route as stated:** flipped axes bear over a fifth of the leaf, or the 2 m light does no better than the kind's mean.
- **Between:** the result says which kinds and which part of the crown need a finer light, which is the next design.

## The invariant any lookup tree must hold (owner, 15 Nov 2026)

Owner: "but we still need to make sure that it's a continuous function right. growing through time should be coherent still." Recorded as a requirement on the design, not on this probe:

- **Prefix in time.** The tree asked for at age T, cut back to year y, is to the bit the tree asked for at age y. So nothing in the evaluation may read the requested age except as where to stop: every event is keyed by address and year, every size is a sum of yearly increments up to the year, and the coarse light of year y is made from years up to y only, never fitted to the end state.
- **Same at every distance.** What is evaluated for a part does not depend on which other parts the view asked for.
- **The test, exact:** evaluate at T and at T + 1 and compare the first with the second cut back by one year; evaluate a part alone and inside the whole tree and compare.

Between two years the tree would be drawn by interpolating each part's increment. Whether today's draw interpolates between years: unknown, not checked.

## Outside this measurement

Whether a tree made from such laws looks grown; the closed loop; girth, closing and shedding from below; cost; 300 years; neighbours.
