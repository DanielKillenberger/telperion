# Petal-tip notch morphology

The CPU projection uses the finest floret triangles looking along the
flower axis. The five images use the #214 step 38 bloom settings on a
default five-petal, 12 mm blossom. From left to right, the notch shares
are 0, 0.05, 0.15, 0.30 and 0.50. The second flower has rounded shoulders
with a shallow central dip on each petal. The last shows the limit of the
dial. These are silhouettes, without material or lighting.

![Five CPU projections](outline.jpg)

## Measurements

- Before editing the builder, the test fingerprinted the full position,
  coordinate, index and level buffers at 4e2cec761. The six ordinary
  shapes shared 11b1ed218b01c6a7. Telperion gave f08d05e18d35c350 and
  Laurelin 9fdb9d0ccc71b37e. The zero setting reproduced all eight.
- Projecting along the first petal's axis gave cleft depths of 0.60,
  1.80, 3.60 and 6.00 mm within 0.000001 of the requested length share.
  All tested blade faces wound outwards and the elements validated.
- The floret levels at zero have 26, 46 and 146 triangles. Each nonzero
  sweep point retained those counts and added a 216-triangle close view.
  The selector's half-pixel rule is checked at unit scale with the
  0.05 notch, 150 pixels per metre and 10,000 pixels per metre.
- We skipped the local full GPU gate and live rendering to avoid NVIDIA
  contention with other workers and `gno-serve.service`. The service
  stayed active. [All 13 GitHub Actions checks passed](https://github.com/DanielKillenberger/telperion/actions/runs/49155103288)
  on reviewed implementation `f36e1eff0`, including the render job.

## Local checks

Rust used the ci profile. Both guards passed two tests each. Foliage
passed 84 tests with one ignored reference and 28 without default
features. The catalogue passed 13 tests, the references two, the preset
row sweep one and telperion-wasm 11 including its boundary test.

The package built and passed type checking and 421 Vitest cases.
The budget check measured 944,652 Wasm bytes against 1,338,000,
88,740 preset bytes against 200,000, and 280,397 Brotli bytes for the
growth path. CI checks growth against the eligible base package.

The generation guard first flagged the fixed eight intervals and unit
blend weight. Both are now classified in the generation limits inventory.

## Review follow-up

At width 0.002 m and share 1e-7, the original fan failed validation after
rotation. The new spacing rule accounts for float32 precision at the tip.
The regression test covers seven depths at four widths and the Yoshino
settings. The sheet above predates the additional float32 rounding of
local vertices.

The forest's tree and hero pool pass `mesh.foliage.element` to the
morphing bucket. The hero pool submits `mesh.organ` separately through
`Foliage::submit` and `Level::Chosen`. The flower selector uses the
half-pixel rule and may prepend a two-triangle card when small enough.
The counts above refer to the core ladder before that optional card.

## CI follow-up

The first Actions run, 49154720921, found four changed catalogue digests.
A temporary probe removed only the zero notch from debug and JSON text
and excluded its path before refusal pairing. All four prior digests then
matched. Restoring the complete inputs and pinning their measured values
passed all five catalogue identity tests locally.

The merge build included #212. Its 997,858-byte Wasm exceeded the 5%
growth share against 940,491 bytes on the requested base, within the
1,338,000 ceiling. The PR names this growth in Decisions. The isolated
branch adds 4,161 bytes against that same reference.
