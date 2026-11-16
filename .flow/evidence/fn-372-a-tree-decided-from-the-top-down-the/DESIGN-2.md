# The tree and the limb as numbers, second design, 16 Nov 2026

Host's design (Fable). It replaces DESIGN.md sections 4, 5 and 8a and is the one correction round STAGES.md allows. Nothing here is built. Arithmetic is the host's, by hand, and is marked where it is not a test.

## 1. Why the first design failed

Stage 1 (CODEX-REVIEW.md, SOURCE-CHECK.md) and stage 2 (probe/RESULTS.md) agree:

- The crown's size came from a loop of three laws (leaf from crown, wood from leaf, reach from wood) whose one free constant has no source for a limb. The loop multiplies error: the constant times 1.3 gave +359% leaf at 120.
- The light law for leaf is a stand's law, used on one crown.
- The ring bookkeeping gave less sapwood than the leaf needs.
- The oak came out with a 1.9 m crown at 80 against 7.1 to 8.0, and a 24 cm trunk against 56 to 79.

The lesson taken: **no loop between laws at tree level, and no constant taken from mechanics without a source.** Numbers flow one way: envelope, then leaf, then wood.

## 2. The laws

Tags as in DESIGN.md. Every trait is a quantity that can be measured on any species; a made-up tree sets them freely.

**E1, height.** H(t) = H_max · (1 − e^(−s_0 t / H_max)). Unchanged. Stage 1 reproduced its figures; stage 2 has it inside the stand ranges for both species at every age held.

**E2, reach.** A limb's horizontal reach follows the same form by the limb's own age τ: ρ(τ) = R_max · (1 − e^(−r_0 τ / R_max)). R_max is the crown radius of an old open-grown tree [trait]. r_0 is the yearly outward extension of a young limb in the open [trait]. The crown's radius is the reach of its oldest living limb. The crown's shape follows: old low limbs are long, young high limbs short, a cone on a young or fast tree and a dome on an old one. No shape is put in.

**E3, leaf.** L = λ · (ground the crown covers). λ is the leaf an isolated crown carries per square metre it covers [trait, measured as such: Karlik; Widlowski; Nowak 1996 for open-grown trees]. The light law is withdrawn.

**E4, wood.** Pipe model with the balance stage 1 gave: living sapwood S = σ L, a ring leaves the sapwood after N years, so the section is A(y) = S(y) + A(y − N), that is S(y) + S(y − N) + S(y − 2N) + …. When the crown stops widening, S is constant and so is the yearly ring, S / N: White's rule for old oaks, now [derived] without the earlier error.

**Limbs.**

- **Birth:** as DESIGN.md L1, with the count per year from the species' branches per yearly shoot [trait], not per metre (SOURCE-CHECK.md item 3).
- **Reach:** E2 on the limb's own age. A limb's reach needs nothing from the rest of the tree.
- **Leaf:** a limb carries the leaf of the ground it alone covers: the ring between its reach and the reach of the next limb above in its direction, times λ. The limbs' leaf adds up to the tree's leaf exactly. The limb above is known from its own age, so a limb alone is computed alone.
- **Section:** E4 on the limb's leaf.
- **Death:** when the ring a limb alone covers has shrunk to nothing because the limbs above have caught up with it. With E2 that happens as reaches near R_max. No rate is put in. Whether the crown base then rises as it does on real trees is unknown and is read off the output.

## 3. What this gives up, and what it gains

Given up: the crown's size is no longer derived from wood and light. Two measured potentials (H_max, R_max) and two young rates (s_0, r_0) carry the envelope. That is less a derivation and more a description by traits.

Gained:

- **Direct by age again.** Every number is a closed form of age, or a sum of a dozen such terms. Section 8a's year-on-year state is gone.
- **A limb is computed alone**, which stage 2 could only do by computing the whole tree.
- **Errors do not multiply.** A trait off by 10% moves leaf and trunk by 10 to 20%, not several times over.
- **Every trait can be looked up.** No mechanics constant.

## 4. On paper, and what of it is a test

Oak, with λ 3.5 as before, R_max 14 m and r_0 0.134 m a year. **R_max and r_0 are placeholders the host chose so that the crown passes 7.5 m at 80; they are not sourced, and the crown figures below are therefore not a test.** The trunk is a consequence.

| Age | Crown radius | Trunk, E4 | Open-grown [White] |
|---|---|---|---|
| 40 | 4.5 m | 39 cm | 28 to 40 |
| 80 | 7.5 m | 76 cm | 56 to 79 |
| 300 | 13.2 m | 220 cm | 156 to 192 |

The ring at 300 is 200 cm² a year against White's 77 to 109: twice too much leaf on the old crown, as in the first design. One source read speaks to it: Nowak 1996's equation for open-grown broadleaves gives about 270 m² of leaf on a crown 14 m wide and 12 m deep with the oak's shading factor, which is λ of about 1.8, not 3.5. With 1.8 the ring is about 103 and the trunks 28, 55 and 157 cm. That is one evaluation at the edge of Nowak's range, by hand; it is a lead for the sources, not a result.

## 5. What has to be sourced before the script is rerun

1. R_max and r_0, or crown width by age for open-grown trees from which both follow, for the oak, the spruce and the pine. No record holds crown width by age (SURVEY.md gaps). Lead: McPherson, van Doorn and de Goede 2016, the US Forest Service's urban tree database, which gives trunk, height and crown diameter by age for open-grown trees of many species.
2. λ for each, measured on isolated crowns, and whether it changes with crown size.
3. The same database's trunk by age is the test of E4, since the trunk is not an input.

Until they are sourced the pass bars of STAGES.md stand as written, with crown radius moved from a test to an input and the trunk as the test.

## 6. Listed estimates

s_0 for both species; r_0 and R_max until sourced; N for the spruce; the oak's branches per yearly shoot and limb angle; the spread of chance between limbs and between trees (0 in stage 2); the form of E1 and E2 (exponent 1, where fitted height curves have about 1.6).

## 7. What is weak

1. E2 is the height law borrowed for limbs. Nothing read says a limb's reach saturates this way.
2. A limb still has no path, only a reach.
3. λ is one number for a crown of any size and age.
4. A tree whose low limbs outgrow its upper ones only because they are older has no way to be shaded by its own top. Death is geometric.
5. Open-grown only. A neighbour changes none of these numbers yet.
