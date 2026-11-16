# The tree and the limb as numbers: design on paper, 16 Nov 2026

Host's design (Fable) for fn-372's R1. Nothing is built. Sources are those of SURVEY.md, read there by sub-agents; a coefficient marked OCR there is checked against its page before it reaches code. Arithmetic here is the host's, by hand, to two figures.

**Tags.** [trait] a quantity a forester or a flora can supply for any species. [estimate] a value with no source yet, listed in section 6. [derived] follows from the laws here. [measured] from SURVEY.md section 2.

## 1. The answer in short

Four laws at tree level and one closure at limb level can be written on traits alone. On paper the oak's height, trunk and crown radius land inside or near the measured ranges at 40, 80 and 300, and the spruce's height does. Three things are weak: the amount of leaf an old crown carries (about 1.4 to 2 times too much at 300), the limb's yearly path (the law gives its size, not its history), and limb death, for which no source gives a rate. None of the laws uses a species name or a coefficient fitted to a species.

## 2. The rule

A part's numbers for a year are decided from its key, its parent's numbers and traits. Children are drawn to add up to the parent. Everything is a function of (traits, seed, address, year): events are keyed by address and year, sizes are sums of yearly increments, and nothing reads the requested age except as where to stop. That is the 15 Nov invariant by construction.

## 3. Traits the two levels take

| Trait | Oak | Spruce | Kind |
|---|---|---|---|
| Potential height H_max | 34.8 m | 61 m (a reported maximum, not a site potential) | [trait], held |
| Unconstrained leader extension s_0 | 0.40 m a year | 0.38 m a year | [trait] in kind; today's values are [estimate] |
| Sapwood per leaf σ, and its change with height where measured | 4.35 cm² per m² at 10 m, times 0.62 at 25 m | 2.78 | [trait], held |
| Sapwood rings N | 16 to 26 by age | 30 | [trait]; spruce value [estimate] |
| Wood stiffness E and green density ρ | 8.3 GPa, 1,060 kg m⁻³ | 6.2 GPa, 960 kg m⁻³ | [trait], held inside `sag` |
| Extinction k | 0.5 | 0.5 | site; "cited from memory" in the record, [estimate] |
| Light at which a leaf stops paying, c, from the shade-tolerance score T | 0.09 to 0.29 | about 0.03 | T is a [trait]; the map from T to c is [estimate] |
| Limbs made per metre of leader, and their angle from the trunk | 3 a fork year; 0.5 rad at birth | about 4 to 8; 1.5 rad | [trait] in kind; oak values [estimate] |
| How often the leader gives way to a fork | sympodial: p per year | 0 | architectural [trait]; the rate is [estimate] |

Not taken: today's yearly shoot rows for limbs and boughs, lifespans, light-response rows, `apicalControl`. They are estimates tuned on renders of today's grower (SURVEY.md, contradiction 2).

## 4. The tree's numbers and their laws

A tree carries per year: height H, total leaf L, the section of the trunk A, and a crown envelope (radius by height).

**T1, height.** The leader's yearly shoot shrinks with the water's path: ΔH = v · s_0 · (1 − H / H_max), so H(t) = H_max (1 − e^(−v s_0 t / H_max)). v is the individual's vigour, one keyed draw per tree. This is the Chapman-Richards form with exponent 1; the published fits have 1.6 (Socha 2020), so the first decade here is too fast. Known and accepted for the probe.

| Age | Oak, this law | Oak stands, class I / III [measured, Jüttner] | Spruce, this law | Spruce stands, class I / III [measured, Wiedemann] |
|---|---|---|---|---|
| 40 | 12.8 m | 15.6 / 8.8 | 13.5 m | 16.6 / 9.3 |
| 80 | 20.9 | 23.8 / 16.9 | 23.9 | 29.7 / 21.2 |
| 120 | 26.0 | 28.1 / 21.8 | 32.1 | 35.9 / 28.2 |
| 200 | 31.3 | 34.2 / 25.9 | 42 | none held |
| 300 | 33.7 | none held | 52 | none held |

Inside the stand range at every age held. No open-grown height by age exists in what we hold; that is a gap in the sources, not in the law.

**T2, leaf.** A crown keeps leaf down to the depth where light falls to c. By Beer-Lambert the leaf over a square metre of ground the crown covers is LAI = −ln(c) / k, so L = LAI · (ground the crown covers). Oak, c 0.09 to 0.29: LAI 2.5 to 4.8; measured 2.5 to 7.7 on open blue oaks (Karlik). Spruce, c 0.03: LAI 7.0; measured 6.8 from 154 m² of leaf on a crown of 2.7 m radius (Gower in Widlowski; Pretzsch's radius at 26 cm).

**T3, trunk.** Pipe model: living sapwood S = σ L. Each year one ring leaves the sapwood, so the new ring's area is S / N and the section is the sum of all rings: A(t) = Σ σ L(y) / N. When the leaf stops rising the ring area is constant, which is the rule White measured on old oaks ("rings of constant area"); here it is [derived].

| Oak, age | Trunk, this law | Open-grown [measured, White] |
|---|---|---|
| 40 | 26 cm | 28 to 40 |
| 80 | 66 cm | 56 to 79 |
| 300 | about 200 cm | 156 to 192 |

Taken with LAI 3.5 and the crown radius of T4. The ring area at 300 comes to 150 to 190 cm² a year against White's 77 to 109: the old crown carries too much leaf on paper, by 1.4 to 2 times. Either an old open crown is hollower than Beer-Lambert over its whole footprint, or the radius is too large. Open.

**T4, crown reach.** A limb stands at about a quarter of the length at which it would buckle under its own weight (McMahon 1973; Niklas and Spatz 2004: "trees stand at about a quarter"): ℓ = ¼ · 0.79 · (E / ρg)^(1/3) · d^(2/3). Its diameter d follows from its leaf by the pipe model and its age (T3 applied to the limb), and its leaf from the ground its sector covers (T2). Two equations, two unknowns: a limb's size is self-consistent and needs no growth-rate trait.

| | d of the limb | ℓ, this law | Crown radius [measured] |
|---|---|---|---|
| Oak at 80 | 25 cm | 7.3 m | 7.1 to 8.0 m at a 65 cm trunk (Pretzsch; Paine and Hann) |
| Oak at 300 | 50 cm | 11.5 m | 15.7 m (Pretzsch at 170 cm); Paine and Hann's line is outside its range there |
| Spruce at 80 | 4 cm (Colin and Houllier: 0.56 + 0.114 × trunk) | 2.0 m | 2.9 m at a 31 cm trunk (Pretzsch) |

Right order on both species from the same formula and two tabulated wood numbers; 25 to 30% short on the spruce and the old oak. The quarter is a figure for trunks; a limb's own factor is [estimate]. The envelope is the limbs' reach by height.

**Chance at tree level.** One vigour draw v. For a sympodial tree, the years the leader gives way to a fork, keyed by year. These two are what makes two oaks of one age differ; whether they give the factor of two in leaf today's grower shows between seeds is unknown.

## 5. The limb's numbers and their laws

A limb carries: birth year and height (the leader's position that year, T1 inverted in closed form), azimuth (phyllotaxis or whorl, keyed), angle, length ℓ, diameter d, leaf, alive or dead.

- **L1, birth.** Limbs per year = limbs per metre × that year's ΔH; each one's azimuth and angle by keyed draws about the trait.
- **L2, share.** A limb's weight w = a keyed factor about 1 × the ground its sector covers. Its leaf = L · w / Σw. The shares add up to the tree's leaf by construction. All limbs' numbers are computed whenever any is asked for (tens to a few hundred numbers), so a limb is the same limb at every distance.
- **L3, size.** T3 and T4 on the limb: d from the sum of its leaf over its years, ℓ from d.
- **L4, section at the fork.** Leonardo's rule with exponent 2 (measured 1.8 to 2.3): the trunk's section below a limb is the sum above. The trunk's taper is then [derived].
- **L5, death.** No source gives a rate (SURVEY.md section 4). For the probe: a limb dies when the limbs above reach beyond its tip (it is overtopped) and stays as dead wood for the species' persistence years. In an open-grown tree few do, which matches a crown ratio of 0.80 (Gould 2008).

## 6. Listed estimates

s_0 for both species; the map from T to c; N for spruce; the quarter in T4 for limbs; limbs per metre and limb angle for the oak; the fork rate; k. Each is a measurable trait or a physical factor, none is fitted to a preset's output. Each needs a source before anything ships.

## 7. What is weak

1. **Leaf of an old crown** (T2 at 300), 1.4 to 2 times high.
2. **A limb's path.** L3 gives a limb's size each year, not a shape: the curve it took, its bends, where its boughs sit. The film will show straight limbs unless a shape law is added; that belongs to the next level.
3. **Limb death and crown base**, no source.
4. **The first decade** of T1.
5. **"The oak" is three species** in the measured numbers (SURVEY.md, contradiction 4). The checks above mix them.
6. **Fantasy trees.** T4 needs E and ρ; a made-up tree needs made-up wood. That is by degree, as the rulings ask.

## 8. What the probe builds

A small program, outside the crates the candidate ships: traits in, the tree's and limbs' numbers per year out, years 1 to 300. A table per tree at 40, 80, 120, 200, 300 beside section 4's measured ranges. A film per tree of crude shapes: trunk by its section, limbs as tapered lines of their length and diameter, the envelope as a shell. An oak, a spruce, and one made-up tree (H_max 90 m, s_0 0.9, two limbs a metre at 1.9 rad, c 0.02, the oak's wood). The two exact checks of R4 as tests.

## 8a. Readings pinned for the stage 2 script, 16 Nov 2026, between 14:30 and 14:37

Sections 4 and 5 left these open; the host fixes them here so the builder does not choose. Each is a reading of the laws above, not a new law, except where tagged.

1. **Order within a year.** Year y's leaf sits on year y−1's wood: the ground the crown covers in year y is π R², R the largest horizontal reach (ℓ · sin angle) of a living limb at the end of year y−1. In a tree's first year R is that year's leader shoot.
2. **A limb's weight** (L2) is its horizontal reach squared at the end of year y−1; a limb born in year y takes that year's leader shoot as its reach. The keyed factor's spread is a parameter, 0 in stage 2, so stage 2 tests the laws without chance. Its value is a further [estimate], not yet in section 6.
3. **A limb's section** is Σ σ · (its leaf in year y) / N over its living years; its length is T4 on the diameter of that section.
4. **Vigour v** is 1 in stage 2. Its spread is a further [estimate].
5. **Limb birth.** Limbs per metre × ΔH is accumulated; a limb is born each time the sum passes 1, at the leader's height then. Oak: 1.5 limbs per metre [estimate, standing for 3 limbs a fork year at a fork every second year at 0.4 m a year]; spruce: 6 per metre [the middle of 4 to 8]. Azimuth by the golden angle in order of birth.
6. **Death** (L5): a limb dies at the end of a year in which a living limb born above it has a larger horizontal reach.
7. **Sapwood per leaf with height** for the oak: linear in the height of the limb's base between the two measured points, held constant outside them. The trunk uses the leaf-weighted mean of its living limbs.
8. **Sapwood rings N** for the oak, "16 to 26 by age": the relation SURVEY.md gives; if it gives none, 21 at every age, recorded as an [estimate].

## 9. What it would decide

The film reads as growth and the table sits in the ranges: design the levels below the limb, with the limb's path first. The film reads as a formula inflating: the top-down order is not enough by itself, and the group draw of 16 Nov is the route.
