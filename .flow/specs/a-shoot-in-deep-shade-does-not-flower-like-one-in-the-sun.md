---
id: a-shoot-in-deep-shade-does-not-flower-like-one-in-the-sun
title: A shoot in deep shade does not flower like one in the sun
after: [in-a-lean-year-a-plant-sheds-its-costliest-shoots-before-it]
---

## Goal

Flowers and fruit sit where the plant has the light to pay for them. Today a starved stub at the foot of the trunk flowers like a sunny tip.

## Background, read in the code on 23 Dec 2026, not yet proven by a run

- `twigs.rs`, about line 1448, passes `flowering_share * amp` and leaves out the shoot's light, which is known there (`light_level`).
- Seen in close-ups of species 78, 29 and 18: single flowers at the trunk's foot. The hawthorn on the quality check's comparison page shows the same.

## Acceptance Criteria

- **R1** A run confirms the cause on one of the three before anything is changed.
- **R2** A shoot's chance to flower falls smoothly with its light, relative to the well-lit shoots of the same plant, down to none in deep shade. The rule has a published source for flower induction and light within a crown.
- **R3** Plants that flower on old wood or the trunk by nature (cacao, redbud) keep it: their old-wood flowering does not depend on the shoot's own leaves.
- **R4** The number of flowers on well-lit shoots of the flowering presets stays within 5 %; stills before and after, whole and close, for the cherries and two flowering shrubs.
- **R5** A test with a red and a green run.

## Boundaries

- No species branch. A new parameter only if one fixed response cannot serve sun and shade species; ask the host first.

## Decision Context

- 23 Dec 2026, host: before 1.0.

## Open Questions

- Whether the shade tolerance the species already has can set the response.

## Result (23 Dec 2026)

- **R1** Run on the unchanged code, light at each flowering end shoot as a share of the open sky. Species 18: confirmed, 24 end shoots at the foot, the darkest eight at 1 to 6 %. Species 29: in part, its one foot shoot has 17 %, and 46 of 126 end shoots stand under a fifth of the best light. Species 78: not shade; its foot shoot has 54 %, so its flower stays.
- **R2** A shoot forms no flower bud below a tenth of the light on the plant's well-lit shoots and as many as any from 30 % on, smooth between (`grow/bloom_light.rs`). Source: apple needs at least 30 % of full sun for flower bud development, Virginia Cooperative Extension publication 422-021 (2009), https://vtechworks.lib.vt.edu/server/api/core/bitstreams/4047a05b-7ab4-486e-908f-13cc7b37a787/content. The tenth at which it ends has no source of its own; it is this build's reading of "none in deep shade".
- Well-lit shoots are those that carry the best-lit tenth of the leaves. Measured against the single best-lit limb, one leader above the crown stripped dense bushes: manzanita kept 16 % of its flowers and Laurelin 46 %.
- **R3** Only the young wood's share of a side bud follows the light. Cacao keeps all 458 florets, redbud 281,916 of 284,634.
- **R4** On a shoot above 30 % the share is unchanged, so its flowers are the same. Florets drawn: Yoshino cherry 88,215 before and after, wild cherry 135,309 before and after, forsythia 74,540 and 41,796, bottlebrush 11,055 and 8,965. The bushes lose the ones inside and at the foot. Stills: `.flow/evidence/a-shoot-in-deep-shade-does-not-flower-like-one-in-the-sun/before-after.jpg`.
- The three flowering presets, seeds 1, 2, 12 and 42: Yoshino cherry keeps 99.5 to 100 % of its florets, Telperion 96.7 to 99.6 %, Laurelin 98.2 to 100 %. Their flower hashes in `retire_bit_identity` are pinned anew; wood, leaves and bounds are the same bytes.
- **R5** `a_shoot_in_deep_shade_does_not_flower_and_one_in_the_sun_flowers_as_before` is red without the rule.
- With the lean-year rule of #333 merged in: the 32 mountain pines, sages and lavenders of that spec grow the same trees byte for byte and all live, and the three presets draw the same number of florets as before the merge.
- The open question: the shade tolerance a species has does not set the response. One fixed response served sun and shade plants in the stills, so no parameter was added.
