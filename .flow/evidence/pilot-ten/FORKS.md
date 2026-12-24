# Forks of ghost gum and teak, 24 Dec 2026

**Reached by values, for both.** No engine change, no row that sets a count. Drawn on this branch with the leaf-direction fix (PR #356) merged in.

First real fork: the first place going up the thickest wood where a second stem is at least two thirds as thick, a twentieth of the tree's
height further along. Stems and their angle from upright are read a tenth of the height above it (`measure.patch`, `fork`). In the photographs
the same three are read by eye in pixels, so give them 5 degrees and 0.05 either way.

| | First fork, share of height | Stems at least 2/3 as thick | Angle from upright |
|---|---|---|---|
| **Ghost gum, photograph** (Trephina Gorge) | 0.24 to 0.29 | 3, the leader splits again at once: 4 | 5, 35, 42, 45 |
| Library, 180 years, 4 seeds | 0.42, 0.52, 0.65, 0.78 | 2, 2, 3, 4 | 3 to 62 |
| Last round, 4 seeds | 0.32, 0.50, 0.60, 0.75 | 2, 2, 5, 2 | 1 to 60 |
| **New, 12 seeds** | 0.12 to 0.56, median 0.20 | 3 to 7, median 5 | 2 to 42 |
| **Teak, photograph** (Cairns; top not in the picture) | about 4.5 m up, 0.3 or less | 2, one splits again higher up | 3, 12, then 5 and 30 |
| Library, 120 years, 4 seeds | none, 0.64, 0.86, none | none, 2, 3, none | 2 to 49 |
| Last round, 4 seeds | 0.83, 0.85, 0.79, 0.79 | 4, 2, 2, 4 | 4 to 43 |
| **New, 12 seeds** | 0.12 to 0.66, median 0.18 | 2 to 9, median 5 | 3 to 30 |

Fork below 0.40: ghost gum 10 of 12 seeds, teak 11 of 12.

## Which rows do it

| Row | Ghost gum | Teak | Taken back alone, 4 seeds |
|---|---|---|---|
| `sympodialAbort`: how often the leading bud gives way | 0.15 to 0.6 | 0.02 to 0.35 | forks on 2 of 4 (gum), 1 of 4 (teak) |
| `lateralAngleTarget`: how steeply a young stem rises | 0.8 to 1.35 | 0.79 to 1.4 | gum 3 of 4; teak 0 of 4 |
| `shootOrthotropy`: shoots turn to the sky | 0.13 to 0.65 | 0 to 0.25 | gum 2 of 4; teak 1 of 4 |
| `apicalControl`, with `apicalRelax` and `crownArrest` at 0 | 0.05 | 0.05 | at 0.3: gum 3 of 4, teak 3 of 4 |
| `paStepBranch` 0.2, `sympodialOrderDecay` 0.95 | | | not taken back |

"Forks" here means a first fork below 0.40. Ghost gum also needed `heightScale` 36 to 80, `tropism`, `tropismHi` 0.7 and `lateralPitchHi` 0.6 for its height;
teak `lateralPitchHi` -0.8 so that only the stems are steep and their side branches still spread. Tries: ghost gum 21 and 4 take-aways, teak
22 and 4 take-aways (one over the 25). All in `forks-71.txt` and `forks-185.txt`; the letters are the order of trying.

## Where it still misses

- **Ghost gum:** the real tree has four thick, crooked limbs and little else below the crown. Ours has them, but five to ten thinner limbs leave the trunk at the
  same place, all are too straight, and leaves sit along the whole limb instead of in clouds at its end. Height 21.8 to 26.7 m on 11 seeds (real 27.0), one 32.4.
- **Ghost gum, seeds 7 and 10:** the leader stays ahead to 0.53 and 0.56.
- **Teak:** 4 to 6 stems where the photograph has 2 and then 3; the fork is often half a metre to a metre too low. At 60 years the crown is narrow, 8 to 10 m wide, and
  14 to 18 m high where the last round had 16 to 21 m. At 255 years nothing is won: still a swollen foot, and 28 to 31 m instead of 34.

## The rule behind the thin extra limbs (a finding, no proposal)

A fork sister and a common side branch are the same kind of thing in the grower. Both are born one order above the leader
(`pipeline/grow/propose.rs:753` and `:995`) and grow by the same order-1 rule (`pipeline/grow/arena.rs:78`). They differ in their
share, in the first flush, and in age: the sister gets 0.36 of the age step (`propose.rs:741`, `traits.rs:175`), the side branch the whole step. What a stem is
worth afterwards is `(1 - age)` to the power of apical control, so one setting moves both:

- control low (0.05): the sister keeps up with the leader, and so does every side branch. Many equal limbs.
- control high (0.5 to 0.7, teak sets c1 to c3): side branches thin out, and the sister falls behind too. No fork below 0.51 on any of 12 trees.
- few side buds (`branchReadiness` 0.7 to 0.8: teak d1 to d3, gum b3, g1): a low fork on 1 of 12 and on 2 of 8.

So a tree with few strong stems and weak side branches, which both photographs show, was not reached in these tries. That the shared rule is the
cause is my reading of the code together with these runs; it was not tested by changing the code.
