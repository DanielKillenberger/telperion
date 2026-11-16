# Verifying the top-down tree in stages, 16 Nov 2026

Owner, 16 Nov 2026: "I don't want to just throw shit at the wall. I think you can come up with a high confidence approach and verify it cheaply before getting it into 'production'" and, on stages 1 and 2, "yes start with that." Host's plan (Fable). The pass bars below were written at 14:30 on 16 Nov 2026, before any stage ran. All code is throwaway, outside the crates the candidate ships.

## The three open claims

- **A.** The totals of a tree and its limbs follow from traits (DESIGN.md, laws T1 to T4, L1 to L5).
- **B.** Going one level deeper does not visibly change the tree.
- **C.** Parts drawn to add up look grown, not constructed.

## Stage 1: check the paper

A codex review attacks DESIGN.md's laws and arithmetic. A second reader re-reads every coefficient DESIGN.md uses against its source page. Result: a list of errors, each fixed in DESIGN.md with the date, or none.

## Stage 2: claim A as a script, no drawing

A script takes a trait table and prints, for years 1 to 300, the tree's and the limbs' numbers.

- **P1, closure.** A limb's diameter and length come out of the laws alone at every year. No constant enters that DESIGN.md section 6 does not list.
- **P2, range.** Oak and spruce at 40, 80, 120, 200 and 300: height, trunk diameter and crown radius are compared with every measured range DESIGN.md section 4 holds. Pass: each inside its range. A miss is recorded with its size. Fail: any of the three off by more than 30% of the nearest edge of its range, after one round of corrections. A correction is a change of law or a sourced value, never a constant fitted to the miss.
- **P3, a species not looked at.** Scots pine (*Pinus sylvestris*): no preset, not used when the laws were written. One reader collects its traits from sources into `pine-traits.md`. Another collects measured height, trunk and crown by age into `pine-measured.md`. The script's prediction is committed before the host or the script's builder opens `pine-measured.md`. Same bar as P2, with no correction round.
- **P4, by degree.** Each trait times 0.7 and times 1.3, one at a time, on the oak: every output stays finite and moves in the direction written here beforehand. Taller potential height gives a taller tree. More sapwood per leaf gives a thicker trunk. A higher light limit c gives less leaf and a thinner trunk. Stiffer wood gives longer limbs. Denser wood gives shorter limbs. A faster leader gives a taller tree at 40 and the same height limit. The made-up tree of DESIGN.md section 8 gives finite numbers at every year.
- **P5, the two exact checks.** The tree at year y equals the tree at year 300 cut back to y, for every y. A limb computed alone equals the limb in the tree.

## Stage 3: claims B and C on one limb taken down to leaves

Not started. Its pass bars are written before it is built: the owner sees no change when the limb flips between distances, and its film over the years reads as growing to him. The host says first.

## Stop rule

Stage 2 failing after its one correction round, or stage 3 failing, ends the route; the group draw pinned on 16 Nov 2026 is next. Nothing enters the candidate before stage 3 has passed and a whole tree has been shown.

## Results

**Stage 1, codex review, 16 Nov 2026** (`CODEX-REVIEW.md`, sixteen findings; the review backend is codex). The host has checked the working of the five below and accepts them. The design as written does not pass the paper check.

1. **The crown never stops growing** (finding 4). With T2, T3 and T4 coupled as section 8a couples them, a limb's section follows A(y) = A(y−1) + K · A(y−1)^(2/3), so the crown radius rises in a straight line with age for ever and the leaf with its square. Nothing in the laws gives a mature crown. T3's "constant ring area on old trees" does not follow.
2. **The host's crown check was wrong** (finding 5). It compared a limb's length with the crown's radius. With the oak's own angle of 0.5 rad the reach is 3.5 m at 80 against 7.1 to 8.0 measured, and 5.5 m at 300 against 15.7: 51 to 65% short, not "inside or near".
3. **T3's ring is not the pipe model's** (finding 2). Rings of S/N give a sapwood that is the trailing mean of S over N years, not S. The balance is ring(y) = S(y) − S(y−1) + ring(y−N).
4. **T4 uses a standing column's buckling length for a leaning limb** (finding 3). A limb bends under its own weight; a uniform horizontal beam held to a fixed relative droop gives the same 2/3 power, with a different constant that needs its own source.
5. **Section 8a makes the tree a yearly recurrence** (finding 8), not a direct function of age. It is a few hundred numbers a year, but it is not what section 2 claims.

Also accepted: the oak is undefined in year 1 (no limb exists to carry the leaf, finding 1); 3 limbs every second year at 0.4 m a year is 3.75 limbs a metre, not 1.5 (finding 10); the old-crown ring figures of section 4 are not reproducible (finding 6); the map from a shade score to a light fraction has no source (finding 7); section 6 omits about a dozen choices (finding 15). Findings 14 and 16 (zero-limb trees, palms, bamboo, multi-stem) are outside this probe's two levels and stand as limits of the design.

**Stage 1, source check, 16 Nov 2026** (`SOURCE-CHECK.md`, a Fable reader). Most values are in their sources as written. T4's 0.79 and its quarter are both trunk figures, and the sentence quoted under Niklas and Spatz 2004 is not in that paper. T2's light law is a stand's law. The spruce's limbs are 12 to 17 a metre, not 6. E and green density for both woods and Colin and Houllier's coefficients were not confirmed at the source.

**Stage 2, first round, 16 Nov 2026, 14:32 to 14:46** (`probe/RESULTS.md`, built by Opus to DESIGN.md with section 8a). P1 pass. P2: height pass for both species; oak trunk fail, 57 to 58% under its range at 40, 80 and 300; oak crown radius fail, 74% under at 80 and 80% at 300; spruce crown radius a miss of 1.8%. P4 pass on the listed directions, with the quarter times 1.3 giving +359% leaf at 120. P5 pass, but a limb "alone" needed the whole tree. No limb dies on any tree. P3 not run. The first design fails stage 2.

**The correction round** is `DESIGN-2.md`: the loop between leaf, wood and reach is removed. If the corrected design fails P2 or P3, the stop rule applies.

**Stage 1 on the correction, codex, 16 Nov 2026** (`CODEX-REVIEW-2.md`, nine findings). The host has checked the working of these and accepts them. The second design does not pass the paper check either.

1. **No limb can die** (finding 3). With E2 a younger limb's reach is below an older one's at every finite age, by algebra. The crown base never rises. DESIGN-2's death rule is false under its own reach law.
2. **E2 has no support as a law of limbs, and there is evidence against it** (finding 6). Measured shoot extension follows the light a branch gets (Niinemets and Lukjanova 2003, on spruce and Scots pine among others) and its place in the crown (Colin and Houllier), not its age alone.
3. **The wood balance breaks when leaf falls or the ring count changes** (finding 1): it asks for negative rings. Constant sapwood gives rings that repeat every N years, not constant rings.
4. **A limb's leaf is not computed alone** (finding 2). The rule needs every limb's sector and order to add up.
5. **The host's hand arithmetic was 5 to 10% off again** (finding 4), and the trunk depends on choices the design did not pin.

Removing the loop did bound the error (finding 8: leaf per ground and sapwood per leaf act on the trunk with a power of one half).

**Host's reading, 16 Nov 2026 14:55.** Two designs by the host in one afternoon have each failed review within minutes. What survived both: the height curve, leaf as a measured amount per ground covered, and the pipe model as bookkeeping. What did not survive either time: any law of the host's for how a crown develops, that is how limbs extend, share the leaf and die. That is the part today's grower does from the bottom up, with light. The correction round is spent. By the stop rule the route as designed ends here; the decision is the owner's.

Stage 2's script was started on the design before this review returned. Its numbers will show finding 1 in figures; they do not rescue the laws.
