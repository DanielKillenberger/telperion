# Scots pine · 13 Dec 2026

> On `master` this summary stands alone. The stills, scripts and data it names are at `aef270243` on `goal/living-forest-cinema` (PR #226), under `.flow/evidence/species-scots-pine/`: `git show aef270243:.flow/evidence/species-scots-pine/<file>`.

The shipped table grows one stem with a broad, irregular crown. The upper leader remains visible. The lower bole is dark and fissured, changing to orange over 3.7–7.1 m. No generation, material, selection or renderer implementation changed.

**Anatomy gap.** [Needle detail](detail.jpg) shows separate origins. In `pipeline/grow/spray.rs`, `build_conifer_frond` advances the origin along the shoot for each index and rotates it by the golden angle plus jitter. The catalogue has no shared attachment or persistent sheath for a pair. A [Scots pine fascicle](https://www.conifers.org/~conifers/pi/Pinus_sylvestris.php) has both. This preset matches needle scale and colour. True paired anatomy remains open for the host.

## Shape and colour

Native RTX 3080, four samples per pixel, seed 42 unless marked. Every render ran under `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan`. The default device request failed with NVIDIA NV_ERR_STATE_IN_USE. Disabling implicit layers for the command restored hardware capture.

- [Habit](habit.jpg) shows the age-12 leader, the age-76 crown and the same mature scaffold with leaves hidden. Azimuth/elevation in degrees were 10/6, 96/5 and 300/6. Mature fill was 0.82. The mature example has a domed, uneven outline with a high point rather than a flat top.
- [Detail](detail.jpg) shows the transition, flare and generated shoot. The headless cameras used distance/targetHeight/azimuth/elevation of 8.5/0.34/95/−4 and 1.8/0.02/90/19, then the leaf view. Reducing the mature radius from 45 to 12 mm kept lower root collars dark. Higher buttresses and reduced exposure helped the flare join the trunk.
- [Distance](distance.jpg) shows unscaled crops at 210 m, 1080 px high and 45° field of view. Left is standalone at azimuth 96°. Right is ForestRenderer with seeds 1, 42 and 7 through add_tree_streaming. The forest crowns are thinner, but all three retain green sprays. The [forest probe](pine_stream.rs) runs as a temporary telperion-render example from the repository root, with the same GPU wrapper. The standalone shots used the headless example with automatic levels and no figure.

Tune means across seeds 42, 1 and 7 follow. The age-55 first trial kept foliage down to 1.98 m. Height-relative pruning and the sourced needle mass moved the crown higher. Shorter annual shoots improved the sparse young outline. Leader relaxation, upward turning laterals and wandering tips broke up the regular cone.

| Age | Height | Crown width | Crown base | Diameter at breast height |
| --- | ---: | ---: | ---: | ---: |
| 12 | 3.80 m | 2.08 m | 1.14 m | 5.0 cm |
| 76 | 15.41 m | 11.88 m | 6.38 m | 36.3 cm |

The three mature crown bases span 5.97–6.86 m. Mean median needle length is 45.15 mm and width 2.00 mm. The table uses [406 kg/m³ basic density](https://doi.org/10.1007/s00107-025-02348-3), [5.3 m²/kg within the reported mature specific leaf area range](https://doi.org/10.3390/f12040396) at the family carbon fraction, and [three years of needle retention](https://www.conifers.org/~conifers/pi/Pinus_sylvestris.php). Other physiology stays at family defaults.

## Verification

The #224 CPU raster sweep now measures each conifer's projected fine silhouette instead of assuming the spruce's area for both. At 200 m the pine shoot's expected green share against exposed twig is 87.6% standalone and 88.3% under the modelled forest selection. Those are single-shoot estimates. The hardware stills above show the actual renderer output.

Formatting, both guards, catalogue identity, value round trips, parameter references, capability checks, preset walks, forest geomorph endpoints, the distance sweep and the pine GLB round trip passed. The generated browser catalogue keeps ABI 9. The build and local ceilings passed with 1,058,242 of 1,338,000 bytes for telperion.wasm and 101,928 of 200,000 for presets.js. The PR growth comparison needs a PR base.

The dist suite built 27 cases, including mature pine at 58, 49 and 61 MiB for seeds 1, 7 and 42. Browser bindings including pine needle anatomy, Three.js motion and 26 Studio and preset tests passed. A separate pine build through telperion/three produced 17 meshes, 33,364 shoot instances and a moving wind update. Three.js uses a single bark colour. The two-tone views above come from the native renderer.

Seed 42 generation_digest, ci profile, base 132ce8f32 plus this table and registration

```json
{"fieldOnly":{"field":"949ecbad5f73540c","leaves":"669b18c6d2d9c95b","plan":"b3b29fb4a8ed364d"},"mesh":"12e05f35c2db3b32","pipeline":{"element":"f8b9d57976b2ae82","field":"949ecbad5f73540c","leaves":"668dc57eacbdfb4a","plan":"b3b29fb4a8ed364d","structure":"6c43491d15d06995","tree":"3ef71b5802433c15","wood":"87ca36a20dbcd2fe"},"preset":"scots-pine","seed":42}
```
