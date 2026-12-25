# First real run: hawthorn and witch hazel (R7)

24 December 2026. R7 names four species. Hawthorn and witch hazel are here, at the versions the owner called good enough (`species/pilot-ten-approved`, 3eedd480b). Teak, Norway spruce and ghost gum have a spec of their own, `teak-spruce-and-ghost-gum-go-through-the-qa-run`. The severe findings of the six species approved before are sorted in [SIX.md](SIX.md), and the gaps of all eight stand in [GAPS.md](GAPS.md).

## In short

- **Both species are "not finished".** Hawthorn: 3 severe faults, 2 open and 1 an engine gap. Witch hazel: 6, 5 open and 1 an engine gap. The owner calls both good enough. Both statements hold: "at reach" asks whether a move is left, not whether the tree will do.
- **The guard's first real answer goes against the owner.** On the hawthorn both judges, blind, found the version *before* the retuning closer to the photograph. By R3 the change would go back. It does not: the owner's word counts, and nobody has retuned the tree.
- **Judging is cheap**, about 96,000 new tokens and 4 minutes for each species with the guard. The repair by the maker was not measured.

## The owner's word, the first real check of the maker

| Species | Owner, 24 December, 15:35 | The two judges, before against after | Result of the run |
|---|---|---|---|
| Hawthorn | "Good enough" | first: before; second: before. The change goes back | not finished |
| Witch hazel | "Good enough (youg one has way too many leaves especially lower down the bush)" | first: before; second: after. The change stays | not finished |
| Norway spruce | "Not yet (big one is too regular and drooping isn't there and it needs to be thinner towards the end of the branch like tips.)" | not run | open, next spec |
| Teak | "Not yet (doesn't fork it's branches and has too many to regular branches directly off the trunk)" | not run | open, next spec |

The owner judged the new versions. They have not been asked to pick between before and after; the pictures below are for that.

On the hawthorn the judges say that the older crown is a rounder dome, and the new one a tiered, peaked cone with sweeping low limbs. The pictures show that difference. One species cannot tell whether the guard sees something the owner let pass, or objects to a tree that is better in other ways. Until more picks are in, a joint objection on a tree the owner has approved is shown to the owner and changes nothing.

## Before and after

Three trees each, seeds 21 to 23, one camera for each species. Upper row before the retuning, lower row after. The figure is 1.75 m tall. "Before" is the family file before the maker's first change; both are drawn by the generator the owner's page used.

![Hawthorn, 58 years](hawthorn-before-after.jpg)

![Witch hazel, 49 years](witch-hazel-before-after.jpg)

| Measured on the three trees | Before | After |
|---|---|---|
| Hawthorn, height and width | 5.9 to 6.2 m, 10.7 to 12.2 m | 7.2 to 7.5 m, 13.3 to 15.0 m |
| Witch hazel, height and width | 4.9 to 5.0 m, 7.4 to 7.6 m | 5.3 to 5.6 m, 6.1 to 6.7 m |

## What ran, and what did not

Facts and photographs, measuring and drawing, two judges (Astra 6.3 and Opus 5.6, new sessions), the list, the endings, the result and the guard ran on both species. Every judge's session was read afterwards: each opened its own prompt and pictures and nothing else that could tell it the answer.

- **No repair round followed.** A species the owner calls good enough is not changed again without their word. So the loop has now run once from facts to result, and its way back, from an open fault to the maker and again to the judges, has still not run.
- **The maker had worked before this run**, by hand and with the owner's words, not from the sorted faults.
- **The moves named below were looked at, not kept.** Fifteen settings show which parameter acts on a fault, thirteen of them at two seeds. No judge has seen them.

## Time and tokens for each species

| Step | Time | New tokens | Cached |
|---|---|---|---|
| Measuring, drawing, and the guard's pictures | 2.6 min | none | none |
| Both judges | 50 s | 48,000 | 212,000 |
| Both judges of the guard | 35 s | 48,000 | 244,000 |
| Trying the moves, 21 pictures a species | 2 min | not measured | |
| Facts and photographs | not measured again: 4 min, 79,000 (`scripts/tree-check/README.md`) | | |
| Repair by the maker | not measured; one repair was 17 min, 250,000 | | |

Half of what the two species took together, in two sessions a judge. Waiting for the shared queue is left out.

A judge took about 24,000 tokens a species here, two species in a session, against 9,000 to 13,000 in a session of ten: the start of a session is shared. Judge ten at a time. The guard has work only after a repair. The earlier estimate for the other 190 species, 9 M new tokens to judge each once and 60 M with one repair each, stands; this run gives no reason to lower it.

## What the two still lack

### 022 Common hawthorn (*Crataegus monogyna*)

- **open** H, major: Peaked crowns with broad lower shelves replace the rounded, irregularly arching dome (repairable, seen in a picture on two seeds: `boughUpturn` -1.5 back to 0 rounds the top; `crownClearFrac` 0.2 to 0.3 with `crownClearStrength` 6 to 9 lifts the lowest limbs off the ground. No try reached the photograph's closed dome)
- engine gap R, major: Uniformly scattered flower clusters lack the photograph’s irregular masses and green gaps (`flowers-sit-on-the-lit-side-of-a-branch-and-leave-the-shade`).
- **open** S, major: 13 to 15 m wide at 7 m high; should be nearer 9 to 10 m (not known: nine tries left the crown about as wide, and `apicalControl` 0.05 to 0.15 with `apicalRelaxHeightM` back made it wider; `shootMaxM` down is not tried)
- note, first judge: L:minor:Angular blunt lobes lack the finer spreading divisions and teeth
- note, first judge: B:minor:Trunk meets ground abruptly with little irregular root flare
- note, second judge: K:minor:one leader runs to the top with level limbs; should divide into rising limbs
- note, second judge: F:minor:petals angular and flat, no red stamens; should be rounded with visible stamens
- note, second judge: L:minor:leaves blunt with few lobes; should be more deeply and finely lobed
- note, second judge: B:minor:trunk meets the ground without root flare; should widen into roots
- note, second judge: W:minor:thin flowering shoots hang beside the old trunk foot; should be bare there

### 009 American witch hazel (*Hamamelis virginiana*)

- **open** K, major: Closely bundled stems separate above ground instead of spreading independently from the base (repairable, seen in a picture on two seeds: `basitony` 0.7 to 0.85, `basalStoolSpread` 0.4 to 1, `basalDecumbency` 0.1 to 0.35 and `budStockPerM` 30 to 18 together part the stems at the ground. More stems is what the owner had called too many branches)
- **open** H, major: Separated upright plumes replace the irregular interlocking crown of crooked limbs (tried once: `boughUpturn` 0.8 to 0.3 closes the crown a little on one of two seeds; `twigReachM` up is not tried)
- engine gap N, major: April crown nearly bare where the same-age photograph shows substantial foliage (`a-spring-leaf-is-full-size-within-weeks`).
- **open** D, major: Leaves stack along ascending shoots instead of spreading in overlapping drooping sprays (repairable, seen in a picture on two seeds: `/canopy/upward` 0 to -0.75 lets the blades hang, -1.5 more so)
- **open** R, major: Repeated straight leafy shoots lack the irregular zigzags of real twigs (not known: no parameter bends a twig at each leaf; `wanderRadPerM` 1.2 up is the one try before it can be called a gap)
- **open** F, major: no flowers in month 10, when sources say it flowers (repairable, tried in part: at a later date (`displayPhase` 0.86 and 0.9) hardly a flower shows, so `oldWoodFlowering` 0.09 has to go up as well)
- note, first judge: L:minor:Smooth symmetrical blades lack wavy margins and oblique bases
- note, first judge: B:minor:Repeated horizontal scratches lack the uneven texture of mature bark
- note, second judge: H:minor:crown splits into separate upswept plumes with gaps; should be continuous and finely twigged
- note, second judge: L:minor:leaf edges smooth, veins faint; should be coarsely wavy-toothed and strongly veined
- note, second judge: B:minor:regular dark cross dashes resemble cherry bark; should be plainer, slightly scaly
- note, second judge: C:minor:abrupt solid green patches among yellow; should turn colour more gradually
- note, second judge: V:minor:specimen 2 has a tuft of bare twigs at its top
- note, measured: H:unsure:spread 6.41 m, no source above 4 m

## Recommendation, not decided

1. Show the owner before and after of the hawthorn and take their pick. It is the first evidence on whether the guard deserves a say.
2. Repair the witch hazel only if the owner wants it: leaves that hang (`/canopy/upward` down) and stems parted at the ground are both seen in a picture. The young bush with too many leaves low down is a fault the check did not find, since it looks at one age.
