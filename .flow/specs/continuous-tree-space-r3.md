---
id: continuous-tree-space-r3
title: Restore fine shoot coverage and trim resident forest wood
after: [continuous-tree-space-r2]
---

## Goal

After inspecting R2 on the live page and in the creek and Hero views, the operator requested connected fine shoots during growth and a fix for the 1,198.61 MiB R2 valley. Stay on the integration branch, with no push or merge.

## Evidence on R2

On the RTX 3080, a 1.5 mm shoot tapering to 0.75 mm at 160 pixels per metre had 10 missing scanlines out of 145 in standalone and 1,051 out of 1,160 across eight streamed Heroes. The live 256-tree run presented no Hero and uploaded none during 10,120 growth steps. The matched 128-tree creek stand already selected the nearest trees at full detail. The 128-tree R2 static wood arena used every one of its 23,918,232 allocated bytes. The corresponding R1 arena used 16,276,272.

## Acceptance criteria

- Preserve a fine shoot from base to tip across subpixel phases, at most two affected pixel columns per row in the regression, with a continuous distance fade and the same coverage in the two curve paths. Verify the close-up tier and detail packing.
- Permit finished stems to receive Hero detail before the last tree matures. Preserve all annual steps, session ownership, regeneration isolation, compaction, and 16-Hero limit. Verify live uploads and visible Heroes during growth, moving p95 at most 17 ms with zero errors.
- Measure occupancy before and after on small stands. Retain the existing precision, demand, steady motion and prewarm checks. Require zero prewarm shadow changes and zero stopped MAD.
- Run the requested narrow checks, obtain independent review through SHIP, and inspect matched Hero views and the single authorized 1,024-tree run at eight unchanged 1080p poses. Require mean GPU time at most 12 ms and settled allocation below 1,100 MiB. Run the full workspace gate on a clean commit.

## Decision context

The operator specified Main Codex gpt-6.3-astra high. Use the GPU pixel checks to decide the ribbon response. Preserve true geometry for tubes. The standalone curve capacity estimate is outside the forest wood bucket. Trace static caster, reflection, resident and transient bytes separately. Keep all changes independent of presets.

## Digest

See the [measurements](../evidence/continuous-tree-space-fidelity/SUMMARY.md#r3-integration). The host owns publication.

## Decisions after measurement

- At 14.5 and 17.5 seconds the nearest trees already reach full Hero weight. Retain 380 px and 16 slots. A final-year upload publishes its worker ID only once no later growth mesh can supersede it. The existing token and queue own regeneration, the existing throttle owns uploads.
- Use the same perspective stroke in both renderers. Ease its 0.46 px half-width in over 45–105 pixels per metre and 0.02–0.048 projected radius. Account for the projected cross-section at the edge of the lens. Return to the physical section as a radius resolves from 0.46 to 1 pixel. Keep the distant forest fade and the real shoot radius in the close material. Leave orthographic geometry alone.
- All valid Hero runs with at least two points still pack, including the first and last point of a simplified shoot. Keep the 2 mm chord-plus-radius tolerance. Reuse contiguous point adjacency and the job's tree identity. Store counts and offsets together to stay within eight storage bindings. Use the arena's local indices for cached shadow and mirror draws, with a base vertex per tree. Reserve transient growth headroom once. Retain all R2 precision and capacity bounds.

## Results

The [R3 proof](../evidence/continuous-tree-space-fidelity/SUMMARY.md#r3-integration) records the test counts, measurements and native inspections. Both close-up tests report zero missing rows on both lenses and both tip sizes. During 256-tree growth the first Hero appeared at step 4,292 and up to 11 were visible before maturity. Moving p95 was 16.7 ms with no browser errors. Prewarm shadow changes and stopped MAD were zero.

The only R3 valley capture passed the allocation target at 1,098.06 MiB, down 100.55 MiB. Its 12.575750 ms mean exceeds the 12.0 ms requirement. Main Codex reviewed the full code diff through SHIP at `101a96b41`. After inspecting R3 the operator accepted this timing miss for shipment and reserved GPU and Far-tree work for follow-up. The [landscape camera follow-up](landscape-free-look.md) carries the final gate and PR authorization.

## Friction

Local queue waits of 90 seconds and about three minutes, 104 seconds of native test helper setup and lack of WebGPU in the built-in browser are operational. Group checks in the queue and use the scripted Vulkan runner. See the [dispositions](../evidence/continuous-tree-space-fidelity/SUMMARY.md#operational-friction).
