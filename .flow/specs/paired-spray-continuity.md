---
id: paired-spray-continuity
title: Paired spray continuity
after: [decussate-needle-sprays]
---

## Goal

Keep needle geometry continuous as opposite share changes in a spray with appressed scales and planar fans.

## Acceptance Criteria

- R1. Check every change of blade count in a free spiral, appressed spray and appressed fan. Keep the same blade identities as the last blade dwindles, including the transition to full pairing.
- R2. Validate real blade triangles near an integer count. Avoid a spurious extra blade below float resolution.
- R3. Keep zero pairing and the full-pair Tuscan Blue study unchanged. Check [preset parity and results](../evidence/rosemary-leap-integration/RESULT.md).

## Boundaries

No new parameter or species condition. Keep all drafts unmerged.

## Decision Context

On 514f17faa the mixed-trait tests jumped at full pairing for appressed needles and at 1/17 for the fan. The host approved moving appression before the blend and preserving fan slots while blades dwindle. The reviewer independently found the orientation jump (S3) and flagged fractional tails near integer counts (S2).

## Digest

Keep the original spiral as the reference for both fan placement and the turn into paired leaves.
