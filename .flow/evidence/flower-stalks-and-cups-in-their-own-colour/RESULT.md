# Flower stalks and cups in their own colour

23 Dec 2026. Base: master at 7050f9883.

A flower's stalk and its cup had the shoot's dark brown and, in the browser, were lit from the wrong side. They now have colours of their own, from seven rows, and catch the sun as the twig beside them does.

## Pictures

Left is before, right is after, at the same camera and light.

- [Sargent in the browser](browser-sargent.jpg): 30 cm in sun and in shade, 1.5 m, 14 m.
- [Yoshino in the browser](browser-yoshino.jpg): the same views.
- [Sargent in Unreal](unreal-sargent.jpg): 30 cm, 1.5 m, 14 m.
- [Other trees](others.jpg): Laurelin, Telperion, a test's rosemary, the Sargent saved before this change, and the Sargent in fruit.

At 30 cm the Sargent's stalks are yellow-green with bronze-red cups, and the Yoshino's are dull red. In shade they darken to deep green and deep red, still apart from the black twigs. From 1.5 m the clusters lose their dark spokes. At 14 m no stalk can be made out and the crowns look alike.

## Two faults, not one

The colour was the first. The second was found by moving the sun: with it behind the camera the stalks were darkest. The pedicel, the cup, the fruit's stalk and the rachis's far ribbons were wound inward, so the browser turned their normals away from the light. They are now wound outward where the element is built (`bloom/stalk.rs`), and `every_stalk_triangle_is_wound_to_face_out` holds it. No shader condition was needed.

- The rachis's tube was wound right already, because its frame is mirrored. Laurelin shows it: its hanging stem looks the same in both pictures and the short stalk beside it now matches.
- Stamens are flat strips lit on both faces and had no fault.
- Unreal turned the stalk's normal to the eye already and is two-sided, so its light does not change.
- The glTF export leaves stalks out, so nothing changes there.

## Colours and their sources

| | Value, linear | Source |
|---|---|---|
| Yoshino, stalk and cup | 0.30, 0.095, 0.075 | Bean's Trees and Shrubs, *Prunus × yedoensis*: "flower-stalks and calyx dull red" |
| Sargent, stalk | 0.24, 0.27, 0.09 | US Plant Patent 32,619, *P. sargentii* 'JFS KW21PS': pedicel "Yellow Green 146C" |
| Sargent, cup | 0.26, 0.07, 0.05 | **None found for the species.** Taken from 'Hillieri', a hybrid with *P. sargentii* as a parent (Bean): "Calyx-tube … bronzy red" |

The words are the sources'; the numbers were set by eye to them. No source shows the colour changing while the flowers are open, so each species has one. The Sargent is not a shipped preset; its values are in [the family file](sargent-cherry.family.json).

## Other flowering trees

Trees without the new values keep the shoot's colour. What changes is the light, on the stalks alone:

- **Laurelin:** the short stalks go from dark brown to the tan of the stem they hang from, on the sunny side.
- **The older Sargent:** the same, dark brown to tan. Petals, wood and leaves do not move.
- **Telperion, rosemary:** no change can be seen; their stalks are pale or hidden.
- **Fruit:** a fruit hangs from the same stalk, so it keeps the stalk's and the cup's colour. No shipped preset sets fruit.

## Frame time

Yoshino, RTX 3080, median of 120 frames, four alternating rounds (`frames yoshino-cherry full mid close`), in ms:

| View | Before | After |
|---|---|---|
| Close | 5.22, 5.20, 5.16, 5.18 | 5.21, 5.21, 5.19, 5.16 |
| Middle | 5.51, 5.53, 5.42, 5.58 | 5.49, 5.48, 5.52, 5.45 |

The difference is smaller than that between repeat runs.

## Size

`dist/telperion.wasm`: 1,339,639 bytes, was 1,338,203. With master's bark, push and outlines taken in it is 1,363,972. The ceiling is 1,400,000.

## Unreal

The cup's triangles carry a kind of their own (-1.25), so its colour ends on a clean ring rather than bleeding down the stalk.

The foliage material is recooked for graph 5.7 on top of master's bark (77d366704) and committed. The bark material is master's own file. All 14 checks of `ue-visual-qa.sh` pass. Seen after the recook: the Sargent at 30 cm keeps its yellow-green stalks and bronze-red cups, and the oak's trunk at 1.25 m keeps its furrows, with no spikes or torn plates.

## Checks

- **Gate**, on a5ea86da4 with master 77d366704 taken in: not green on this desk. 1,549 of 1,554 Rust tests passed. `lobe_shade`, `petal_white`, `prefix_lod` and `thinning` fail on master too on this desk's card, and CI skips them. `telperion-tune`'s `eval_diff_and_sweep_draw_what_they_are_asked_for` hit its 120 s limit while other sessions used the card; alone it passed twice, in 32 and 33 s. The run took 2,245 s against its 1,560 s budget, on the same shared card; before the merge it took 714 s. All 791 web tests, the package check and the core without geometry passed.
- **CI** passed all 14 checks on the same commit.
- **CI's jobs outside the gate:** the C++ harness, `site:build` and `studio:export:verify` passed again after the merge.
- **Live page:** before the merge, `test:render` passed in headless Chromium with WebGPU. The shared browser has no WebGPU adapter.
