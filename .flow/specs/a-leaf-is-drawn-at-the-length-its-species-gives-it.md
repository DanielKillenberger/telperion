---
id: a-leaf-is-drawn-at-the-length-its-species-gives-it
title: A leaf is drawn at the length its species gives it
---

## Goal

`element.length` says how long a species' leaf is, and the tree carries leaves of that length. Today most are drawn much shorter: a whole leafy shoot is scaled down to fit the piece of twig it sits on, and its leaves shrink with it. A real plant does the opposite. A short piece of twig carries fewer leaves; the leaf keeps its size.

## Background, corrected on 23 Dec 2026 by two separate runs

- The first version of this spec rested on `foliage_length_m`, which measures the first blade along the axis of its whole shoot, not along the blade. A black pine needle standing 74 degrees off its shoot read as 3.2 cm and is 11.7 cm long, set 11.6. The species builder repairs the measure in its own pull request; this spec uses that one.
- What is real, over 181 trees grown on d343744ea with the spring scale taken out: 39 trees draw their leaves under three quarters of the set length, 17 under half, 6 under a quarter, nearly all of them shrubs with small leaves. Sagebrush is set to 3.9 cm and drawn at 0.24 cm. None of the 11 presets with leafy twigs is under 0.85.
- For broad leaves the cause is `sc = sc.min(cap)` in `place_carried_sprays` (`foliage_pack.rs`), with `cap` the piece of twig over the shoot's axis: a 9 to 11 cm shoot on a piece of 0.4 to 6 cm. `fitted_scale` divides a piece among several shoots and acts on needle shoots only (dawn redwood 0.37).
- `apicalTuft` shrinks leaves at free tips by up to 55 % and is the largest cause in 6 species.
- The numbers, the ways tried and a recommendation: `.flow/evidence/a-leaf-is-drawn-at-the-length-its-species-gives-it/DESIGN.md`.
- Raising `element.length` per species until the drawn length is right makes the parameter say something false.

## Acceptance Criteria

- **R1** A run proves the cause on three species before anything is changed.
- **R2** The typical mature leaf of every shipped preset is within 10 % of the set length, apart from what the model does on purpose. In the library, trees more than a quarter short fall from 39 to at most 18, none is under a quarter of its length, and each one still short is named in the result with its cause where known. Bringing those right is not part of this change.
- **R3** On a species' typical piece of twig the shoot carries fewer leaves or a shorter axis, never smaller leaves. How many comes from the species' parameters alone, so the shoot is the same at every seed and age, and it moves by degree: the last leaf grows in by size. A piece shorter than the typical one still shrinks its shoot, as today: up to 26 % of the shoots of the weeping willow preset and 23 % of ordinary's.
- **R4** Leaf area is what the twigs carry at full leaf size. Stated and measured before and after per preset: leaf area, leaves, placements, triangles, build time, memory. The light and the sugar budget of growth keep today's numbers, so no tree grows another skeleton. Species whose drawn and modelled leaf area, or whose area before and after, differ by more than 1.5 times are listed. Trees whose leaf length was right keep their leaf area within 10 %.
- **R5** Shoots stay on their twig: none hangs past the end of its span further than a real shoot would, none floats.
- **R6** Before and after stills of all shipped presets and twelve library species (conifers with long and short needles, broad leaves, shrubs with tiny leaves, a compound leaf), whole tree and close up. The owner sees them before the merge.
- **R7** A test measures drawn against set length and fails on today's code.
- **R8** Renderers, three.js, Unreal and exports take it without changes of their own, or their changes are in the same pull request.

## Boundaries

- No species branch, no correction factor hidden in the presets.
- `apicalTuft` stays an intended exception: it promises smaller leaves at free tips.
- Preset values fitted by eye to the shrunken leaves may need a new value; each such change is listed with its reason.
- Out of scope: new leaf forms.

## Decision Context

- 23 Dec 2026, host: belongs before 1.0, because it changes nearly every tree and a later change would alter everyone's trees. AGENTS.md, "Generator evolution", allows such a change with evidence. The owner decides on the pictures.
- The builder first proves the cause and sends the host a design page with trial numbers; no full build before the answer.
- 23 Dec 2026, builder: the cause is proven on sagebrush and refuted on black pine (the measure) and flowering dogwood (drawn in spring, young leaves at 0.34 of full size; 0.92 without that).
- 23 Dec 2026, builder: R4 could not hold as first written ("total leaf area stays what the model computes"). The model gives sage 53 and sagebrush 18 m2 of leaf per m2 of ground under the crown, against a median of 4.4 over all trees; full-size leaves at that area make solid balls.
- 23 Dec 2026, host: R4 and R3 reworded as above. The smaller fix is built: one shoot per species, with as many leaves as its typical piece of twig holds. Placing single leaves beside whole shoots in one tree would need a second leaf mesh in every renderer, the C interface, Unreal, Wasm and the exports.
- 23 Dec 2026, host: needles get the shorter shoot only, no rule that drops shoots; some needle trees stay a little short.
- 23 Dec 2026, host: the 0.88 of a shoot of two leaves and the needles' 1.10 to 1.20 are centred on 1 in a commit of their own, with stills of the seven presets it changes.
- 23 Dec 2026, host: R2 changed to the wording above. It asked for 10 % on every library species; the rule that would mend the rest thins trees that are right today (yew to 0.46 of its leaf, Douglas fir to 0.62).
- 23 Dec 2026, host: needle trees that lose 13 to 17 % of their leaf area to the centring are right that way; their needles were too long.
- 23 Dec 2026, host: the distant spruce test no longer asks for 60 % green under 30 m, because the full-detail shoot itself has 52 to 56 % at 15 m. It asks that the simpler shapes keep at least 0.95 of the full shoot's green at about 40 distances from 5 to 200 m. Table and pictures: RESULT.md, "A changed test".
- 23 Dec 2026, host, on the line above: the green is averaged over all sides of the shoot, because the shoots of a crown stand in all directions and one angle is not what a crown hides.
- 24 Dec 2026, host, in place of the two lines above where they differ: their numbers were the builder's mistake; the full-detail shoot has 64 % green at 15 m on master and 60 % here. The floor is 0.75 of the full shoot's cover, mean over all sides, which is what master holds today: the fade between two shapes costs up to a quarter. The work on branch `the-forest-s-fade-keeps-the-cover` mends the fade and raises the floor to 0.95. The 60 % floor stays out, because the full shoot leaves it no room.
- 24 Dec 2026, host: each blade that stands for a round needle is turned to the side covered least so far, so Scots pine passes #339's test of cover from every side at its own limit.
- 24 Dec 2026, builder: a step of a shoot is kept only where it is a quarter nearer to the finest shape than the one below it. Scots pine's step of 32 blades drew a tenth too bright.
- 24 Dec 2026, host: the pull request is not merged until the owner has decided how the spruce's cover is judged, by the mean over eight sides or by one side. The lowest cover for both is in RESULT.md, "A changed test".
- 23 Dec 2026, quality check: also Atlas cedar (60): set to 25 mm, drawn at 4.8 mm. Teak (185) does not belong here: set 18.9 cm, drawn 18.6 cm. Evidence: ENGINE-GAPS.md on qa/a-gate-decides-when-a-tree-is-good-enough.
- 23 Dec 2026, builder, on the line above: the repaired measure reads Atlas cedar at 1.11 of its set length before this change and 0.97 after. The 4.8 mm does not come from these runs.
- 23 Dec 2026, owner: has seen the before and after pictures and agrees to the merge once every check passes.
- 25 Dec 2026, owner: approved the merge on pictures of the spruce at 15 to 100 m ("lgtm!"), with the thin crowns at 100 m left to a fix of their own, `a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is`. The rule for the spruce's cover stays the mean of eight sides, as the test has it.

## Open Questions

- Single leaves beside whole shoots in one tree, so that no piece of twig shrinks a leaf: worth a second leaf mesh only if small leaves still show.
- How many library species need their other rows refitted afterwards.
