# Result: a small model guides the search

25 December 2026, one measured run by `PROTOCOL.md`, 00:56 to 01:22. **Both bars are met as they were written, but the trees hardly changed.** The large model's cost fell clearly. The teak is no closer to the hand-made version than its own start, and next to the photographs the trial's trees look better on bark and, for the teak, on leaves. The recommendation is not to build this in as it stands.

## Cost: met

| New tokens of the large model | This run | Trial |
|---|---|---|
| Both species | 66,659 | 118,918 |
| **Per species (bar 50,000)** | **33,330** | 59,459 |
| The session's start | 50,736 | 35,818 |
| Per species after the start | 7,962 | 41,550 |
| Read again from the cache, per species | 421,901 | 627,413 |
| Model calls, both | 11 | 18 |
| Minutes, both | 26 | 4.3 |

- 25,171 tokens of this session's start were already in the cache and count as read again; the trial's session had none. Counted as new they make 45,915 per species, still under the bar.
- The trial's session wrote its briefs itself; this one was given them. That saved it some tokens.
- Small model: 1,136 calls and $0.48 for the run, about $0.24 per species. With the tuning before it: 3,545 calls and $1.65 of the $2.

## Result: met, by little

Distance to the hand-made version, mean of three seeds, smaller is closer.

| | Start | Trial | This run | This run: metrics, outline |
|---|---|---|---|---|
| Teak | 0.479 | 0.495 | **0.480** | 0.394, 0.565 |
| Hawthorn | 0.864 | 0.864 | **0.831** | 0.736, 0.926 |

| Seed by seed | Start | Trial | This run |
|---|---|---|---|
| Teak 2, 102, 202 | 0.576, 0.467, 0.541 | 0.585, 0.451, 0.515 | 0.583, 0.436, 0.552 |
| Hawthorn 5, 105, 205 | 0.912, 1.023, 0.865 | 0.912, 1.023, 0.865 | 0.881, 0.989, 0.827 |

What stands behind these numbers:

- **Teak: a win over the trial, not over the start.** The lead of 0.015 is smaller than the difference between seeds, and seed 202 is worse than in the trial. The trial lost ground by letting the leaves hang, as its photograph shows; the hand-made teak's leaves stand. Without that one metric the trial leads, 0.464 to 0.489. This check was made after the run and changes no bar.
- **The gain is nearly all twigs.** Both trees have more branches and twigs than before. Without those two metrics the hawthorn's gain shrinks from 0.033 to 0.003, and the teak is worse than the trial (0.505 to 0.470).
- **The outline did not come closer.** The teak's moved away, 0.469 to 0.565; the hawthorn's stayed, 0.929 to 0.926.
- Against the later hand-made teak of 15:07, which decides nothing, this run is the farthest: 0.646, trial 0.513, start 0.530.

## What the pictures show

`teak.jpg` and `hawthorn.jpg`: photograph, start, trial, this run, hand-made; one camera per species, a row per seed.

- **Teak.** This run and the start have the same limbs on every seed. The crown is looser and a little fuller, the bark somewhat darker. The leaves turned paler and greyer, a fault the brief names. The trunk does not fork low, the foot is not fluted. The trial's teak has darker bark, greener hanging leaves and a lower fork, and looks closer to the photograph.
- **Hawthorn.** The three trees are hard to tell apart in shape. This run has a slightly denser crown; its bark is still tan, where the trial's is dark like the photograph's. The hand-made tree is a broad flowering dome, twice as wide, and no version comes near it.
- **Numbers and picture disagree on the teak:** the numbers put this run before the trial, the picture does not. On the hawthorn the numbers show a small gain that the eye barely finds.

The large model picked both trees and named the same faults, the paler leaves among them.

## What the small model added

| | Teak | Hawthorn |
|---|---|---|
| Rows named | 29 | 31 |
| Rows moved in the picked tree | 12 | 10 |
| Of these, not moved by the trial | 8 | 7 |
| Candidates judged | 141 | 119 |
| Thrown out | 136 | 116 |
| Thrown out wrongly, of those the metrics can tell | 34 of 123 (28 %) | 12 of 95 (13 %) |
| Kept rightly, of those the metrics can tell | 1 of 4 | 2 of 2 |

- New rows moved: on the teak `twigForkProb`, `twigLightSeek`, `twigReachM`, `furrowStrength`, `cambialFluting` and the three rows of the leaf's front colour; on the hawthorn `twigReachM`, leaf `width`, `lobeDepth`, `sizeVariation` and the three rows of the young bark's colour.
- **It threw out all 132 candidates for the form,** in eight searches. 34 of them were closer to the hand-made tree, the best by 0.080 on the teak and 0.052 on the hawthorn. So no fork, limb or crown moved.
- The teak's two picks cancel out: the first came 0.064 closer, the second went 0.064 away again.
- "Wrong" is measured against the hand-made tree, the small model looked at the photograph. For the hawthorn those are different trees, and the metrics see no colour: 36 of the 260 candidates look unchanged to them.

## Recommendation

Do not build the small model into the search. It knows rows worth trying, but its eye does not find a better form, and form is what these trees lack. What did save tokens is that one command runs all searches and the large model opens one sheet per species. That needs no small model and could be tried by itself, with the choice of candidates left to the large model on that sheet.

The rule set beforehand drops the idea if a bar is missed. None was, so the decision is the owner's.

## How to read the bars next time

A bar of "closer than the trial, by any amount" let a teak pass that is no closer than its start. A new comparison should ask for a gain over the start, larger than the difference between seeds, and choose photographs that show the same tree the hand-made version was fitted to.
