# Unreal: recook the foliage material, then look

The Mac that built this has no Unreal. The C++ and the shader text are written, but nothing here has been compiled or drawn in the engine.

## Recook

1. `telperion-heavy 8 --card --minutes 30 -- scripts/ue-visual-qa.sh --recook-defaults`
2. Commit `plugins/unreal/Telperion/Content/Materials/M_TelperionDefaultFoliage.uasset`. Its graph goes from 5.9 to 6.0.
3. The command also rewrites `M_TelperionDefaultBark`, `M_TelperionDefaultFoliageRt` and `T_TelperionIdentityLimbPose`. Their graphs did not change, so leave them out.
4. `cargo test -p telperion-ffi --test cooked_materials`

Until then a packaged game keeps the old material. It draws a forked stalk only while the stalk's own flower is open, so flowers borne by a shut one float.

## What changed

- The opacity mask of the foliage material reads the instance's custom data from `[7]` (`StalkSeat`). A stalk of a forked cluster stays visible through the whole bloom. Its petals still open and fade at their own time.
- A flower's `[7]` is 1 where stalks fork, else 0. On a shared axis it is the radius, as before.
- A forked cluster without an axis of its own gets no axis instance.
- The blossom check (`scripts/ue_visual_qa/TelperionBlossomAudit.cpp`) lets one stalk hold another where stalks fork. This is not compiled yet either.

## Look at

Use `forked-cherry.family.json` in this folder: a cherry of 8 years, seed 1, 30 flowers a cluster, forking 0.85, about 8,300 flowers.

1. **Joints, counted.** `telperion-heavy 8 --card --minutes 30 -- scripts/ue-visual-qa.sh --tree-checks --only=Blossoms --family=.flow/evidence/a-flower-stalk-forks-into-smaller-stalks/forked-cherry.family.json`. Every flower level must report 0 loose flowers, for this tree and the shipped cherry.
2. **A cluster close up, in full bloom.** Smaller stalks leave larger ones, with no gap at a joint. Compare `cluster-close.jpg`.
3. **The same cluster early and late in the bloom,** by `SetSeason`. Some flowers are still shut or already gone. No open flower may float, and no shut flower may show petals.
4. **The same cluster in wind.** Joints hold.
5. **The shipped cherry and Telperion,** in bloom. They look as before.
