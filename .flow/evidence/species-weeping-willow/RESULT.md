# Weeping willow · 14 Dec 2026

> On `master` this summary stands alone. The stills, scripts and data it names are at `aef270243` on `goal/living-forest-cinema` (PR #226), under `.flow/evidence/species-weeping-willow/`: `git show aef270243:.flow/evidence/species-weeping-willow/<file>`.

The mature tree forms a broad dome with a hanging fringe. The youngest shoots show angular bends, clearest on the sapling. No growth, motion or rendering implementation changed.

## Visual check

All stills were inspected. Native RTX 3080, base 17100b85c plus this preset, seed 42, automatic levels and no figure. Each render ran under `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan`.

- [Sapling](sapling.jpg) at age 8 shows a slender upright leader, narrow blades and long early shoots. Some turns near the ground are abrupt. Camera azimuth/elevation/fill 85°/6°/0.77.
- [Mature](mature.jpg) at age 51 shows an uneven hem and dark bole beneath a rounded crown. Camera 55°/4°/0.80.
- [Under the curtain](detail.jpg) shows the pointed blades and pale reverse against the fork. [Root flare](flare.jpg) shows elongated fissures and exposed roots. The trunk grows relatively straight. Camera distance/targetHeight/azimuth/elevation 6/0.34/115°/−4° and 2.7/0.07/105°/12°.
- [Winter](winter.jpg) shows the same tree with foliage hidden, 255°/2°/0.78. The rising limbs carry the hanging wood even with zero foliage instances drawn.
- [Forest](forest.jpg) shows seeds 1, 42 and 7 through [add_tree_streaming](willow_stream.rs) from 31 m along Z. The first native frame has thinner coverage than the individual stills. This checks forest ingestion only.

## What controls the curtain

The direct build leaves the legacy risePrimary, gravitropism, hang, sag and pendulousLength rows dormant. The active form traits lift the scaffold and vary droop with physiological age. Reducing reach from 3.5 m and increasing crown clearance kept the mature fringe off the ground. Scaling reach with radial distance shortens shoots near the trunk.

[Measurement source](willow_drop.rs) counts primary twig runs attached directly to structural wood, excluding their side forks. Drop is first node height minus last node height. A steep tip ends with a normalized Y component below −0.95. Width is the skeleton's X span. Both Rust probes run as temporary examples under their respective core and render crates in profile ci.

| Seed | Height × width (m) | Drop median / p90 / max (m) | Steep tips / runs | Tips at ≤0.221 m |
| --- | --- | --- | --- | --- |
| 1 | 8.94 × 8.77 | 0.96 / 1.81 / 2.66 | 2896 / 3928 | 0 |
| 7 | 8.91 × 9.20 | 0.98 / 1.86 / 2.74 | 2954 / 3970 | 0 |
| 42 | 7.58 × 8.57 | 1.00 / 1.87 / 2.72 | 2936 / 3970 | 0 |

**Capability gap.** Length is available. Smooth curvature at long reach is limited. In pipeline/grow/twigs.rs the primary trajectory takes two to four steps and keep_above_ground redirects a step crossing 0.22 m. The [5 m reach trial](limit.jpg), changing only twigReachM from 2.32 to 5, reaches 5.84 m maximum drop on seed 42 but puts 254 of 3970 tips within 1 mm of the floor or lower. The ground-level shoots turn sideways. Seeds 1 and 7 put 226 and 287 tips there. The chosen reach leaves some visible corners, especially in the young and bare views. The host retains visual acceptance.

## Botanical calibration and motion

The [NSW Flora](https://plantnet.rbgsyd.nsw.gov.au/cgi-bin/NSWfl.pl?lvl=sp&name=Salix~babylonica&page=nswfl) supports the 120 × 17.5 mm blade (6.86:1) and pale underside. A 96 × 12.5 mm trial produced brush-like clusters. The generator groups small elements into fronds when the ratio of target to optical area exceeds 7.5. The selected size gives distinct blades. Only rhoDry changes among physiology rows, using the [USDA i-Tree Salix estimate](https://www.fs.usda.gov/nrs/pubs/gtr/gtr-nrs200-2023_appendixes/gtr_nrs200-2023_appendix11.pdf#page=23) of 390 kg/m³ as a genus proxy.

The [Three.js probe](motion.mjs) runs with Node after the package build. Seed 42 gave 8 meshes, 384 solver limbs and 38,382 foliage seats. After 90 frames at 60 Hz with wind 0.7, median seat displacement was 0.664 m and maximum 1.234 m. After switching off wind and pressing a 0.5 m sphere against one primary limb for 90 frames, maximum displacement was 0.552 m and median zero. This measures shared limb motion, without claiming independent simulation of each strand.

## Verification

Formatting, generation limit and compile size guards passed. Catalogue identity, checked rows, preset round trips, parameter reference, capability, preset walks, geomorph endpoints and the willow GLB round trip passed. The two catalogue digests now include the willow table and walks.

The generated catalogue registers ABI 10. Build and artifact ceilings passed with 1,060,114 of 1,338,000 bytes for telperion.wasm and 112,968 of 200,000 for presets.js. Growth against a PR base remains unchecked. Dist built all 30 cases, including willow seeds 1, 7 and 42 at 22, 24 and 23 MiB. Browser bindings, Three.js motion and 55 Studio, tree-space and preset tests passed. [Friction](FRICTION.md) covers transient device loss and the missing Studio build prerequisite.

Seed 42 generation_digest, profile ci

```json
{"fieldOnly":{"field":"183f82b28a4ca3b5","leaves":"669b18c6d2d9c95b","plan":"e1acc9ebfc99ea5d"},"mesh":"f0fc08e01a6d9368","pipeline":{"element":"f031ea91540d9450","field":"183f82b28a4ca3b5","leaves":"2cd9efdcac6ccfd3","plan":"e1acc9ebfc99ea5d","structure":"d3be45ec7d9b81ab","tree":"b1dd2b9fe754737e","wood":"03c8af01c2787a8e"},"preset":"weeping-willow","seed":42}
```

## Review round 1

At 50aed3576 both material_detail lists omitted Scots pine and willow. The public library and MCP tests each expected eight entries and returned ten. After adding both species in catalogue order and checking both service counts against CATALOGUE.length, all 5 material tests and 35 library and MCP tests passed. Workspace formatting passed.
