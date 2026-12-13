---
id: fn-232-the-two-trees-light-emission-cycle-dew
title: "The Two Trees' light: emission, cycle, dew and two trees in one frame"
---

# The Two Trees' light: emission, cycle, dew and two trees in one frame

## Goal & Context

fn-217's design (DESIGN.md in its evidence, sections 3.3-3.5, 6 and 7) split the supernatural group: scale, leaves and blossom for the release; emitted light, its cycle, the dew of light and two trees drawn together after it. Owner, 2026-10-07: full creative freedom for the Two Trees; the brief VISION-TWO-TREES.md asks for flowers that give light on a cycle, two trees in counterphase mingling at the crossover, and a falling dew of light. The old generator's trees never glowed (2026-09-14, luminosity left for later), so this is not release parity.

## Requirements

- **R1:** C2: a frame clock on the renderer (`set_time`), separate from the build's season; the harness and the still runner set it.
- **R2:** L1 floret emission in the organ block; L2 an analytic emitter per tree in the lit shaders, with the lighting interface given world position (Astra: ambient() lacks it; the sky never calls ambient(), so G1 has its own sky integration); G1 analytic airlight, no post-process pass.
- **R3:** K1 the raised-cosine cycle (period, phase, depth, shape) per tree; D1 stateless additive dew from the organ buffer.
- **R4:** C3 T2: two renderers drawing into one target for the Two Trees' strip, each lit by the other's emitter.
- **R5:** every row dormant at neutral, every passed species pixel-identical with the group off; frame cost measured per term; a time strip of both trees, viewed.

## Boundaries

After the release. Depends on fn-217, fn-218, fn-219.

## Decision Context

The operator named this parked spec on 12 Dec 2026. The implementation uses
fn-217 DESIGN.md at 83d46c41e (sections 6 and 7), with fn-218 and fn-219
presets already on master. The operator selected Main Codex gpt-6.3-astra
high for this build. Codex reviews the shared layout and draw paths.

The studio and native hero views use presentation seconds. The 28-second
cycle compresses the legend for inspection. Separate sun maps do not cast
across trees. Each tree receives both flower lights, with no trunk
occlusion for the diffuse emitter. Forest streaming and its lighting are
outside the hero and paired still contract. No pool simulation, postprocess,
version or release notes change.

[Measured results and rendered sheets](../evidence/fn-232-the-two-trees-light-emission-cycle-dew/RESULT.md)

## Friction

Local queue pressure delayed the cold build and initial pair by several
30-second ticks. Source inspection and test writing overlapped admission.
This came from local load. No project change needed.

Review admission took over eight minutes to show a session. The three
requests eventually reached the existing queue. Showing admission state
during the wait would help diagnose delays in MergeFoundry. This belongs
with the local tooling, outside the tree renderer.

## Digest

No inferred requirements. The same tree draws in daylight or at any
moment of the light cycle without regrowing.

| Acceptance | Proof |
|---|---|
| R1, R3 | Independent clock, seek test and two crossings |
| R2 | Floret, diffuse and airlight ablations |
| R4 | One depth buffer and shared light in the paired still |
| R5 | Natural preset comparison, GPU timings and viewed strip |

No open design questions.
