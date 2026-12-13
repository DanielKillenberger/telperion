---
id: two-trees-tolkien-redesign
title: Grow the Two Trees of Valinor with distinct crowns, flowers and light
after: [fn-232-the-two-trees-light-emission-cycle-dew, fn-386-rung-2d-two-trees-visual-pass-and-live]
---

## Goal

Daniel asked on 13 Dec 2026 for Tolkien's trees to be recognizable by their living form, even between peaks. Astra 6.3 high owns the design and build by his request.

## Acceptance Criteria

- **R1** Grow separate architectures from catalogue rows. [inferred] At seed 1 the silver tree stands taller. Its ascending limbs, cool fluted trunk and spreading crown contrast with warm arched boughs and hanging sprays. Both retain live foliage and flowers.
- **R2** Close GPU views resolve silver backs against dark green and open white cups, gold margins against young green and hanging flared horns. Petals emit directly. See dew, interior illumination and mutual spill at 0, 7 and 14 seconds in the same paired frame.
- **R3** New rows are numeric, neutral at zero and blendable. Keep the six natural presets unchanged, compare seed 1 GPU PNGs and check generation, catalogue, guards, package budgets and full gate.
- **R4** Inspect both Studio presets and paired results, retain high-resolution PNGs locally and a compressed sheet with the [results](../evidence/two-trees-tolkien-redesign/RESULT.md). Independent Codex review to SHIP and draft PR only.

## Boundaries

Keep growth, shared illumination and one pipeline. Leave physiology, top-level tabs, RGB controls, version and changelog alone.

## Decision Context

- [The Silmarillion, Of the Beginning of Days](https://martijn.coppoolse.com/books/paragraph/55373) governs leaf faces, edges, flower motion, temperatures and falling light. The beech comparison describes young green. It gives no reason to copy a beech's branching. Use darker upper surfaces, a turning silver underside, thin gold margins and long pendent racemes.
- [The Book of Lost Tales I, III](https://tolkienjrrlosttales.blogspot.com/2013/03/3-coming-of-valar-and-building-of.html) gives Laurelin luminous bark and enough shelter for a gathering. Use warm wood and legible space beneath the canopy. Follow the later order of flowering.
- [Morgoth's Ring, Annals of Aman §27 and Later Quenta §§15–16](https://b3.ewinerysolutions.com/assets/client/File/morgoths_ring.pdf#page=57) supports the alternating sources and softer overlaps. The cherry comparison in the later drafting suggests open white petals. Retain the accelerated 28-second cycle, with equal fractional light at each crossing.
- [Unfinished Tales, A Description of the Island of Númenor](https://ebookscape.com/middle-earth/unfinished-tales-j-r-r-tolkien/) distinguishes the golden malinornë. Its seasonal gold carpet belongs to another tree. The Silmarillion, Of Eldamar and Akallabêth, traces the white likeness through Galathilion, Celeborn and Nimloth. Preserve a recognizable pale branching structure when the glow wanes.
- Tolkien's [The Shores of Faery, 10 May 1915](https://www.tolkienestate.com/painting/the-silmarillion/) frames Valinor with two sweeping trees. In the painting the crescent and cold blue are on the left, the sun and yellow horizon on the right. Use that placement and the arched negative space between them. The highly stylised silhouette gives no leaf anatomy.
- Tolkien's [Silmarils device, TAI 67](https://tai.tolkienists.org/t/heraldicdevices/) and [White Tree and Seven Stars, TAI 460](https://tai.tolkienists.org/tai/460/) are heraldic references for the paired light and clear silhouette. Neither establishes relative dimensions. Height order, fluting, star-like tips, honey bronze and weeping habit are Daniel's art direction. No claim of exact reconstruction.
- On ae0ec1115 both form tables match. Existing bloom geometry already supports droop, spread, taper, cup, curl and width. Use those before adding topology. Two trials of steep lateral targets still produced horizontal tiers under load. Add a graded living limb recovery term in annual posture, and a light response on reflective blades and petals in the existing emitter block. Keep defaults zero.

## Parameter design

All three new real rows blend linearly and default to zero, including when omitted on the Rust wire. Studio restores missing rows on frozen library entries before validation. Existing explicit values still go through validation.

| Catalogue path | Interval | Telperion / Laurelin | Consumer |
| --- | --- | --- | --- |
| `/traits/form/limbLift` | 0–0.25 rad | 0.16 / 0.145 | Annual posture recovers some vertical pitch deficit in shade, scaled by physiological youth and greenness. |
| `/supernatural/light/lustre` | 0–1 | 0.47 / 0.29 | Blade shader catches the crown's radiance with the existing back or margin coating and the reflected view direction. |
| `/supernatural/light/throat` | 0–1 | 0.96 / 0.96 | Petal shader attenuates the rim relative to the throat. Stalks remain unlit by this term. |

The existing bloom surface already spans 0.24 m upright sprays of four flowers opening to 69° and 0.92 m pendants of six flared flowers opening at 4°, widest 90% along each petal. That difference survives paused time. Dew is a separate contribution. In Studio the pair uses one camera fitted to both axes and one clock. Check both crowns fit at 390×844, 375×812 and 1280×900.

## Digest

[inferred] Use seed 1 and repeatable camera poses. Distinguish the pair through growth and organ geometry. Verify the pair, details, Studio and unchanged natural outputs. No open design questions.

## Friction

Five reports on 13 Dec 2026, disposed here.

1. A still lost to a device refusal (0.1 min). Avoid overlapping native capture jobs.
2. Refusals even with a file lock and no WebGPU in the built-in browser (2 min). The gallery example now shares one device. Use a hardware-capable headless browser for fallback.
3. The read-only review sandbox cannot create the queue lock (3 min). The host prepared the diff for each reviewer in the queue. Keep test execution on the host.
4. Overlapping gates caused 103 refusals and a cold boundary build timeout (5 min). Serialize device work. Warmed compilation passed unchanged.
5. The NVIDIA driver refused simultaneous devices even on a quiet card (2 min plus browser diagnosis). Headless Firefox enabled live verification. Host driver recovery remains outside this repository.
