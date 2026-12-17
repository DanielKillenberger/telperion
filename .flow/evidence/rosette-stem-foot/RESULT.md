# Rosette stem foot

The [collar sweep follow-up](../rosette-collar-sweep/RESULT.md) corrects the remaining folded bark. The galleries below include both corrections. The measurements below describe the initial girth fix.

## Reproduction on ccfe91863

The narrow stem is present on both sides of the original RTX comparison. The shipped Date Palm at 40 years and the two studies at 18 and 11 years all have a 29.7 mm ground node and a 297 mm shaft (seed 1). The same numbers occur with aerial initiation disabled or with the root plate removed. The ground ring in the plate-zero age-18 study has 38.0 mm radius after flare and extends 24.5 mm underground. The point begins inside the stem conversion, before collar layout, wood rings or the below-grade cap.

Both traits are inherited from Date Palm. The establishment interval is 6.75 years and the first frond's size share is 0.1. The original implementation evaluated that share at each node's own height, permanently keeping the stem at 10% width at the ground. This is the shipped Date Palm exception requested by the owner.

## Stem correction

In `apply_rosette_establishment`, evaluate girth once from the existing maximum stem height before lowering, divided by potential annual rise. Apply that current establishment share to both ends of every stem segment and the ground node. Retain the local height integral at each station and the age at which each frond emerged. This leaves the original shoot taper and the buried end cap in place. The 0.2 mm numerical safeguard now has one source site instead of three. Its inventory shrinks accordingly.

On the corrected build each of the seven seed-1 profiles has a 297 mm ground node. The age-18 and age-11 plate-free studies have a 380.16 mm ground ring including flare and descend 24.46 and 12.54 mm into the soil. The shipped Date Palm has the same ring radius and descends 59.49 mm. With the original full root plate and active stilts the respective ground rings are 328.43 and 379.82 mm. The point disappears in all cases.

`suite::establish::a_rosette_stem_widens_at_the_ground_with_its_crown` failed before the fix with `age 40: ground radius 0.02969999999999999 vs shaft 0.297`. It passes after the fix. All six establishment tests and seven aerial tests passed, including young stem height and girth, within-year growth, mature girth along the entire shaft, ground crossing and wind.

## Dormancy

The native artifact and RTX seed-1 PNG digests against unmodified `eaac34859` match for 10 of 11 shipped presets. The sole difference is the confirmed Date Palm defect above. See the [original comparison](../adventitious-aerial-roots/DORMANCY.md) for the prior values.

I also applied only this stem correction to a separate archive of `eaac34859`, leaving out all adventitious-root code. Comparing that baseline against the corrected branch gave 11/11 identical native and 11/11 identical Hero PNG hashes. Both oak and beech close-ups match. All eight active oak and beech views match the previous draft. Date Palm's new native SHA-256 is `8b44713ae4534dfe116d7cb13ca0790959fd22696e56198aef1cad4af13db2bf` and its Hero PNG is `bb5007de7fac94bcc3fb403bffe4405ada9b45a83516b4be33dfc2f6eb8b4156`.

## RTX 3080 views

[Stem at the soil](BASE.jpg) pairs the previous draft on the left with the corrected build on the right, using identical inputs and cameras within every pair. [Whole trees](WHOLE.jpg) pairs corrected bare and leafed views. Both sheets show 13, 13a and shipped Date Palm in order, seed 1 then 7. The two Screwpine studies use the same plate-free setting as the [age walk](../adventitious-aerial-roots/AGES.jpg), with active stilts. The Date Palm uses its shipped settings. Close cameras use 2.65 m distance and 7° elevation, with target fraction 0.065 and azimuth 55° for the studies and 0.02 and 240° for Date Palm.

The original audit stress case (local `raw/palm-base/STRESS.jpg` under the aerial-roots evidence folder) keeps the original 13 seed 7 bare and 13a seed 1 leafed overlays with the full plate, comparing aerial roots off and on after the stem correction. The original audit requested nine full-strength surface roots with buttress 9, exposure 1 and reach 20. Those 10:1 buttresses enlarge with the corrected stem. Seed 1 has 272–345 mm vertical half-sections, with only 22.6–37.2 mm of distal reach under the shared coarse-root budget in active 13 and 4.9–8.2 mm in active 13a. This produces bulky curved lobes around the base even without stilts. The original full-plate case remains a visual limitation. No shipped input, lateral allocation, collar or renderer changed.

The 1024 × 1024 PNGs are local in `../adventitious-aerial-roots/raw/`. The `palm-base/` subdirectory retains the previous and corrected full-plate studies in `prior/` and `post/`, the no-aerial reference in `control/` and matched plate-free pairs in `stilt/{previous,on,off}/`. Use `13-1`, `13-7`, `13a-1`, `13a-7`, `date-palm-1` and `date-palm-7` with `.png`, `-bare.png`, `-close.png` or the studies' sunlit `-sun.png`. The previous draft's `ROOTS.jpg` and `AGES.jpg` are available at `ccfe91863`.

## Backend checks

The fresh Wasm surface and Forest wire comparisons matched all 11 presets plus the hidden Ordinary control against the isolated stem-only correction on `eaac34859`. Comparing those outputs to the unmodified base again found only the Date Palm difference. Its new Wasm surface SHA-256 is `a1f6b85d00bf10a880a46dce1856a6cc728238574c7b4975e4629e9db21dacfb` and Forest wire SHA-256 is `ac3ca2c030d6f0a83454de8f80b75fec43c2e9207158b4ef562178af322f73e9`. Measurements use the [same method as the original comparison](../adventitious-aerial-roots/DORMANCY.md#wasm-and-forest).

The packaged Wasm measures 1,327,412 bytes, 10,588 below the unchanged ceiling. Formatting, both generation-limit checks, both shader-size checks and all three focused Forest tests passed, including streaming eight trees. This change introduces no shader edits. The earlier moving-camera decision remains with Daniel.

The Hero comparison passed on an active age-11 palm. Its 39,474 vertices matched CPU positions to 3.81 × 10⁻⁶ m and the minimum normal cosine printed as 1.000000. The local `scripts/gate.py --full` package check, typecheck, 664 Node tests and 182 tests without geometry passed. The mandatory nextest rerun of previous failures and new tests passed both rosette regressions and the catalogue walk. The [same seven renderer failures](../adventitious-aerial-roots/RESULT.md#full-gate) reproduced with identical values to the isolated unmodified base. This leaves the local gate red and prevents the remaining 1,352 nextest entries from running in that invocation. No failure was waived or assertion relaxed. The host owns delta review and independent visual QA on the draft.

## Host review

On 17 Dec 2026 the host reported SHIP with zero findings from Piniburger `gemini-4-neon` (s-1468) on the palm correction from `ccfe91863` to `ac61d79a9`, and PASS from independent Astra 6.3 visual QA (s-1469) after inspecting 86 full-resolution PNGs. The host confirmed resolution on both Screwpine studies and the shipped Date Palm for seeds 1 and 7. The [subsequent catalogue integration](../adventitious-aerial-roots/RESULT.md#integration-with-branch-rosettes-and-secondary-rachises) preserves those captures at the host’s request.

## Date Palm baseline verification

[The first rebased CI run](https://github.com/DanielKillenberger/telperion/actions/runs/50155437692) exposed two zero-fluting fixtures still pinned to the pointed Date Palm. To isolate the cause, I ran the same hash functions in an independent archive of `eaac34859` with only the rosette stem correction applied. That control has no aerial-root implementation. Its age-20 mesh hash `0xd2a289648c67041e` and shipped-age curve hash `0xdadc0c1eec09a85b` reproduced the CI values. The shipped-age wood and bounds/motion hashes changed to `0xd82fa1de23b7f3dd` and `0xa37e4cde947ad53d`. Foliage and organ hashes were unchanged. Updated only those four Date Palm expectations and kept every exact comparison. The exhaustive 12-preset fixture and all three fluting dormancy tests passed locally.

The same CI run reported a 114.72 ms lazy map for Laurelin with the 80 ms bound. The unchanged focused test passed in isolation. The grid lookup and map routine are unchanged, and [the base recorded the same timing issue](../bipinnate-secondary-rachises/RESULT.md). No timing threshold changed.
