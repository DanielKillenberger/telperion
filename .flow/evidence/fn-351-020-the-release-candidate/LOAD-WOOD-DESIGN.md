# Wood laid for the load a limb carries: design for a throwaway build, 19 Nov 2026

Host's design (Fable), 19 Nov 2026 11:40. Owner, 19 Nov 2026, on the old oak: "seems like the branches are too thin for how long they are. Like spaghetti. doesn't seem natural"; on the host's proposal of a rule built on load: "yes go". It is built on a throwaway branch; nothing enters the candidate before the owner has seen the sheets.

**Tags.** [measured] with its record. [source] with its record in `LIMB-SOURCES.md`. [code] read by the host in `.worktrees/cand` at `3f06c3be6` (`girth.rs` in full, `sag.rs` to line 140). [arithmetic]. [estimate] the host's. [unknown].

## 1. What is wrong, measured

- On the candidate's oak, the median length to a living tip over basal diameter of limbs 10 cm and thicker rises with the tree's age: 37 to 42 at 40, 101 to 115 at 120, 142 to 178 at 300. Limbs of 17 to 27 cm at the base reach 42 to 57 m along their path [measured: `OLD-OAK-LIMBS.md`].
- A real limb gets stouter as it lengthens. Slenderness of 100 to 125 belongs to young branches and falls past about 3 m; the one large oak limb on record is 27.1 m on 1.09 m, 25 [source].
- Measured self-weight bending stress along primary branches is about 11 MPa in 40 species (mean 11.1, range 5.2 to 18.9) [source: Tarsia et al. 2007, abstract only]. Green white oak breaks at 57 MPa [source: Wood Handbook 2010, full text]. A horizontal limb of 25 m and 0.3 m would carry 14 to 82 MPa of its own bare wood [arithmetic in `LIMB-SOURCES.md`].

## 2. Why the generator does it

Wood is laid by one rule: each year a phytomer's sapwood is made up to what the leaf above it needs (`girth::lay`, `ring`) [code]. Nothing reads the weight a phytomer carries. A long limb with little leaf is therefore thin, however far it reaches. The settle's sag bends the tree under a load in its own units and growth never reads it back (`sag.rs`, head) [code].

## 3. The rule

**Each year's ring is as wide as the leaf's need or the load's need, whichever is the greater.**

In `girth::lay`'s pass from the tips down, beside the leaf above, each open phytomer is given the load beyond its base: the mass of all wood beyond it and that mass's first moment, in the places the grower's rough layout holds that year. From them:

```text
M      = g × | horizontal part of (moment − mass × base) |      bending moment at its base, N m
T_load = π × (4 M / (π × stress))^(2/3)                           the section that holds M at `stress`
laid   = max(0, need − kept, T_load − T)                          one ring
T += laid        S = kept + laid
```

- `need`, `kept`, `T`, `S` are today's (`ring`) [code]. With `T_load` at or under `T` the ring is today's to the bit.
- The section is a full circle: its modulus is `π r³ / 4`, so `r = (4 M / (π stress))^(1/3)` [arithmetic].
- **Mass** is green wood: each phytomer's `density × T × length`. Leaf mass is left out: a crown of 1,500 m² weighs a few hundred kilograms against tonnes of wood [estimate], and no row states leaf mass. The trunk carries only what leans.
- **A phytomer's own length** counts half beyond its base, as a uniform piece's does.
- **Standing dead wood still weighs.** A closed subtree's load at its base is taken when it closes and given to its bearer every year after, unchanged, since its wood no longer changes. A retired subtree's `Stand` keeps that load and gives it until its fade gives none. Closed wood itself lays nothing, as today.
- **Growth reads nothing new.** The balance, the allotment, the light and the units are untouched; only the ring is wider. Sapwood is larger than the leaf asked where the load set the ring, so the next years' leaf need is met for longer; that is accepted.

**Two values, both from sources, and the rule dormant without them:**

| Value | Where | Value for the oak | Source |
|---|---|---|---|
| `stress`, the bending stress a living limb holds itself to | one constant of the rule, not a species row | 11.1 MPa | Tarsia et al. 2007: measured across 40 tree and shrub species, so it is not the oak's. [abstract only: to be read in full text before it could enter the candidate] |
| `density`, green wood, kg/m³ | a row of the species' form, absent on every other preset | 1,000 | Wood Handbook 2010, Table 5-3a and moisture: specific gravity 0.60 at 64 to 78% moisture, 984 to 1,068. It is Quercus alba's; Oregon white oak is not in the table. [listed estimate: a congener's value] |

A species with no `density` lays no load wood: the rule changes the tree by degree and is absent where its row is.

## 4. What this does not do, said before it is built

- **It does not shorten a limb.** Our limbs run 54 to 74 m and the crown spreads 34 to 55 m against the champion's 27.7 m [measured; source]. A real limb that outgrows its support fails or dies back. That needs wood to cost something (a ring the leaf can pay for) and a limb past its strength to fail; both are a second step and the owner's to approve, with their own sources.
- **It does not straighten a limb.** The path is 1.6 to 2.3 times the straight line on the thin long runs [measured]; no source was found for real oaks.
- **Wind is not in it.** The 11.1 MPa is a measured self-weight stress, so the rule is held to self-weight.

## 5. Expected, on paper

- A uniform horizontal limb's own stress at its base is `2 × density × g × L² / r` [arithmetic]. At 40 years a limb of 4 m and 10 cm carries 6.3 MPa, under the rule's stress, so young trees should change little; one of 4 m and 5 cm carries 12.6 MPa and would thicken slightly [arithmetic].
- At 300 the long thin runs (17 to 27 cm, tens of metres) are far over 11.1 MPa today by the sources' arithmetic for a 25 m limb. Held to it they need at least 0.37 to 0.74 m at the base before the load of their own laterals [arithmetic in `LIMB-SOURCES.md`]. **Expected median slenderness of limbs of 10 cm and more at 300: about 50 to 90, from 142 to 178** [estimate: lengths unchanged, bases two to three times as thick].
- The trunk at 1.3 m should move little where the tree stands upright [estimate]; reported.

## 6. The build

Branch `fn-351-load-wood` from `fn-351-candidate` (`3f06c3be6`), worktree `.worktrees/loadwood`, local only. The rule in `girth::lay`; the closed and retired loads where closing and retirement are decided; the row `form.density`; the constant. No other pass changes.

**Stage 0, before any change:** with a reader only, each limb's bending stress at its base today (the same `M` and section modulus), on the oak at 40, 120 and 300, seeds 1001, 1007, 1012: the distribution over limbs of 5 cm and more, and how many pass 11.1 and 57 MPa. This replaces the estimate above with a count before the rule is switched on.

**Bars, written before the build:**

- **The rule holds:** after each year's pass no open phytomer's stress at its base is over `stress` by more than 1%, counted on the oak at 300, seed 1007.
- **Dormant:** every preset but the oak keeps its digest; the oak with the `density` row removed keeps its own (`catalogue_identity` otherwise re-pinned for the oak only, which the generator-evolution rule allows on a throwaway branch).
- **Slenderness at 300,** by `OLD-OAK-LIMBS.md`'s reader, the three seeds: the median for limbs of 10 cm and more at or under 100 on each seed. Expected 50 to 90. Over 130 on any seed means the rule does not act where the eye saw the fault, and the builder stops and reports the stage 0 counts beside it.
- **Reported without a bar:** the same table at 40, 80, 120 and 200; height, spread, trunk at 1.3 m and the year's leaf at every age; twelve-seed medians at 40 against the candidate; the tree's wood volume; growth and settle seconds on the oak at 40, seed 1001, one thread, rule off and on.
- **Sheets for the owner:** the oak at 300, seeds 1001, 1007 and 1012, in leaf and bare, the candidate above and the build below on the camera of `oak-spread/sheet-300.jpg`; and the oak at 40 and 120, seed 1001, the same pair.

## 7. What the builder may not decide

The rule's form, the two values, what counts as load, and anything a pass other than the wood's reads. A question on any of these goes into the report and that part stops.

## 8. Corrections after review, 19 Nov 2026 17:25

Astra (`gpt-6-astra`, medium, read-only) reviewed sections 1 to 7 against the code; its text is `LOAD-WOOD-REVIEW.md`. The host's rulings. **Where this section and an earlier one differ, this section holds.**

1. **The ring is solved against the phytomer's own new mass.** `M` at a phytomer's base includes its own wood at the section being laid. The builder solves `T_load` and `M(T)` together (a few fixed-point steps, to 0.1%), stores the result, and hands the stored, updated mass and moment to its bearer. The stress bar is read on the stored f32 values.
2. **A retired subtree weighs nothing.** A `Stand` means its fade is zero for good: the wood is gone (`shed.rs`). Section 3's "a `Stand` keeps that load" is withdrawn.
3. **A closed subtree's load** is taken where closure is found (`Working::open_from`), before retirement can clear its phytomers, kept per axis through compaction, each closed descendant counted once. It is given in full until the subtree is a `Stand`. If the retirement's own evaluation already yields the subtree's fade that year at no extra pass, the load is given at that fade instead; the builder reports which it built. Wood that rests on the ground is not relieved of its load here as sag relieves it; the builder counts the limbs it concerns at 300.
4. **Load wood is not sapwood.** The leaf's ring is laid as today and enters `S`; what the load asks beyond it enters `T` only:

   ```text
   leaf_ring = max(0, need − kept)          S = kept + leaf_ring
   load_ring = max(0, T_load − (T + leaf_ring))
   T += leaf_ring + load_ring
   ```

   So the oak's sapwood rows still state the sapwood a unit of leaf holds, and a loaded limb does not go years without a leaf ring. Section 3's `S = kept + laid` is replaced by this.
5. **The moment is the whole gravitational torque about the base,** `g × hypot` of the horizontal components, as section 3 has it. On a limb that runs out of its own plane part of that is torsion; taking it all as bending is the rule's stated simplification.
6. **A relay's load enters its bearer where it is attached,** as sag places it (`geometry::attach`), not at the tip as the leaf pass places its leaf. An open axis with no phytomer passes its children's loads on.
7. **Moments are summed in f64 about the phytomer's own base** (relative places), to keep the subtraction of large numbers out of it. `girth::lays` also answers for a species with a `density` row. A settle on a copy does not write the load cache; a pause equals a growth through; `Tree::upward`'s child order is kept.
8. **Stage 0 reads more than counts.** Per limb of 5 cm and more: the stress in growth space (what the rule reads), the mass beyond the base, the horizontal distance of that mass's centre from the base, the base's inclination, and the taper. It also says how far growth-space places are from the settled tree's (the settled tree adds sag), on the ten longest limbs.
9. **The expectation of 50 to 90 is withdrawn as unsupported.** The review shows a limb's path and reach do not fix its moment: one measured run has 50.6 m of path and 1.1 m of horizontal tip reach. Stage 0's stresses are the expectation. The bar of 100 at 300 stays as what the owner's eye asked for, not as a prediction, and "stop over 130" stays.
10. **Reported, not bounded:** the largest ring a phytomer lays in one year as a share of its section; laterals thicker at their base than their bearer at that node (two limbs pulling opposite ways cancel on their bearer); the trunk's change at 1.3 m, since a trunk under a lopsided crown bends too; height, spread and tortuosity of the settled tree, since thicker wood sags less.
11. **Not established, and said to the owner:** that 11.1 MPa, a mean over 40 species' primary branches read from an abstract, is the right target for every phytomer of a 300-year oak.
