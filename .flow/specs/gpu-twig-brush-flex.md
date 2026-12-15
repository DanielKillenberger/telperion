---
id: gpu-twig-brush-flex
title: GPU Twig Brush-Flex & Secondary Inertia Whip
after: [studio-limb-contact-poke]
---

## Goal

Brushing a tree in Studio bends its boughs and nothing finer. Daniel, 14 Dec 2026: "Also i'm noticing that brushing branches only does that. Twigs are completely stiff is that right?" It is right: the solver simulates at most 384 limbs, and every finer run, with the leaves on it, rides its nearest simulated ancestor rigidly.

Make that fine wood answer a brush and its own limb's motion, on the GPU, at the cost of the limbs alone. Daniel approved two mechanisms: an 8-slot damped contact-impulse ring with an arc-length-preserving cantilever bend for unsimulated twigs and foliage, and a secondary whip driven by the parent limb's angular velocity.

Evidence: [RESULT.md](../evidence/gpu-twig-brush-flex/RESULT.md).

## Acceptance Criteria

- **R1 core solver.** `WindSolver` owns a `TwigContactRing` of eight `TwigImpulseSlot`s and one lag oscillator per limb.
  - A contact that overlaps the tree's bounds presses a slot even when it overlaps no limb capsule. Released, the slot rings on as a damped spring and frees itself, all zero.
  - Each limb's twigs lag its frame: a damped second-order oscillator driven by the change in the limb frame's angular velocity, in `TwigPose::whip`.
  - A step allocates nothing and costs O(limbs). Two runs of one input are equal.
  - A tree nothing moves adds exactly zero: `WindSolver::deform` equals `LimbPose::deform` bit for bit and the whips are zero.
  - `[inferred]` A brush's row of overlapping collinear spheres is one stroke and takes one slot; a row that turns back on itself is two; a drag leaves earlier strokes ringing; a ninth simultaneous stroke is not held, a stroke still pressing keeps its slot whatever order the strokes arrive in, and a new one has a slot another let go of in the same step.
  - `[inferred]` `settled()` is false while any slot rings, so a caller that stops stepping on it never freezes a bent twig.
  - `[inferred]` Every whip and every slot the solver holds stays finite for any positive step and any contact `Contact::new` accepts: a limb's turn is timed over at least a microsecond, and a stroke whose ends or span single precision cannot square, 10^19 m from the tree and more, presses no twig. Nearer than that a brush presses at the kernel's weight.
- **R2 shaders.** `eval_limb` in `wind.wgsl` adds the twig flex, so wood, foliage, flowers, the collider overlay and both sun passes move together with no edit to `wood.wgsl`, `foliage.wgsl`, `forest_wood.wgsl` or `forest_foliage.wgsl`.
  - The eight slots ride the frame's uniform block and the sun's light block; each limb's whip, core and reach ride the limb storage buffer beside its unchanged 80-byte `LimbPose`.
  - Wood within a limb's own surface about its chord, its buttress and lobes included, takes the limb's pose alone. So does the root wood that rides a trunk: it is held by the ground.
  - Studio's brush drives the ring through the existing `set_contacts` path with no TypeScript change.
  - `[inferred]` On a device, `eval_limb` draws every curve point and leaf seat within 0.2 mm of `WindSolver::deform`, held, ringing and in wind.
  - `[inferred]` A brush that reaches twigs and no limb changes both the picture and the sun's map, and both return exactly.
- **R3 C API.** Additive and backwards compatible: `telperion_wind_twig_poses`, `telperion_wind_twig_slots`, `telperion_wind_deform_twig_point`, `TelperionTwigPose`, `TelperionTwigImpulseSlot`, `TELPERION_TWIG_SLOTS`. `TelperionLimbPose` and `telperion_wind_deform_point` are unchanged. The C++ harness brushes an age-40 oak and reads it back to exact rest.
- **R4 proof.**
  - Unit tests on a grown oak: dormant is exact zero; a brushed twig tip moves more than 10 cm with no limb bent; twigs more than 2 m away move less than 1 mm; a struck bough's twigs lag, overshoot and settle; a leaf drawn by its own limb lands within 0.5 mm of where its twig's limb draws the same seat; every drawn vertex of the trunk and the roots, and of a fluted stem, stands exactly where the limb's pose puts it under a brush in a gale; everything returns to exact rest.
  - `[inferred]` Length: a twig's lever, drawn in sixteen pieces from its foot, keeps its length within 0.5 %. Real sub-twig segments that stand across lever lines are measured and reported, not held to 0.5 % (Decision Context, Open Questions).
  - Four RTX 3080 frames, Bare and Whole, in `/tmp/telperion-gallery/gpu-twig-brush-flex/`: rest, peak deflection, rebound whip, settled; every frame inspected.
  - GPU frame-time overhead measured against the base, target at most +0.10 ms.

## Boundaries

- No new vertex attribute and no change to wood or foliage shaders, material crates, presets or growth.
- `LimbPose`, its C mirror and the Wasm `TreeMotion` keep their 80 bytes.
- **Three.js and the Wasm motion.** Their 20-float poses carry no twig state, so `telperion/three` and `deformPoint` draw the limb cantilever alone, as before. `packages/three/bend.ts` says its GLSL is `eval_limb` statement for statement; it is now `eval_limb` without the twig flex, and the file is outside this spec's paths.
- **Forest.** A forest's passes share one uniform block across trees, so they carry no tree's impulse slots. Forest heroes get the whip through the limb pool and no brush flex.
- **Unreal.** The material graph that reads `LimbPoseTex` and its row count live in `TelperionDefaultMaterials`, which this spec may not touch. The C API and harness are ready; wiring the texture rows and the material is a follow-up, with its own live UE5 check.
- The 384-limb selection and the limb contact response are unchanged.

## Decision Context

**A twig is a lever from its limb's chord.** A shader knows a twig only as a point with a limb id. Its foot is the nearest point of the limb's chord, clamped to the limb's length and moved out to the limb's own wood (`TwigPose::core`); the twig is the straight line from there. A contact weighs on that whole line, out to the limb's `reach`, so a twig brushed at its tip bends from its foot.

**Cantilever, not hinge.** The first build turned each lever rigidly about its foot. Close frames showed a twig pivoting like a stick with a kink at its base. The lever now turns evenly over the inner half of the limb's reach, a circular arc that leaves the limb tangent to its rest direction, and runs straight beyond. The arc keeps the lever's length exactly; the tip moves about 70 % as far as the rigid turn did (17.0 cm against 24.4 cm in the frame sequence).

**Kernel.** A slot weighs `(1 - d²/r²)²` on a lever at distance `d` from its axis. The limb contact's `(1 - d/r)²` is steepest at the centre, which sheared forks off the twig under the brush's middle. The new one is level there and needs no square root.

**Length, as measured.** No field of a point and its limb's chord keeps every real sub-twig rigid: two neighbours on one sub-twig can stand on different lever lines. On the oak at age 20, with a 0.35 m sphere moving a twig tip 19 cm, the touched runs' segments change length by 1.7 % on average and 5.8 % at most. The lever itself keeps its length within 0.5 %, which is the reading of the length criterion this spec asserts. An exact rigid sub-twig needs the pivot of its own subtree per vertex, a new attribute the boundary forbids.

**Roots and a limb's own surface.** Review found both. Roots ride the trunk's limb and stand far from its chord, so the lever rule read them as twigs: 0.7 mm of drift below ground in a gale, against the rooted-oak test's zero. `TwigPose::root` is how far along the chord a limb's root wood stands; wood at or before it takes no flex, and the flex comes in over one core's width past it. And `core` was measured from ring radii, while a ring is drawn wider by its lobes and a trunk's buttress: on a straight fluted stem the crests flexed 0.19 mm. `core` now uses the widest the wood can be drawn, every rib's whole amplitude below its rise and the full lobe depth.

**A calm step.** `advance` at zero strength with nothing touching returns before it integrates, as it did before this spec, so a C caller that drops the wind to zero keeps its limbs' last pose until `telperion_wind_reset`; the renderer, the forest and the Wasm motion call `calm()`. The twigs do not share that: the same step puts every whip at zero, so wind off and nothing touching is no twig displacement for any caller (review round 2). `WindSolver::deform` answers for every row of `poses`, row 0 of an unrigged tree included, because that identity row is what its wood is drawn by.

**Leaves and their twigs.** The lazy leaf-to-limb map sampled twig tips only and took the first cell hit: 167 of 1,350 oak leaves were mapped to another limb than the wood they sit on, and would have torn off a flexing twig. It now samples every point of every run and searches exactly: 2 of 1,350. On Laurelin (176k placements) the map costs 43 ms against 17 ms, inside its unchanged 80 ms budget.

**Data path.** A per-limb `TwigPose` (32 bytes: whip, core, reach, root) beside each pose, interleaved on the device as a 112-byte limb record. The slots are per tree, so they ride per-frame blocks instead of the limb buffer.

**Constants.** Twig frequency 16 rad/s scaled by the tree's stiffness, damping ratio 0.22; whip frequency 1.8 times its limb's, clamped to 30 % to 100 % of a twig's own; a push saturates at 0.45 rad, a whip at 0.35 rad, their sum at 0.6 rad. Fitted by eye on the oak; not preset rows.

**Outside the brief's file list.** `crates/telperion-render/src/lib.rs` changed by seven lines: `WindGpu::upload` takes the solver, and the frame hands the slots to the scene and the sun. `crates/telperion-render/src/shadow.rs` packs the slots after the sun's 48 floats in the light block `shadow.wgsl` reads. Nothing else could wire them. `docs/generation-limits-inventory.json` gained the twig's constants and the limb map's new search, and lost four sites the old map had: `generation_limit_guard` fails without it.

**A brush at the edge of single precision.** The slots and the shaders work in `f32` in the tree's frame, as the limb poses do, and a contact `Contact::new` accepts can lie 10^19 m off with a radius larger still. The ring holds a stroke exactly when `f32` can square its ends and its span, which is what the kernel does with them, and the weight divides by the radius twice instead of by its square, so a brush nearer than that presses at the kernel's weight whatever its radius. The cut is the arithmetic's own overflow, not an authored distance; `Contact::new` is unchanged and the limbs' contact path, in `f64`, still answers such a brush. A first guard cut off at a quarter of that range and was replaced in review.

**Sun's first map.** Found while testing, on the base too: the sun's first map of a tree is drawn from its own wood and every later one from the camera's (`sun::wind_only_change`, fn-258), so a rest picture after any motion differs from the one before it (681 of 76,800 pixels at 320×240, with plain wind and no contact). The exact-return test therefore compares warm with warm.

## Open Questions

- **Is 1.7 % mean, 5.8 % worst, segment stretch acceptable for cross-standing sub-twigs?** *(owner: Daniel)* Closing it needs a per-vertex subtree pivot, which means a wood vertex attribute and edits to the four shaders this spec left alone.
- **Should a forest hero answer a brush?** *(owner: Daniel)* It needs per-tree slots in the forest's limb pool or instance data.
- **Unreal twig rows.** *(owner: host)* `LimbPoseTex` from 5 to 7 rows and the WPO graph in `TelperionDefaultMaterials`, with a live UE5 screenshot check.
