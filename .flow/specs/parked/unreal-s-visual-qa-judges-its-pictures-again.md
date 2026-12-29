---
id: unreal-s-visual-qa-judges-its-pictures-again
title: "Unreal's visual QA judges its pictures again"
---

# Unreal's visual QA judges its pictures again

## Goal

`scripts/ue-visual-qa.sh` without further options runs to its end again, so that its pixel verifier judges the pictures. Today it stops with exit 4 at its collider sweep, before any picture is judged. Nobody noticed, because no gate runs it.

## What was found

On 28 and 29 Dec 2026, Unreal 5.9 on an RTX 3080, the sweep ended with the same number under the plugin of 9ef3c0e1a and under the one with the Studio's bark:

```
LiveCount 2 GPU=X=0.123 Y=-2.734 Z=100.100 CPU=X=0.123 Y=-2.734 Z=100.100
Pinched gap 0.20 moved 1.6279
```

- The case: a twig's foot stands between two spheres with a gap of 0.2 cm. `CheckColliderSweep` in `scripts/ue_visual_qa/TelperionVisualQACommandlet.cpp` asks that it leaves both and moves less than 10 cm, and that card and processor agree.
- **The part that fails is the agreement.** The two differ by less than 0.001 cm, since every printed decimal is the same, and `CheckGpuPivot` allows 0.0001 cm. The second message names the wrong thing.
- **The place itself is right.** `TelperionClearance.ush`, written out again in 32-bit numbers, clears both spheres in each of 10,000 pairs (padded radius 35 to 60 cm, gap 0.2 and -0.5 cm, four directions).
- **Rounding is enough to explain it.** The way out is a direction taken from a very short move. One rounding step in the inputs moves the result by up to 0.0003 cm at a gap of 0.2 cm, and by up to 0.01 cm at -0.5 cm.

## Acceptance Criteria

- **R1** The general visual QA passes its collider sweep on master and reaches its pixel verifier.
- **R2** What card and processor may differ by at a pinched pair follows from the arithmetic, and the other places of the sweep keep 0.0001 cm. Or the way out is computed so that rounding grows less, and all places keep it.
- **R3** A message names the condition that failed and the size of the difference.
- **R4** Whatever the pixel verifier says once it runs is recorded, and each fault it finds is fixed or gets a spec.
- **R5** Something says so when this QA fails again, for example a line in `npm run release:check` or in the plugin's release script.

## Boundaries

- No change to how a twig leaves a sphere that can be seen in a game.
- The verifier's own limits are not moved to let a picture pass.

## Open

- Not known: since when it fails, and whether another card or driver passes.
- Not known: whether the pixel verifier passes. It has not judged a picture since the sweep began to fail.
