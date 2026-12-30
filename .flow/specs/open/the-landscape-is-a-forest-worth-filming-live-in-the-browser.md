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

### Near wood and live budget, 29 Dec 2026

The owner on the opening view: “all the materials look a bit flat and untextured. Ground looks like a video game. There's no depth in the leaves. Background spruces look really good though. The oak on the side there also looks too monotone with its texture.” Also “ferns also look fine but could be better i think they suffer the same issues in terms of their material” and “and the grass is too low fidelity. There's barely any of it.”

The bar is “so let's give this the true triple A treatment while keeping performance truly realtime”. Keep light, composition, water, fern form and distant spruces. Compare the opening first, desktop then portrait, then the end. Inspect each surface at native size against photographs and a current high-end game. Use one live draw for every picture, including the same sample count as the page. Portrait on desktop can check framing only. Use a lighter setting of the same scene on the phone.

The interactive page at 2560 × 1440 on the RTX 3080 must take at most 16.7 ms median with at most 5% over 20 ms along the whole moving path. Check for popping, shimmer and crawling. Stay within 1.5 GB each in the browser and on the card. Report each step's cost. If the added grass exceeds 2 ms, compare two densities. R4's separate claim remains stricter.

Working allocations in order of expected gain per millisecond, using the earlier [pass measurements](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#gpu-pass-measurements). These are targets to test. The old 32 ms GPU span gives no spare budget. At least 18 ms must come out to leave 2.7 ms for material improvements and the page. Savings from suppressing draws overlap.

| Work | Change in ms | Change in MB on card | How to pay |
| --- | ---: | ---: | --- |
| Distant leaf selection and shading | −12 | −100 | Coarser groups of the same grown foliage beyond the near view, checking silhouette and motion |
| Shadow, mirror and wood work | −6 | −50 | Avoid drawing hidden detail and rebuilding stable work, keeping real reflections |
| Shape indirect light within 15 m | +0.25 | 0 | Reuse the existing depth and occlusion passes |
| Bark, footing and weathering | +0.25 | +12 | Replace near trees at their own positions, retain shared material arrays |
| Raised floor and moss | +0.35 | +10 | Spend close geometry at the roots and in clumps, reduce isolated pieces |
| Fine grass, herbs and uneven reeds | +0.75 | +4 | Share tuft meshes, thin with distance and in shade |
| Layered crowns and fern surfaces | +0.35 | +1 | Use existing leaf light and vein maps |
| Page and variation reserve | 0.75 | +23 | Measure presented intervals as well as GPU work |

Keep the near ground rich within 6 m. Use overlapping curled blades of local trees, twigs, flakes of bark, cones, moss cushions, seedlings and small herbs. Let fine tufts bend under their weight. Vary age, dry straw and seed heads. Concentrate grass at the water and in gaps. Break the line of reeds. Check warm bounce on lower trunks, relief in bark furrows and the contact at roots and stones. Check the depth of crowns and fronds, the soft sheen above a leaf, paler duller undersides, visible veins, varied pigment, and transmission only under incident sun.

At normal brightness the shaded stones and open bank should read clearly. Reserve display values below about 8 of 255 for actual crevices. Keep the opening over the water as a source of sky and the opposite bank as a source of warm reflected light. Ferns run from yellow green to olive. Check for a dark hole in the birch near the sun. The light and detail settings belong to the live woodland. Keep the close trunk and the divisions of the spruce against the sky. A speed improvement that breaks these is rejected. Record the paired results, the limits of the motion test and unfinished work in the [creek measurements](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#choosing-the-distant-groups).

### Second pass at the bank, 29 Dec 2026

The host asks that each fallen blade keep its family’s size and outline, including the lobes of the plane. Aim at 12–20 cm for plane, 8–12 for oak and 4–6 for birch. At least five times as many, mainly small, should partly cover one another, with folded faces, ribs and brown to ochre tones. Grey-brown stones have patches of lichen, a damp foot and no blue veil. Add two to three times as many grass blades near the water and the gap by the plane, thinning in shade. Keep a broken reed fringe on the opposite bank. Identify the upright dark form at the opening fern. At the creek edge see down to the gravel, with darker brown-green water in the channel. Preserve the reflected crowns and sunlight. Measure the mirror and test lower detail there. Check the subpixel grass and birch against the moving camera. Both remain open until their fine edges hold still at 1440p.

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

- Keep the framing and lighting of the dressed bank. The [near materials and cost study](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#indirect-light-and-the-moving-budget) tests indirect light, bark, foliage, the bed and motion. The host then asked for [per-pass and distance measurements](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#where-each-endpoint-spends-the-frame) and a faster live draw at full resolution, followed by litter and grass at the bend, breaks in the far reeds, softer reflections and steadier tips. The [quiet walks](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#quiet-walks-and-staging-close-wood) separate GPU time, page cadence, browser memory and the card's per-process charge. The page and card budgets remain open.

- On 29 Dec the host accepted the layered litter, clear shallows, grass and reed changes. Stage the standing wood's close meshes to reduce the start's memory peak without delaying growth. Ease the streaks on bare soil beyond the plane at grazing angles. Check the distance and cost of one finer level of leaf groups at the left bank and reduce the remaining bright pulses of the grass stems. Keep the same light, camera and composition.

- To check the cause of long page intervals, the host asked for three intact walks against three with enough work removed to reach about 15.3 ms GPU p95. Compare in one card turn. Keep the full picture in the product. The [headroom trials](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#frame-headroom-and-long-main-thread-draws) also isolate the CPU cost of promoting close plants. Prepare retained detail only where placement requests it, keeping ordinary recipe and worker behaviour.

- Preserve the growing valley's original water calculation outside the woodland, including the [distance from the shoreline](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#growing-valley-shoreline) that sets coverage, reflection and depth. Validate supplied plants before thinning as well as after generating the floor. The host approved the shared scattering correction on single trees on 28 Dec. Each shadow sample already attenuates the direct energy, so leave that correction shared.

- After the joined 0.7 views the host kept the prepared ferns and asked for an uneven sward in open light and along both shores, with litter under closed crowns. Thin grass past about 25 m and in the dark. Break up the paper-white shoreline. Reconsider the facing leaf groups only within the measured budget. Keep the two desktop poses, compare full-size draws side by side and take one quiet reading of the resulting walk. [Both shores](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#both-shores) records this comparison.

- After accepting both shores, the host asked for [one timed walk and low-cost refinements](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#patches-reflections-and-light-over-the-facing-bank). Vary height, colour and lean over one to three metres with darker short grass under cover. Check the pattern in reflected crowns with moving water. Identify the dark speckles in the facing haze before changing it. Leave any square shadows from twigs for the separate shadow correction.

- At the accepted picture of 29 Dec, keep the same light, sampling and planting. The host asks to save at least one millisecond without a visible change. Measure candidates, compare full-size differences, then test three walks in one quiet turn. The [grass cost study](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#paying-for-the-grass) includes discarded candidates.

### Opening the creek, 30 Dec 2026

The owner chose the creek for the landscape. Keep the existing route as
the default until the owner sees the new view. The draft opts in with
`/landscape?creek`. Grow all 153 individuals under their neighbours and
start at eye height facing the bend, including on portrait screens. A
visitor may walk when the full picture and its near detail have settled.

Measure a cold visit at 50 Mbit/s on eight cores against 10 seconds and
35 MB. Record the first complete picture and last tree separately, and
separate network, growth, packing and placement costs where they overlap.
Reusing individuals remains a measurement only. See the [cold entry
evidence](../../evidence/the-landscape-is-a-forest-worth-filming-live-in-the-browser/RESULT.md#cold-creek-entry).

## Open Questions

- Frame time at eye height in a closed wood, and the time from click to a standing wood, are unknown. Both are measured before the design is settled.
- Which pose costs the most on the finished path, and how much extra resolution fits on a quiet card there?
