---
id: multistem-and-caudex-trunk
title: Codominant stems forked at any height, and a pachycaul bottle-trunk swell
after: decurrent-crown-apical-relax
---

# Codominant stems forked at any height, and a pachycaul bottle-trunk swell

## Context

Two trunk forms had no place in the tree space. A tree of several stems (coppiced hazel, river birch, a silver birch clump, a low-forked oak, a beech forked at four metres) could not be grown: the grower holds every lateral back as a branch, and `/skeleton/habit/stems` is a retired legacy row. A swollen water-storing bole (baobab, Queensland bottle tree, silk floss) could not be drawn: the pipe model gives a stem the girth its leaf pays for and nothing more.

The first build of this spec counted stems at the ground (`basalStems`, `basalSpreadRad`: extra collar segments at `z = 0`). The owner declined it (Daniel, 15 Dec 2026: "Can stems branch higher up than just at the bottom? having a stem number param that just branches at the bottom seems too crude too me. multiple stems are just thick branches really... i think replace with the unified design is the right approach"). The counter, its file `grow/basal.rs` and both rows are removed. A stem is now a branch that grew as one: one law, `stemFork` and `stemForkHeightM`, on the grower's ordinary branching. The swell (`trunkSwell`, `trunkSwellAt`), which had passed its visual gate, is kept as it was.

Named `multistem-clump`, `codominant-stems` and `caudex-swell` in `capability::EXPRESSED`: a clump is the same law with its fork at the ground, kept as its own name because a request names it that way.

## Requirements

- **R1 — five rows, dormant at their defaults** (wires `471–475`, `Site::Traits` ranks `43–47`, catalogue `471 -> 476`):

  | Row | Range | Default | Unit | Blend |
  |---|---|---|---|---|
  | `/traits/form/stemFork` | `[0, 1]` | `0.0` | - | linear |
  | `/traits/form/stemForkHeightM` | `[0, 20]` | `0.0` | m | coupled, follows `stemFork > 0` |
  | `/traits/form/stemForkSpreadM` | `[0.3, 12]` | `2.0` | m | coupled, follows `stemFork > 0` |
  | `/traits/form/trunkSwell` | `[0, 3.0]` | `0.0` | multiple | linear |
  | `/traits/form/trunkSwellAt` | `[0.1, 0.85]` | `0.45` | share of bole | coupled, follows `trunkSwell > 0` |

- **R2 — one law grows every stem.** No stem is seated by hand: each is a lateral the grower's own branching (`propose.rs`) bore, carrying a continuous `Segment::stem_share` in `[0, 1]` (one on the first stem, zero on an ordinary branch). A bud at height `z` is likely to grow as a stem by `p = stemFork · exp(−u²/2)` with `u = (z − height) / spread`, a normal bell about the tree's own fork height and spread (R3, R8). Each bud draws its own lot `d` in `[0, 1)` from its key and takes the share `smoothstep(0.7d′, 0.7d′ + 0.3, p) · lineage(parent)`, where `d′` is the lot made harder by the bell's width (R8): none where `p` is zero, the whole lineage at `p = 1` under a bell no wider than half a metre (under a wider one the unlucky stay branches even at its peak, R8), and between them a rise over 0.3 of likelihood, so a fixed seed moves without a jump as a row is dragged. `lineage = parent.stem_share · ½^order`, so a stem reiterates less than the one it left and a branch not at all. The share moves a branch toward a stem by degree in each rule that tells the two apart: its physiological age steps by `1 − share` of a branch's, it grows upright by its share, the leader's hold on it by reach falls with `share²`, it draws carbon by the leader's standing, lower-bole self-pruning spares it, and creep, roll, shade-bending and the ground's lift treat it as a limb by `1 − share`. The tree stays one graph on root node 0, in one light field and one carbon solve.
- **R3 — the fork height is the species' favoured height, not a ring every tree forks at** (owner, 15 Dec 2026: "the stemForkHeight shouldn't be a hardcoded value either? species might be more likely to have multiple stems at certain heights but we should have different structures for different seeds"). Each tree draws, from its root key, its own fork height within 0.6 of `stemForkSpreadM` of `stemForkHeightM` (never further than that height itself, so a fork at the ground stays at the ground) and its own spread, 0.75 to 1.25 of `stemForkSpreadM`. With each bud's own lot (R2), seeds of one species differ in how many stems they bear and where those leave, and one seed grows the same tree every time. At `stemForkHeightM = 0` the collar's first laterals are seated on the collar's own wood, from 2 cm up over 0.45 of the tree's spread, so under a narrow spread the stems leave the ground together; at 1.5 m and 4 m the stems leave a single bole about that height. A fork the tree never reaches (more than six of its spreads away) changes nothing.
- **R4 — `trunkSwell` multiplies the clear bole's girth by `1 + trunkSwell · bell(h)`**, unchanged from the first build: the bell is C², one at `trunkSwellAt`, seven tenths at the collar (`swell::FOOT`) and zero at the crown's base; the root swells with the foot and its roots are laid out for that girth; bark is laid in metres, so no girth stretches it.
- **R5 — blends.** `blend.rs` mixes all five rows in `mixed` and `centroid`. The three coupled rows follow the ends that are awake: an unforked end has no fork height or spread to give, an unswollen end no peak.
- **R8 — the spread is the species' own, and widening it staggers the fork without multiplying it** (owner, 15 Dec 2026, 18:56: the fork's distribution along the trunk is to be per species with a smooth Gaussian tail, replacing the fixed compact band that drew a tight broom at 4 m). `stemForkSpreadM` is the standard deviation of the bell `stemFork` follows along the trunk. The buds the fork releases are the bell's share between the heights a flush crosses, by the normal distribution, four at full `stemFork` however wide the bell is. A bell wider than half a metre holds more of the species' own buds, so each bud's lot is harder to draw by `0.5 m / spread`, and the stems it bears stay about as many, further apart. The collar's buds stand for the part of the bell the ground cut off and are spared that thinning by that share, so a wide fork at the ground keeps stems low on the trunk and staggers others above. The bell ends exactly six spreads from its height.
- **R6 — proof.** `multistem_caudex_tests.rs` holds the tests; RTX 3080 stills of a birch forked at 0, 1.5 and 4 m, a strength walk at 1.5 m and a synthetic baobab are in the evidence.
- **R7 — untouched.** No shipped `.values` preset or pin file changes; every shipped preset grows the tree it grew, to the bit. No species branch, no cap on stems, shoots or leaves.

## Owned Paths

- `crates/telperion-core/src/pipeline/grow/{traits_form.rs,traits.rs,trait_curves.rs,arena.rs,engine.rs,propose.rs,solver.rs,sinks.rs,pass2.rs,sag.rs,convert.rs,swell.rs,mod.rs}`, `multistem_caudex_tests.rs`, `{crown_tests.rs,environment_tests.rs}` (call sites); `grow/basal.rs` removed
- `crates/telperion-core/src/{blend.rs,capability.rs,ranges.rs,tree.rs}`, `pipeline/surface/samples.rs`, `pipeline/roots.rs`
- `crates/telperion-core/src/catalogue/tests.rs`, `suite/sweep.rs`, `tests/catalogue_identity.rs`
- `docs/parameters.md`, `docs/pipeline.md` (one sentence), `docs/generation-limits-inventory.json`, `src/browser/{parameters,presets}.generated.ts`
- `apps/studio/trees.ts`, `tests/public-library.test.ts`
- `.flow/specs/multistem-and-caudex-trunk.md`, `.flow/evidence/multistem-and-caudex-trunk/`

## Decision Context

Rebuilt on `feat/multistem-and-caudex-trunk` at `47ca4f50a`, merged with master at `6bb189b63` (#246), where the highest wire is `470`.

### The fork

- **A stem is a branch with a share, not a kind.** `Segment::stem_share` is an `f32` beside `recruitment`; `Segment::reiterated()` reads it as zero on order 0, whose rules are already a stem's. Every rule is written `(1 − share) · branch term` or behind `share > 0`, so a tree with `stemFork = 0` runs the arithmetic it ran, bit for bit: the eleven pinned arena digests and every shipped preset's tree are unchanged, which is the proof.
- **Where the leader lets go, buds are released** `[inferred]`. A young birch bears no lateral for its first years, so a fork at the ground had nothing to promote. The fork zone releases buds of its own: `4 · stemFork · lineage` over the whole zone (`STEM_FORK_BUDS`), counted as the envelope's integral between the heights a flush crosses, so a flush split in two releases what the whole one did and a zone the tree has not reached releases exactly nothing. Four is not a cap: it is the expected number the zone adds, beside whatever the species' own branching bears there.
- **A clump's stems stand on the collar** `[inferred]`. With the fork at the ground the collar's first laterals are seated along the collar segment itself (`fork_seat`: `max(the tree's fork height, 2 cm) + 0.45 · the tree's spread · hash`), by `1 − (1 − stemFork)²` of the way from where the flush would bear them, so a weak fork moves them a little. A lateral stood on a segment's tip before; these stand part-way along one, which the arena allows and `convert.rs` now draws: a collar that seats stems is drawn with a ring every 5 cm, each seated stem leaves the ring nearest its seat, and the collar's girth above a seat is the wood the stems have not taken, never under its continuation's.
- **Stems of a fork stand alike** `[inferred]`. Three rules held a codominant stem back as a branch and each is eased by the share. Apical dominance by reach (`junction`): a branch is held by its reach from the stem it left, a stem by `share²` less. Sink strength: a stem's apex in the leader's shade drew little and fell behind for good, so a stem draws by the leader's standing, by its share. And when a reiterated stem overtops the first, the first is no longer on the main path; it is then treated as a stem beside the leader by that stem's share (`lead_share`), so which stem leads does not pick a winner.
- **The ground does not stand a stem up.** `sag.rs` lifts a limb whose axis nears the ground (`0.25 m + radius`). A stem seated at 10 cm was lifted to vertical every year, and four stems were drawn as one bole a metre tall. The lift, with creep's compliance, roll and shade-bending, now applies by `1 − share`.
- **A lot per bud, a zone per tree** `[inferred]`. The first rebuild gave every bud in the zone the same share, `stemFork · env(z)`, so every seed forked at the same metre into the same bouquet, and the owner asked for different structures from different seeds. The share is now a draw against that likelihood. The constants: a drift of 0.6 spread and a spread of 0.75 to 1.25 (owner, 15 Dec 2026, 18:56; `FORK_HEIGHT_DRIFT`), and a rise over 0.3 of likelihood fitted by eye on the birch (`FORK_DRAW_SOFT`). Under the earlier band, at `stemFork 0.9` and 1.5 m, four seeds bore 3, 6, 5 and 8 standing stems; under the bell at the default spread of 2 m they bear 3, 6, 4 and 4, from 1.15 m to 4.1 m. `stemFork` now reads as how many buds become stems rather than how far each does: at 0.35 seed 42 bears none, at 0.70 two, at 1.00 four.
- **The spread is a row, and a normal bell** (owner, 15 Dec 2026, 18:56). The band `1 m + stemForkHeightM / 8` with its compact `(1 − u²)²` envelope is gone: at 4 m it gathered six alike stems within a metre, a broom. The bell is `exp(−u²/2)` by the pinned `exp_fixed`, less its height at six spreads so it ends at exactly zero there (1.5e-8 of its peak), which keeps a fork out of reach bit-identical to no fork. The bud release integrates it by Abramowitz and Stegun's 7.1.26 (within 1e-7), no new dependency.
- **The lot is harder under a wide bell** `[inferred]`. The owner's law, `p(z) = stemFork · exp(−u²/2)` with a normalized release, was built first as written and measured: every one of the species' own laterals inside the bell also draws against it, so at `stemForkSpreadM 3.5` and 4 m the birch bore 15 to 23 standing stems on four seeds (5 to 8 at 0.8 m). Each bud's lot is therefore divided by `min(1, 0.5 m / spread)` (`FORK_DENSE_M`): 3 to 6 stems at 0.8 m, 2 to 7 at 3.5 m. Half a metre is where the earlier band's forks were liked; it is fitted by eye.
- **The ground folds the bell onto the collar** `[inferred]`. With that thinning alone a wide fork at the ground bore no basal stem (0 to 2 stems, none under 3 m, and a single-stemmed tree on two seeds of four). The collar's own flush is spared the thinning by the share of the bell under the ground, a half at `stemForkHeightM 0`: narrow at the ground stays a clump under 0.3 m, and `3.5 m` bears 2 to 5 stems from 0.5 m to 4.8 m.
- **`Segment` is 144 bytes, was 136.** The share is four bytes and the struct's alignment is eight. Its cost in memory and time was not measured.

### The swell (unchanged from the first build, kept for the record)

- **The bole is read off the foliage** `[inferred]`. `swell::clear_bole` ends the bole where the leaf the stem still carries has fallen by a twentieth of what it carries at the collar (`BOLE_LEAF_SHARE = 0.05`), at the node that ends that segment. A bole is whole segments.
- **The swelling is drawn, not grown.** The arena keeps its pipe-model sections; `Boles::swell` multiplies node radii at conversion. Carbon, mechanics and light see the stem that grew. The first build scaled a growing clump stem's swelling by its `recruitment`; with the counter gone every first stem is whole and the swelling is `1 + trunkSwell · bell(h)`.
- **A swollen axis is straightened**, each bole node toward the collar-to-crown-base chord by `1 / girth²`, and the bell is laid on the bole's drawn length.
- **A swollen bole is drawn with 24 rings** (`BOLE_RINGS`), whole multiples of the segments' own nodes, so every node the tree had keeps its place and key.
- **The surface eases grown wood, not the bell.** `Tree::swollen` carries each bole node's swelling; `surface/samples.rs::girths` eases `radius / swelling` and lays the swelling back.
- **Coupled blends.** `blend::led` weights each end by share times how awake it is (`stemFork`, `trunkSwell`), falls back to the shares when no end is awake, and holds its mean between the lowest and highest value it weighed.
- **The roots follow the foot** `[inferred]`: `r0` is the swollen radius, the budget is taken on the radii the wood grew to (`Tree::as_grown`).

### Review of the rebuild

- **A sprout is a stem by the law, not by the wood it stands on** (review round 1, S1). A sprout woken on a stem's uncut wood took that stem's whole share; it now takes `stem_share_born` at its height, and only a sprout that replaces a cut axis keeps the axis's share.
- **The rings are reserved** (security round 1, X1). The nodes a swollen bole or a seated collar adds are counted and reserved fallibly before emission, so the named memory refusal covers them.
- **A shoot seated on the collar is marked at birth** (review rounds 3 and 4, S4 and S5). With a lot per bud, a lateral the fork seats along the collar may draw no share; the converter seated only shoots with one, so such a branch was joined to the collar's tip and hung 0.4 to 0.75 m down to its own base. Reading the seat from the shoot's position instead was wrong too: the years bend the collar, the trunk's continuation no longer starts exactly on its tip, and any positive `stemFork` then ringed the collar and split the trunk's run. A lateral `fork_seat` puts on the collar's wood now carries `FLAG_SEATED` from birth, and the converter reads that flag alone; the share still sets the wood a seated shoot takes. In both rounds the security lens found nothing.
- **A stem seated past the collar's end stands as any branch does** (review round 6, S7, declined). The reviewer read that widening the spread moves a seat across the collar's end, where the stem's junction passes from the collar's nearest ring to the tip of the flush above. That is how every lateral of every tree is joined, to its flush's tip, and the flush is short: on four seeds at `stemFork 1`, the ground and spreads from 0.7 to 12 m, with seed 13 walked across the 2.93 m the reviewer named, no junction under 4 m hangs over 0.12 m, the unforked tree's own figure. `a_stem_seated_past_the_collar_stands_as_any_branch_does` holds it under 0.15 m. Joining seated stems to interior nodes of an ordinary flush would change how master joins laterals.
- **The catalogue digests move with the rows** (S2, declined). `tests/catalogue_identity.rs` hashes the serialized families; four appended rows re-pin its four digests (again for `stemForkSpreadM`), as every row-adding change has. The grown trees' pins do not move.

### Limits inventory

`docs/generation-limits-inventory.json` loses `basal.rs`'s two sites and gains the fork's, each a fraction's clamp or added drawing detail; none bounds growth.

## Known limits, measured or read, not fixed here

- A stem's own branches keep `order + 1`, so a stem forked off the trunk bears order-2 boughs where the trunk bears order-1. Their vigour follows the species' order rows, which is why forked birches stand 10 to 12 m where the single stem stands 14.8 m at the same age.
- With the fork at the ground, a lateral's seat crosses from the flush onto the collar near `stemFork = 0.12`; the node it is drawn from changes there. It is then a twig a few centimetres long, and the strength walk bounds the step's wood.
- At a high fork a tree may carry many leaders (six standing at 4 m on the birch, eight on one seed at 1.5 m): every bud whose lot passes is promoted, and nothing counts them.
- A stem either takes the leader's place over forty years or falls behind, so the walk is steep where a bud's lot is passed: between `stemFork` 0.606 and 0.608 the three thickest stems' section moves 6.6%. It is continuous, and the tests bound a 0.002 step at 10% of that section, 3% of the tree's wood along the strength and 5% along the height.
- Stems seated on one collar are drawn through each other's wood where they leave it; no union of their surfaces is built.
- A cut through the collar itself fells the tree, stems and all, as a cut through any trunk does.
- Twigs seated on a swollen bole attach at the unswollen arena radius and are buried in the swelling.
- A root too thin to be drawn on the tree that grew may be drawn under a swollen foot, and with a `coarseRootRatio` near zero the roots' existing refusal can then be reached where the unswollen tree passed (read from the formulas, not run).
- A palm's retained leaf bases are stood out of the bark as drawn, so on a swollen palm they are longer and thicker.
- The foot's share of the peak is a constant (`FOOT = 0.7`), not a row.
- `Tree::swollen` is not stored; a tree rebuilt from stored nodes alone is drawn with the fork easing on its bell.
- The 0-to-first-swelling step, and the first seated stem, add rings: continuous in shape, not in vertex count.
- Growth is discrete below a seed shoot: the walk tests bound a step's change at that grain, not at zero.

## Reviews

The first build (the stem counter, since removed), on `Main Codex`:

```
Flow-Review: 27364b731fca4dba94775a3e9a4debc82045567d NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S1
Flow-Review: 57c52d4a56ad6d68a43e7783aeb7319b670d10ba NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: f34873115a8d009db0548b48cae0c479b6cdd693 NEEDS_WORK round=3 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: 850276e25f419f81308fd21a63cccee7d37b7131 SHIP round=4 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: 79f8f9da4afd545b2a0cdf97a21c64a2d9f9c3bf SHIP round=5 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-
Flow-Review: aacb4dbfeb076ee086cd8011ab9a9b88f416b3c4 NEEDS_WORK round=6 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S9
Flow-Review: c265f4f04bbe49892fb3b19505010b92d18afa1a NEEDS_WORK round=7 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-
Flow-Review: 3996683922acd9d703bbe51a874db32d3d16f2b7 SHIP round=8 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
```

The rebuild (the codominant fork), a code reviewer and a security reviewer each round, on `Main Codex`. Its rounds are counted from one, for the rebuild's own dispatch; the conducting session owns the counter:

```
Flow-Review: 6b41980ee0382c04f75ce1d5a4b511711d7762e2 NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S2
Flow-Review: 82b9ba01877de74555d2f35564e4c2af03de2b46 SHIP round=2 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S2
Flow-Review: 171f0ec94c7de6a69dd62651b19deaf85c8046e4 NEEDS_WORK round=3 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: 26f3b494029b0edaedf8890b2d31a1a2967400e7 NEEDS_WORK round=4 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: 06ae29450e081ef86537a2c2e6a148dba9edc8c0 SHIP round=5 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: 60af459535f7593d3037397ae35f78111a17f0b4 NEEDS_WORK round=6 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S7
Flow-Review: 7f90dd759d71552fff8ec96384a64a9addf469d8 SHIP round=7 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S7
```

Rounds 6 and 7 are the spread's delta review, on the same two reviewers; the conducting session allowed rounds 6 to 8.

Evidence: [RESULT.md](../evidence/multistem-and-caudex-trunk/RESULT.md).

## Digest

`[inferred]`: each bud's share rises over 0.3 of likelihood; the fork releases four buds over its bell; a bud's lot is harder by `0.5 m / spread` and the collar's buds are spared by the bell's share under the ground; a clump's stems are seated from 2 cm up over 0.45 of the spread; a stem draws carbon by the leader's standing and an overtopped first stem is a stem beside its leader; the bole's end is where a twentieth of the stem's leaf has left it; the roots are sized to the swollen foot.

Thesis: a stem is a branch that grew as one, by a share the fork's height and strength give it at birth, and a bottle trunk is a bell laid on the clear bole at conversion; both vanish at their defaults.

| | Criterion | Proof |
|---|---|---|
| R1 | five rows, wires 471–475, dormant | `catalogue::tests`, `catalogue_identity`, `fork_height_and_peak_are_dormant_while_their_rows_sleep` |
| R2 | one law, by degree, no pop | `a_stronger_fork_grows_thicker_and_taller_stems`, `every_fork_builds_sound_wood_roots_and_wind`, `a_cut_through_a_reiterated_stem_leaves_the_tree_growing`, `a_sprout_on_a_stem_is_a_branch_above_the_fork` |
| R3 | fork about 0, 1.5 and 4 m, different on every seed | `the_fork_height_is_where_the_stems_leave`, `stems_at_the_collar_stand_on_its_wood`, `seeds_of_one_species_fork_at_their_own_heights` |
| R4 | C² bell, 3× at the peak, crown seated | `the_bell_is_twice_continuously_differentiable`, `a_swollen_bole_is_three_times_as_wide_and_seats_its_crown`, `a_walk_of_the_swelling_has_no_pop` |
| R5 | coupled blends | `blend::rows_a_dormant_end_cannot_draw_follow_the_end_that_is_awake` |
| R8 | spread staggers, does not multiply; no pop | `a_wider_spread_staggers_the_fork_up_the_trunk`, `a_wide_fork_at_the_ground_stands_low_and_staggered`, `a_walk_of_the_spread_has_no_pop` |
| R6 | vocabulary and stills | `the_vocabulary_names_the_stems_and_the_swollen_bole`, contact sheets |
| R7 | shipped presets unchanged | `every_shipped_preset_is_dormant_and_grows_the_tree_it_grew`, `crown_tests` pins |

Out of scope: any `.values` preset, a shipped baobab or clump species, renderer, FFI and UE5 changes. Open: whether a stem's own boughs should count their order from the stem (first known limit) is a design judgment for the host.
