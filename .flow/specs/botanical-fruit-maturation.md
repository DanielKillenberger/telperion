---
id: botanical-fruit-maturation
title: Botanical fruit maturation
after: [petal-tip-notch-morphology]
---

## Goal

Let the same floret set, swell, ripen and shed fruit on a twig or on aging
wood. The operator requests both processes, a shared organ stream and no
dormant penalty. The host approved this design against eaac34859. Main Codex builds under the operator's routing.

## Decision Context

The 500-species audit (`species-500-gap-audit/RESULT.md`, cases 23a and
24, ranks 3 and 6) reports 3,470 twig organs even with a metre of rachis,
and 3,210 organs with closed petals and a bare bole. The 24 and 10 species
estimates overlap. They are prospective coverage, not measured gains.

Source inspection on the requested base confirmed the following.

- `grow/convert.rs::flowering_share` takes the maximum enabled supernatural
  flowering share. `grow/twigs.rs` emits terminal Bloom records. Each has
  only a node and share. Living segments already carry birth year, key and
  residual dormant buds after decay and vegetative use.
- `foliage/bloom.rs` places seasonal florets from lineage draws, then one
  rachis when present. `mesh.rs` exposes one optional organ element and
  its placements. Packed transforms have one scale and the sign already
  marks the rachis. `unit.wgsl` expects at most 64 florets plus that rachis.
- `GrowthSession::drawn_with_season` poses the tree but leaves the flower
  request time unset. Unset currently samples mid-bloom. Field generation
  also uses that default. A season-only extension would hide the result
  in ordinary builds.
- Hero and Forest's promoted detail slots draw organs through shared
  foliage selection and shading. `forest/passes/record.rs` has no equivalent
  distant organ pass. `stalk.wgsl` rebuilds an axis from its heading and
  uniform droop. `foliage.wgsl` uses positive rachis length for grouping,
  which cannot identify a sessile berry.

## Proposed law [inferred]

Nine new rows, in this order, wires 406–414 in this branch. All get finite
named validation, legacy defaults, generated references and Studio controls.
Keep the existing flowering share for tips. Old wood has its own competence
so trunk-only flowering needs no forced canopy bloom.

| Path | Range, default | Meaning |
| --- | --- | --- |
| /bloom/oldWoodFlowering | 0–1, 0 | Fractional propensity of surviving buds to flower |
| /bloom/fruitSet | 0–1, 0 | Fertilization propensity per floret |
| /bloom/ovaryExpansion | 0–12, 1 | Radial growth in petal lengths |
| /bloom/axialExpansion | 0.25–4, 1 | Axial growth relative to radial growth |
| /bloom/seasonAdvance | 0–1 year, 0 | Sample time after mid-bloom in static views |
| /material/fruitRed, fruitGreen, fruitBlue | each 0–1, 0.55, 0.06, 0.02 | Ripe skin in linear RGB |
| /material/fruitRoughness | 0–1, 0.45 | Cuticle roughness |

**Bud origin.** During conversion, independently of leafy twig eligibility,
visit surviving above-ground stem and limb spans with age a in years.
Use the remaining dormant stock B. Candidate j has availability
clamp(B − j, 0, 1) for every integer 0 ≤ j < B. Multiply by
oldWoodFlowering × a/(a+3) × r²/(r²+0.03²) for local wood radius r in
metres. Apply the existing smooth presence window with a dedicated draw.
Use the segment key and j for a fixed longitudinal fraction and phyllotactic
azimuth independent of B, station subdivision and traversal order. Resolve
the local frame, taper and bark contact on the posed wood after scale and
writhe. Carry the seat, outward heading, bud-scale base radius and key into
the same inflorescence function. Keep the supporting node, never add phantom
wood or spend the stock twice. This is a seasonal readout, with no feedback
into the wood solver. Fade emerging stalks with the bud. A sessile fruit's
proximal pole meets the bark. Show trunk and limb contact in section.

**Time and expansion.** Use explicit request season when supplied. Otherwise
sample (opens + lasts/2 + seasonAdvance) modulo one, including field and
ordinary Studio and Forest builds. A zero window bears nothing. Preserve the
existing staggered opening and petal envelope. Let d be wrapped years since
that floret opened and L its existing life. Begin at petal senescence.
With S the clamped cubic smoothstep, propose

    u = (d − 0.75 L) / (1 − 0.75 L)
    set = presence(fruitSet, keyed uniform for this floret)
    growth = S(u / 0.45) × (1 − S((u − 0.65) / 0.15))
    R = petalLength × ovaryExpansion × growth × set × floret vigour
    A = R × axialExpansion
    pigment = S((u − 0.25) / 0.25)

Vigour contains existing presence, fractional floret, taper and scatter
before the petal season multiplier. A closed ellipsoid grows from the
pedicel end with equatorial radius R and axial half-length A. Interpolate
chlorophyll to ripe pigment independently of size so shedding never
re-greens. Retain petals until their own fade finishes, including mixed
stages on one axis. The fractions are starting hypotheses for visual checks.

**Load.** Use V = 4πR²A/3 as a mass proxy. For each pedicel use moment
V × pedicel. For its cluster sum V × t × rachis over its florets at
fractions t. Rotate the original heading toward down through
sin(inclination from down) × M/(M + M₀) radians, initially M₀ = volume
of a 2 cm radius sphere × 0.03 m. This bounded response has zero torque
on vertical axes and zero turn at zero lever or load. Lay the existing
curved rachis on the resulting heading and store that heading for GPU
reconstruction. Turn each pedicel at its own joint. Keep the stalk length
and fruit pole attached through sag, wind and ground rest. Calibrate the
response against the proof trees and record the chosen scale.

**Representation.** Keep one placement per floret, including through
overlap. Append a closed skin to the existing floret levels only for
fruiting, with conservative deviations, smooth ellipsoid normals and an
unambiguous vertex tag. Pack the larger envelope in the transform and
carry relative petal and fruit scales plus ripeness in an optional parallel
organ attribute aligned with instance order. Preserve the three packed
words and rachis convention. Use one core decoder for CPU reference and
portable consumers. Carry active attributes through Wasm and Studio/Forest
packets with length validation. Specialize the existing organ shader only
for active data, including depth, wind, selection and lit passes. Use opaque
skin with a roughness-controlled highlight and no petal eye or translucency.
Keep dormant shaders and uploads unchanged. Check zero-length stalks,
packing boxes, ground, field seats, bounds and thinning explicitly.

## Acceptance Criteria

- **R1** Continuous ovary growth, axial response, load sag, ripe colour and
  gloss on the same floret, plus independent aging-wood flowering. No species
  tests, artificial growth ceilings or alternate grower. Sweep zero, small,
  intermediate and full inputs, season wrap, failed set, fractional stock
  and mixed stages. Check repeatability and organic variation across seeds.
- **R2** Match SHA-256 for all 11 shipped preset outputs against the base,
  including Yoshino Cherry. Compare generated wood, foliage, organ, levels,
  bounds and placements at matching ages and seeds. No dormant allocations
  for fruit, extra draws or GPU regression. On RTX 3080 pair warmed base
  and candidate runs under identical views and clocks. Report raw sample
  summaries, variation and median GPU delta per workload, requiring ≤0%.
  Record active build, triangle, byte, draw and GPU costs separately.
- **R3** CPU, Hero GPU, Forest GPU and Wasm agree on organ stage, placement,
  skin and stalk attachment. [inferred] Match decoded positions within
  packing error plus float rounding and pigment within one encoded step.
  Check the existing draw count per organ level. Escalate any extra pass.
  Exercise live Studio and asynchronous Forest with eight trees through
  promotion, camera motion and wind. Missing adapter is inconclusive.
- **R4** Inspect matched RTX before/after whole trees and close views for
  Apple, Citrus and Rowan (single, glossy and clustered fruit), Cannonball
  Tree (hanging trunk racemes), Jabuticaba (dark sessile trunk berries)
  and unchanged Yoshino Cherry bloom. Include green and ripe stages and
  a second seed. Reject floating, buried, faceted or popping fruit.
- **R5** Record proof in `.flow/evidence/botanical-fruit-maturation/RESULT.md`
  with reproducible inputs. Run guards, gate and package checks in the
  requested two-thread queue. Obtain Main Claude Fable 5.2 SHIP and 14/14
  CI on an unmerged Draft PR.

## Boundaries

Proof trees are parameter fixtures. No preset edits, perennial woody raceme
growth, species-specific accessory structures, resource feedback, or migration
of the parked flowering system. Approved scope covers existing Forest organ
detail and manual season sampling. New distant organ rendering, automatic
session playback and external engine ABI changes are excluded, including legacy FFI and GLB export.

## Digest

[inferred] Nine rows, seasonal readout of residual buds, volume-based sag,
one optional attribute and manual time sampling. A floret ripens at its
own attachment on a twig or older wood. R1–R4 check continuity, 11 hashes,
RTX cost, four consumers and six visual targets. R5 covers review and CI.
Perennial wood and flowering migration stay separate. The host approved the wires, clock and renderer scope on 17 Dec 2026.

## Review decisions · 17 Dec 2026

The host approved four refinements after the paired RTX close-ups and round
one review. Old-wood buds use the transported segment side and ray contact
against the swept bark. At ground contact the developing cluster uses one
clearance share about its fixed seat, including the reconstructed stalks.
This keeps the joints together. Ordinary blossoms keep their ground rest.

Forest previously sent leaf uniforms to its promoted organ buffer. Correct
that pre-existing defect for every promoted organ so a trace of fruit set
cannot change the colour of all the flowers. This intentionally corrects
Forest flower pixels. The generated preset bytes and Hero controls must
still match. The published Three.js adapter also consumes the active Wasm
attribute in the existing instanced draw, using per-instance attributes for
development before motion and shadow projection.

## Operator skin refinement · 17 Dec 2026

Following the first RTX views, Daniel requested procedural texture with no
new parameters. The shared Path B material function reads ellipsoid-local
coordinates, the existing instance variation, ripeness, sun exposure and
roughness. Use filtered pigment mottle, sun-facing blush, fine pores and
specular variation, with rougher and darker stem and calyx poles. Only
developing skin invokes this math. Confirm in matched close views for
Apple, Citrus, Jabuticaba and Cannonball Tree. Regenerate the canonical
HLSL mirror without adding a UE organ consumer.

The host chose to keep the published adapter's two external imports. WebGL
uses its usual material hooks. For active fruit in Three.js WebGPU, callers
pass the optional `three/tsl` module as the third argument to `buildThreeTree`.
If omitted, drawing the developing mesh there must name the missing module.

## Ground and package checks · 17 Dec 2026

At a tip whose best petal rest already crosses the packing margin, keep
that existing shortfall in proportion to the remaining petal pose. A trace
of fruit must never remove the entire cluster. The host approved broadening
the sessile contact after checking the trunk flare at pixel scale. Move the
cluster seat into bark by 0.30 R² / (R + pedicel + rachis), where R is
the largest swollen radius, bounded by supporting radius and axial depth.
The host also approved removing unused link padding from the package Wasm
with rust-lld if the measured result fits the unchanged 1,338,000-byte
ceiling and passes the package, distribution and browser checks.

## Timing protocol clarification · 17 Dec 2026

The host requested a single 20-block confirmation after the first five
ABBA blocks measured +0.0005 ms. Keep both the first reading and all 25
blocks together. Verify dormant shader instructions, draws and uploads.
The host calls sub-0.1% differences within run-to-run jitter parity only
where these checks hold. Report the signed measurement against the
operator's original ≤0% target separately. The first audit found a spare
colour slot overwritten on ordinary flowers. Populate it only when an
active development attribute is present, preserving the normal upload.

## Verification · 17 Dec 2026

[Local results and reproduction](../evidence/botanical-fruit-maturation/RESULT.md)
include the six RTX studies, the digest table, active costs, the
dormant comparison and the seven local GPU failures reproduced with
identical assertion messages on the independent base checkout.
[Scheduling and test friction](../evidence/botanical-fruit-maturation/FRICTION.md)
records the queue delays, hidden build hooks and two contended timings.

| Criterion | Evidence |
| --- | --- |
| R1 | Growth, sag, closed skin, attachment, repeat and seed tests |
| R2 | 11/11 SHA-256 matches, identical dormant SPIR-V and 28 draws, −0.00921% aggregate |
| R3 | Exact packet round-trips, Studio and 8/8 live Forest promotions |
| R4 | 46 matched views, 3 byte-identical Yoshino controls |
| R5 | Fable 5.2 SHIP at b72837039, local gate red on seven inherited failures, CI pending |
