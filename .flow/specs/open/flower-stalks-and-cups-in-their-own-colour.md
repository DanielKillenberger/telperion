---
id: flower-stalks-and-cups-in-their-own-colour
title: Flower stalks and cups in their own colour
after: [pine-limbs-drawn-as-one-piece]
---

## Goal

A cherry's flower stalks and the small cups under its flowers are green to reddish. Ours are drawn in the shoot's dark brown, near black in the browser close up, and stand out in front of the pale petals. Give the stalk and its cup a colour of their own, from a source for each species.

The operator approved the cherry flowers (#316) with this left open, and asked on 22 Dec 2026 to queue the colour fix "for when we have capacity".

## Acceptance Criteria

- **R1** The stalk and the cup of a flower take their colour from parameters, by degree, with no species branch in the generator or the renderer. The browser and Unreal both read the same values.
- **R2** Sargent and Yoshino cherry carry stalk and cup colours with a cited botanical source each. Where no source for the species is found, the value says so and names what it was taken from.
- **R3** A preset or a saved family without the new values keeps its colour: its stalks and cups stay the shoot's colour. Their light does change, on every tree, because the stalk's triangles were wound inward and the browser lit them from behind, dark on the sunny side. A stalk lit from the wrong side is a fault, not a look to preserve (the operator's chat, 23 Dec 2026).
- **R4** Before and after pictures of both cherries at 30 cm, 1.5 m and 14 m in the browser, and of the Sargent in Unreal, looked at full size. The stalk no longer reads as near black against the petals, in sun and in shade.
- **R5** The other flowering presets are drawn before and after, and any change is named: Telperion, Laurelin and one older saved tree at least, for the corrected light.
- **R6** The Wasm module stays under its present ceiling. After #316 it had 591 bytes left.
- **R7** The frame time of one Yoshino close up does not rise above the noise between repeat runs.

## Boundaries

- Colour only. The stalk's shape, length, thickness and angle stay as #316 left them.
- No anthers: stamens stay bare lines. That adds geometry and is a follow-up of its own.
- Drawing thin twigs and stalks in Unreal as the browser does is another follow-up.
- Petal colour, and the five render tests that fail on master on the RTX 3080 (`petal_white` among them), are not part of this.
- The film's own copy of the Sargent values is not touched.

## Decision Context

- **What is known.** `.flow/evidence/cherry-flowers-that-hold-up-close/RESULT.md` on master: "The stalk and its cup take the shoot's dark brown. A cherry's are green to reddish. That needs colour rows of their own." `/bloom` and `/material` have no row for a stalk's colour today (checked in `docs/parameters.md` at 2f2e89c5d); petals have `/material/bloomFront*`, `bloomBack*` and `bloomEye*`.
- **Waits on** the pine, push and bark changes, because they touch the same digests, the inventory and the shaders, and share one graphics card with this work.
- **The rows.** `/material/stalk{Red,Green,Blue}`, `/material/cup{Red,Green,Blue}` and `/material/stalkShare`. The share mixes from the shoot's colour (0, the default) to the rows' own (1), so a family without them keeps its colour and every value between draws. The cup is a colour of its own because the sources describe it apart from the stalk.
- **Yoshino's colours.** Bean's Trees and Shrubs, *Prunus × yedoensis* (beanstreesandshrubs.org): "flower-stalks and calyx dull red". One colour for both.
- **Sargent's colours.** The stalk is from US Plant Patent 32,619, *Prunus sargentii* 'JFS KW21PS': pedicel "Yellow Green 146C" (RHS), a cultivar of the species. For the cup no source for the species was found. It is taken from 'Hillieri', a hybrid with *P. sargentii* as a parent (Bean, *Prunus sargentii*): "Calyx-tube … bronzy red". The numbers are set by eye to those words.
- **One colour a species.** No source shows a change visible while the flowers are open.
- **Fruit stalks take the same colour.** A fruiting stalk is the same organ later in the year and reads the same rows, so a tree with a share of 1 bears its fruit on stalks of that colour. No shipped preset does both.
- **Near black was two faults.** The colour was one. The other was the light: the pedicel, its cup, the fruit's stalk and the rachis's ribbons were wound inward, so the browser turned their normals away from the sun. They are wound outward where the element is built (`bloom/stalk.rs`), with no condition in the shader. The rachis's tube was right already, and stamens are flat strips lit on both faces.

## Open Questions

- None.
