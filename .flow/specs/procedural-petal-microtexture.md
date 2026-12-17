---
id: procedural-petal-microtexture
title: Procedural petal microtexture
after: [petal-tip-notch-morphology]
---

## Goal

Give blossoms fine radiating veins, soft changes in colour and velvety highlights while keeping each tree's authored bloom and glow recognizable.

## Acceptance Criteria

- **R1** Share deterministic petal math through telperion-materials, Hero and promoted Forest organs, and regenerate the UE5 HLSL header. Use existing organ coordinates and seeds. Add no parameters, textures, draws or wire changes.
- **R2** Filter fan veins, striations and epidermal detail by pixel footprint to their mean without visible shimmer. Couple relief, pigment and transmission. Soften the eye into a warm throat and luminous margin, vary florets and petals, preserve emission, stalks, clay and leaf shading.
- **R3** Compare generated wood, foliage and organs across the complete catalogue and pixels on ten dormant scenes including oak and beech. Require byte identity. Measure idle RTX 3080 ABBA median changes of ≤0% dormant and target ≤2% in bloom.
- **R4** Keep matched 1024² RTX PNGs for macro, middle, whole, backlit and Forest promotion views of Yoshino, violet Jacaranda, coral Poinciana, blush Magnolia, Telperion and Laurelin for independent visual review. Record [results](../evidence/procedural-petal-microtexture/RESULT.md).

## Boundaries

Shading only. Leave growth, seed diversity, geometry, catalogue and fruit unchanged.

## Decision Context

The flower branch in foliage.wgsl replaces both atlas reads with neutral channels. Forest hero_pool.rs submits organs through Foliage. The existing HLSL generator translates material_math.wgsl. The shipped catalogue has twelve entries, three with explicit flowering rows.

The host approved checking all twelve meshes and using the nine non-flowering presets plus Yoshino with its flowering override removed as the ten dormant scenes. Unreal receives the generated header only. No plugin consumer changes.

On 17 Dec Daniel asked for clearly visible flowering improvements on shipped trees as well as the fixtures. Judge the depth, colour and texture of open blossoms by eye. Only the dormant views and generated meshes need to match the baseline.

The first six promoted Forest comparisons stayed byte-identical with leaf-coloured flowers. The host approved sending only the organ target to the shared uniform writer. The streamed Forest regression changes bloom red on the same mesh and checks the promoted pixels respond.

## Friction

The first proof bundle waited 55 minutes for the required 8 GB slot alongside other workers. A reference lifetime error in the capture helper then required a second admission (8 minutes). Grouping subsequent captures with tests reduced repeat waits. A fair queue would help future concurrent work. Local scheduling remains outside the repository.
