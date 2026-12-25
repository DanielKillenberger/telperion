---
id: a-leaf-corner-is-cheap-to-draw-and-the-forest-s-cost-is
title: "A leaf corner is cheap to draw and the forest's cost is checked"
---

## Goal

Our forest renderer became 3.4 times slower between 11 and 25 Dec 2026 and no check noticed: the native flight over 1,024 trees at 1920x1080 went from a mean of 13.6 ms of card time (`16303e797`) to 46.2 ms (`d6991c087`), same poses and nearly the same number of leaves. The prototype of our renderer inside three.js found where it goes: the shaded leaf pass hands 14 values from each leaf corner to the pixel (7 on 11 Dec), and a trial with the 6 that vary over a leaf halved that pass, 22.7 to 11.7 ms from above and 69.8 to 35.5 on the ground (1,000 trees, 2560x1440, RTX 3080). This spec takes that saving without changing the picture, and puts a check on the cost.

Evidence: `RESULT.md` on branch `prototype/native-trees-in-three`, under `.flow/evidence/prototype-our-renderer-draws-the-trees-inside-a-three-js/`, with the trial's patch `counts/few-values.patch`. The trial replaced the other values by constants, so its colours are wrong: it shows the cost only.

## Acceptance Criteria

- **R1:** The shaded leaf pass hands from corner to pixel only what varies over a leaf, plus what names its leaf or material. The rest is worked out once a leaf or read at the pixel, whichever measures faster. The forest's leaves and the single tree's leaves keep one shading code.
- **R2:** Same picture: stills of a spruce, pine, birch, oak and the Sargent cherry, at 5, 25, 50 and 100 m, sun behind and ahead, before and after. Differences are rounding only, or each is shown enlarged to the host with its cause.
- **R3:** The shaded leaf pass costs at most 0.6 of today's card time in both the high and the ground view of the prototype's wood at 2560x1440, measured before and after in one session on an otherwise idle card.
- **R4:** Laying the leaves' depth first (#353) is measured again after R1, high and ground, at 1080p and 1440p. It stays only where it saves time on the RTX 3080 and does not cost on it; otherwise the host gets the numbers with those of the machine it was built for, and decides.
- **R5:** A checked number for the forest's cost: the drawing half of the gate fails when the values handed over, or the vertices and triangles drawn for a fixed small wood and poses, grow past a written ceiling. These are counts, so they do not depend on what else runs. The card time of the same poses is printed with it and compared by hand, not judged, unless the builder shows from repeated runs that a bound on time holds on a busy desk.
- **R6:** The native flight's mean before and after, same poses, in the evidence. Review and both halves of the gate are green, and the landscape page passes its live check.

## Boundaries

- No change to how a leaf looks, to detail limits or to grouping: those are in `a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is` and the limits spec after it.
- `a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is` is being built at the same time and changes how groups are chosen, stored and stretched. This spec stays in the shading of leaves and in what the vertex stage hands over. Whoever lands second merges the other's work.
- WebGPU's own limits hold; no extension that only some cards have becomes a requirement.

## Decision Context

- Written by the host on 25 Dec 2026 from the prototype's measurements. It is the first of the steps that decide whether our renderer inside three.js holds the speed bar, and it helps the landscape page, the native flight and the film whatever comes of that.
- Builder, 25 Dec 2026: what a leaf has all over itself is looked up at the pixel, not worked out in the vertex stage and handed over flat. On the same wood with 120 trees the lookup took the shaded pass from 31.4 to 16.1 ms on the ground at 1440p, handing over twelve flat words took it to 22.3 (R1).
- Builder, 25 Dec 2026: the corner hands over the seed of a blade's edge with its name. The seed says which samples of a pixel the blade takes; worked out again at the pixel it could round apart and redraw edge pixels (review, round 1). With it at hand, the pixel looks up the rest only for a blade that is seen (R1, R2).
- Host, 25 Dec 2026: the leaves' depth pass of #353 is removed, with what only served it. It costs time in nearly every view on an RTX 3080 and an M3 Max, #353's own view included (R4). This replaces the decision of the same day to keep it for now.
- Builder, 25 Dec 2026: the cost check has a ceiling for each pass, because the shadows' vertices would hide a leaf pass drawn twice inside one sum. It counts with a feature only test builds ask for, and skips by name where a card has none (R5).
- Host, 25 Dec 2026: R3 is missed and 0.67 is accepted instead of 0.6, because a cheaper key changes edge pixels and further machinery is not worth it. The remaining cost goes to `leaf-detail-in-the-forest-goes-only-as-fine-as-the-eye-sees` (R3).
- Builder, 25 Dec 2026: of two leaves equally near, the later one is still seen, as with the depth pass, so that removing it does not change the picture (R2, R4).
