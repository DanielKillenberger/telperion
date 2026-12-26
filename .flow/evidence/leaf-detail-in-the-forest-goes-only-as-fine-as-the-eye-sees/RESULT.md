# Result (in work, paused 26 Dec 2026)

One detail factor of the renderer, changeable while it runs. 1 is today's picture, 2 is the default. The fewer leaves
a crown has, the less coarser it is drawn: from 20,000 leaves down to 2,000 the factor goes evenly, by ratio, back to 1.
A near tree glides to factor 1 between 220 and 440 px of height.

## Checked

- Factor 1 against master 56d5fd79c, small wood of `cost_tests.rs`: every pass draws the same vertices and triangles, high
  and ground. `far_cover` at factor 1 gives master's figures, but for six of the two-digit pairs that differ by one in the
  last digit (the share of a thinned crown is no longer rounded to 16 bits; a near tree between 220 and 440 px).
- Small wood at factor 2, lit pass, triangles: high 72,967 to 42,849, ground 4,825,671 to 1,247,241. Other passes unchanged.
- Windmill palm and frangipani at 25 and 50 m: not a pixel differs between 1 and 2.
- Walk from 200 to 15 m, largest step against its neighbours, factor 1 / 2: spruce 1.16 / 1.21, birch 1.20 / 1.30,
  oak 1.26 / 1.37, pine 1.26 / 1.27.

## Not checked

- The last form of the tests (own bars at factor 2, the glide at both factors, the rule's unit test) compiles but has not run.
- Card time of the prototype's wood with the rule for few leaves. The last figures, without it, 1440p turning, ms, factor 1 to
  2: high 34.7 to 26.8, ground 66.2 to 42.6. The bar is 16.7.

## Species, factor 2 against 1

Largest change in %, cover and light, at metres, sun ahead (a) or behind (b).

```
far acacia     2/2: -1.9@50 +10.0@50a
far beech      2/2: -0.7@10 +3.8@100a
far birch      2/2: +0.0@200 +3.4@50a
far frangipani 2/2: +0.0@10 +0.0@10b
far ghostgum   2/2: +0.0@100 -5.4@25b
far hawthorn   2/2: -3.1@25 -16.4@25b
far lime       2/2: -1.1@10 -4.0@50b
far myrtle     2/2: -0.3@50 -5.8@50b
far oak        2/2: -3.4@100 -7.8@50b
far pine       2/2: -2.4@200 +10.9@25a
far rubber     2/2: -0.4@10 +2.7@50a
far spruce     2/2: -1.8@200 -16.0@25a
far teak       2/2: -0.3@10 +1.5@50a
far windmill   2/2: +0.0@10 +0.0@10b
far witchhazel 2/2: -0.3@100 -1.6@50a
near acacia     2/2: -1.9@50 +10.0@50a
near beech      2/2: +0.0@10 +3.8@100a
near birch      2/2: -0.2@25 +3.4@50a
near frangipani 2/2: +0.0@10 +0.0@10b
near ghostgum   2/2: +0.0@10 -3.6@25b
near hawthorn   2/2: -3.1@25 -16.4@25b
near lime       2/2: +0.0@10 -3.2@50b
near myrtle     2/2: -1.0@10 -5.7@50b
near oak        2/2: -3.4@100 -7.8@50b
near pine       2/2: -2.4@200 +10.9@25a
near rubber     2/2: -0.3@200 +2.7@50a
near spruce     2/2: -1.8@200 -30.2@25a
near teak       2/2: -0.1@25 +1.5@50a
near windmill   2/2: +0.0@10 +0.0@10b
near witchhazel 2/2: -0.3@100 -1.6@50a
```
