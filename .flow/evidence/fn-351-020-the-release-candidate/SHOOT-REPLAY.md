# The small shoot replayed alone: plan and bars, 16 Nov 2026

Host's plan (Fable), written 16 Nov 2026 at 20:50, before the probe exists. A measurement on a throwaway branch; nothing enters the candidate. It follows `GENERATOR-READ.md` section 6.

## The question

`GENERATOR-COUNTS.md` found that short axes bearing nothing hold 74 to 87% of the nodes six of the seven branching presets lay. The reading says such a shoot's whole life is decided by a handful of its own inputs, and that everything else the grower does for it a node at a time serves nothing. Two things are not known:

1. Whether that is true to the shoot: given only its key, its kind, its birth, its height and the light it stands in each year, does it live, grow, shed and die exactly as it did in the tree?
2. What its decisions cost in a loop written for them. Inside today's machinery they were measured at about 0.5 µs a shoot-year (`COUNTED-MEMBERS.md`, quoted in `FOREST-ROUTE.md`), and the flat record's estimate of 0.26 to 0.30 s for the oak at 40 rests on that.

## The class

**T**: an axis whose laid length at the end of its growth is under 0.5 m and that never bore a lateral, a continuation, a relay or a sleeping bud. It is known only at the end, which is enough for a replay. A design would need the class at birth, so the probe also reports, for each physiological age, the axes made and how many were T.

## The probe

1. **Trace.** In a normal growth, for every axis that ends as T: its lineage key, age (PA), birth cycle, bearer and node, its base's place and height above the root collar; and for each year it is open: the light read at its tip, its size from the allotment, its kept share, its balance terms (light, cost, memory before and after, the verdict), whether its unit survived, the nodes it laid, the leaf area it deposited, and how and when its apex ended. Also each year's light lattice.
2. **Replay.** A standalone loop over the trace that recomputes each T shoot's life from its key, PA, birth, height and the yearly inputs, with the grower's own arithmetic (the contract's thresholds, `lineage`'s draws, `contract::shed`'s walk for one lateral), holding no axis, no phytomer, no pencil and no working-set entry: a fixed-size record a shoot.
3. **Compare** every recomputed fate with the traced one.

## Bars, written before the run

- **R1, a function of its own inputs.** With the traced tip light, size and kept share as inputs, the replay gives every T shoot's traced fate (each year's survival, nodes laid, leaf, shed verdict, and its end) exactly, on every T shoot. Expected: all of them [paper: the code read shows no other input]. Any mismatch is a coupling the reading missed, and is listed by its cause. R1 failing on more than a handful of shoots with no cause found stops the route.
- **R2, the light at the base.** The same replay with the light read from that year's lattice at the shoot's base. Reported: the share of T shoots whose fate changes at all, and the change in total leaf deposited a year. Expected: under 1% of shoots [estimate, the host's, from the 0.0073 mean difference in `GENERATOR-COUNTS.md` C]. Over 5% means the base is not a good enough place and the tip must be estimated; that is a finding, not a stop.
- **R3, the cost.** User-space instructions a T shoot-year in the replay loop, the trace already in memory: the loop run once and eleven times, the difference over ten. Expected: 300 to 1,000 [estimate, the host's: a few keyed hashes, eight lattice loads, two of the contract's logs]. Over 2,000 a shoot-year gains nothing on today's measured cost and ends this as a route to the website's time.
- **R4, the projection, arithmetic only.** For each tree: T shoot-years times R3, plus today's instructions for the same growth times the share of nodes laid that are not T, against today's instructions. It is a projection from two measured numbers and is labelled as one.
- **R5, the class at birth.** For each PA: axes made, and how many ended T.

## Trees

Oregon white oak at 40, seeds 1001 and 1; Norway spruce, silver birch, European beech and the ordinary tree at 40, seed 1.

## Results

(Appended by the probe's builder.)
