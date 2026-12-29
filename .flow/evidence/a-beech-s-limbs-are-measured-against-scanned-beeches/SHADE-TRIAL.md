# Shade turns a twig towards the level: a trial

29 Dec 2026. Throwaway engine on the head of #541 (7097420d). No row, no preset.

**It works on the shoot and not on the tree. On the dome rows the low shoots come down to nearly where scanned beeches have them, while the high ones move less. It does not widen the gap between the forest tree and the open one, and from a distance the beech does not read as layered.**

## The rule

The twig rule already knows the light at the bearer. In shade it now makes the shoot planar, as `lateralPlanarity` does today: leaves and forks on two flanks, aim at the level. Strength is `k / (1 + (light / .2)^2)`: half at a fifth of open light, a twenty-fifth in full light, nothing at `k` = 0. A second arm also turns the shoot, by up to 2 radians a metre.

**Source for the fifth:** [Cater 2010](https://www.idpan.poznan.pl/images/stories/dendrobiology/vol64/64_03_11.pdf), full text. Beeches of 13 to 15 years on five plots grow plagiotropic below about 20 % of open light (17 % and 25 % in two regions); it quotes others at 10 and 15 %. These are whole young trees, not twigs of old ones. For branches, Planchais and Sinoquet 1998, abstract only: shaded beech branches hold their leaves more level. No source was found for the plane.

## What it does

Middle rise of shoots of 1 to 2.5 m, degrees, seeds 41 to 43:

| | Low, before | Low, with shade | High, before | High, with shade | Scans, low and high |
|---|---|---|---|---|---|
| Dome rows, forest | 26 | **16** | 33 | 28 | 6, 19 |
| Dome rows, open | 22 | **9** | 30 | 22 | -2, 15 |
| Today's rows, forest | 10 | 8 | 22 | 20 | 6, 19 |
| Today's rows, open | 7 | 8 | 12 | 11 | -2, 15 |
| Plane | 11 | -4 | 17 | **3** | about -12 to 1, 17 to 41 |

- Six more seeds on the dome rows in the forest: 28 to 16 and 34 to 28. High less low goes from 6 to 12; the scans have 11.
- Twigs under 8 mm within 20 degrees of level, low crown: 35 to 55 % (forest), 37 to 53 % (open). At the top 27 to 31 %.
- The extra turning adds nothing to the shoots. One number is enough.
- Today's rows hardly move by this measure: they have few shoots that long. Their fine twigs do level, 36 to 56 %.

## The two questions

- **Does it part the forest tree from the open one? No, and it cannot.** Height and width stay the same to 10 cm on the beech. Twigs are drawn anew from the limbs each time and give nothing back to growth.
- **Does the crown read as layered? Close up yes, from a distance no.** In a slice through the low crown the shaded sprays lie as flat plates and the sunlit ones do not. In leaf at tree scale old and new look alike. The plates hang on limbs that still rise at 50 to 60 degrees. The plane, whose limbs sweep out, does look a little more layered.

## On the plane it goes wrong

It lays the top flat too. Half of our plane's top twigs stand in less than .17 of open light, against .34 to .46 on the beeches, so the rule takes the whole crown for shade. Either our plane is too dense or the light in it is too dark. That comes before any rule of this kind for the plane.

## What I would do

Keep the rule as a good small step, not as the cure for the crown. The larger fault stays with the limbs: they do not come down in shade. s-2996 asks the same of `bend_year`, and I would look there first.

## Weak points

- Leaves were not turned, only twigs. Whether the leaf's own tilt should follow the light was not looked at.
- Six extra seeds only for the forest tree on dome rows; all else three.
- Arm `k` = 0 leaves the tree as it was by the arithmetic; it was not compared with an unpatched build.
- Leaf pictures are one seed. They show the stronger arm, with the extra turning.
- "About -12 to 1, 17 to 41" for the plane is read off the bands of `SHADE.md`, not measured again.
