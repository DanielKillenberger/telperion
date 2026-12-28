---
id: the-landscape-is-a-forest-worth-filming-live-in-the-browser
title: The landscape is a forest worth filming, live in the browser
---

## Goal

The owner, 28 Dec 2026: "we need to make a real triple A scene that we make a video of showing our forest rendered in real time. And you can click to see it rendered in the browser. Lots of the triple A treatment we did for the ui and tree studio should be applied to the landscape page."

Today the landscape opens on a thin young wood that is still growing. Seen on 28 Dec 2026 after 22 s on a busy RTX 3080: year 25 of 68, wide gaps between the trees, flat light, broad-leaved ground plants with few large facets, smooth hills. The controls already match the site; the scene does not.

After this, a visitor sees a deep, old, believable wood with light falling through it, first as a film and, one click later, live and theirs to walk through.

## Acceptance Criteria

- **R1 One composed place.** An old mixed wood around the creek with a near, a middle and a far: large trunks close by, a closed canopy with openings, young trees below, ferns, moss, stones, dead wood and leaves on the ground. Every tree is grown by the engine, each from its own seed. No repeated tree, no flat stand-in.
- **R2 Light that carries the picture.** Low sun through the canopy, shafts in the haze that follow the real shadows of the leaves, leaves lit from behind, shade that is dark but readable, wet stone and water that answer the sky. At least three moments: first light, a clear day, mist.
- **R3 A ground that holds up at eye height.** From 1.6 m, standing and walking, plants, soil, stones and the feet of trunks hold up at 1440p. Ferns come from the engine's own fern.
- **R4 One film, from the browser.** A camera path of 10 to 12 s that loops, recorded from the page itself with the same renderer, trees and settings a visitor gets. It may be called real time only if every frame of that path was measured live on the RTX 3080 at the film's size with 95 of 100 frames within 16.7 ms and none over 33.3 ms.
- **R5 From film to live without a cut.** After the click the film keeps playing until the live wood stands, then the live picture takes over at the same place, light and camera, and the visitor can look and walk. It never opens on an empty or half-grown valley. The time from click to live is measured first, then lowered. Watching the wood grow stays as something one can ask for.
- **R6 It stays within its means.** On the RTX 3080 at 2560 x 1440: 16.7 ms a frame on the path and at eye height, at most 1.5 GB in the browser and 1.5 GB on the card. A phone gets a smaller wood with the same look, or the film alone, and never crashes. Without WebGPU the page shows the film and says so in a sentence.
- **R7 The page.** The scene has the screen. Few controls, which step back while one looks. Walk by keys, mouse and touch. The menu, type and panels are the site's.
- **R8 Judged by pictures.** Six fixed views of the path and four at eye height, before and after, beside photographs of real woods, looked at by someone who did not build them.
- **R9 Calm in motion.** While the camera moves, blades, reeds, needles, leaves, shadows and far hillsides do not speckle or crawl. Frame-to-frame change is measured on uncompressed frames of a fixed slow move, with and without wind, against the same move rendered at twice the size and scaled down, before and after the change: the mean difference and the share of pixels off by more than 32 of 255. A clip in motion is looked at; a still is no proof.

## Boundaries

- No change to how trees grow. Presets and saved trees stay.
- No planting by visitors (own parked spec).
- Terrain, light, haze, ground plants and composition may change. Models or textures from others are not used.
- The repository is public: no film plans, no names of other projects.

## Decision Context

- [Browser measurements and motion tests](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md) cover the original valley and a small stand at the bend.

- Asked for by the owner on 28 Dec 2026, after the site's overhaul had set the landscape's own treatment aside for later.
- R4's length was 20 to 40 s; the host shortened it on 28 Dec 2026, because the film loads on the landing page and 11 s already weigh about 10 MB on a desktop.
- The bars in R4 and R6 are the owner's for 1,000 unique trees; the composition, the views and R5 are the host's.
- R9 follows the owner's word on a first film of today's valley, 28 Dec 2026: "the video is very noisy and the scene doesn't look AAA." The host kept four samples per pixel on 28 Dec after the camera history trial softened the bark and raised large movement errors in the near canopy from 6.26% to 7.33%. A single sample with history reached 11.20%. Both trials were dropped.
- The host chose a single resolution at entry on 28 Dec because changing it was visible even at rest. Only a fully placed desktop opening is measured, with the still covering the canvas. At the most expensive measured pose of its path, warm up four native draws and measure twelve through queue completion. Take the largest of 1.5× or 1.25× as many pixels whose factor times p90 fits 15 ms, with the remaining 1.67 ms reserved. Otherwise use 1×, as on phones and visits showing growth. Keep the choice even if the window resizes or the view becomes slower. Select detail by display size and resolve once to that size in linear light.
- A 1.5× Mitchell filter kept the closest grass and canopy detail to the four-draw reference at an extra 1.02 ms in the 1080p study. The earlier tests used box averaging. At 720p in still air the share of errors over 32 fell from 6.26% to 4.88% and 3.80% in the near canopy, and from 3.96% to 1.57% and 1.08% in the birches. For a recording, average four draws of each pose shifted by a quarter pixel along each axis. That reached 2.09% and 0.38%. A recording made this way carries no real-time claim.
- The growth changes of 28 Dec 2026 alter most trees, so the stand is composed so that it can be drawn again after them, and the film is recorded after them.

- On 28 Dec the host kept the three creek views, the sun and the planting except for the pine on the right edge. The [bank study](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#bank-materials-and-the-woven-pattern) checks staggered fog sampling without a blur, the woodland floor, wet stones, gaps in the reeds and the source of dark shapes near the sun. The camera and terrain mesh stay fixed. The host accepted the revised bank, haze, shafts and stone waterline.

- The host then asked for solid litter in the first few metres, smaller stones or finer grain, and trees behind the meadow. The [moving bank](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#close-litter-and-the-moving-bank) records those changes, checks a short walk at native resolution against the four-draw recorder and measures the GPU. The bed uses the crown element and the roll and support rules of the shed-leaf study. Seasonal shedding and changes to growth stay outside this work.

- In the short walk the host accepted the recorder's grain, light, water, reeds and ferns. The [one-tree study](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#broken-birch-twigs) traces disconnected birch twigs to grouped wood and their excess width to screen coverage. The [pass measurements](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#gpu-pass-measurements) separate distant leaf costs from the new floor pieces. Both engine decisions remain with the host.

- The host asked to check the same stand after the twig, pine and fern changes. The [matched creek views](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#matched-creek-views) compare desktop and portrait at three fixed points.

- On 29 Dec the host kept the light and desktop framing and asked for the hanging birch's own wood, greener shaded ferns, rippled highlights, a wet bank, damp patches among the fallen leaves and the creek bend in portrait. [The foreground birch and wet bank](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#the-foreground-birch-and-wet-bank) checks the cause and the resulting views. Keep the sixteen places for near meshes. Grass and distant foliage stay as they are in this step.

- The next comparison keeps that birch, reflection and portrait framing. Check the ground at a grazing angle, extend real litter down the bank, give the moss and wet edge more definition, and mute the ferns with some yellow-brown wear on older tips. Compare the desktop opening and both end views. [Grain on the bank](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#grain-on-the-bank) records the diagnosis and the limits of the available frond colours.

## Open Questions

- Frame time at eye height in a closed wood, and the time from click to a standing wood, are unknown. Both are measured before the design is settled.
- Which pose costs the most on the finished path, and how much extra resolution fits on a quiet card there?
