# SmartImposter, read for what Telperion can take, 17 Nov 2026

Owner, 17 Nov 2026: "check this can we learn anything from here?" about
<https://github.com/SamG-Coder/SmartImposter> (MIT, created 17 Nov 2026).

**Read:** the README in full and `shaders/impostor.rint` in full. **Not read:** `main.rgen`,
`rt.glsl`, `bake.rgen`, `src/renderer.rs`, the tools, the images. Nothing was built or run. Its
numbers below are its README's claims, unverified.

## What it is

A Vulkan hardware ray tracer (`VK_KHR_ray_tracing_pipeline`, no rasteriser) for a forest of 81,303
trees that are 4 Quixel Black Alder meshes instanced. Under 50 m a tree is its mesh. Past 50 m it
is one box in the acceleration structure, and an intersection shader marches a baked atlas of the
tree (12 x 12 or 14 x 14 views on the upper hemisphere, each with colour, normal, depth, coverage
and a fitted sky visibility). Claimed: 7.2 ms a frame at 1080p against 40.7 ms with all meshes, on
an RTX 5080; 7.4 GB of atlases for the 4 trees.

## Why the technique does not transfer

- **It answers a question Telperion is not stuck on.** It makes a built tree cheap to draw far
  away. The candidate's open cost is growing the tree (fn-351 log, 15 Nov 13:57 and 16 Nov 15:38;
  `ROUTES-LEDGER.md`). An atlas is baked from the full tree, so each individual would be grown in
  full first.
- **Every tree an individual (owner, 14 Nov).** It has 4 trees. Its atlases are 1.84 GB a tree
  [arithmetic: 7.4 GB / 4], 0.45 GB of that the far tier [arithmetic: (12 x 384)^2 texels x 16
  bytes x 4/3 for mips].
- **The far draw is "the near draw minus what the eye cannot resolve" (owner, 18 Sep; fn-176).**
  A whole-tree atlas is the impostor `FOREST-ROUTE.md` section 6 lists as crossing fn-176's
  boundary, a point "never ruled in the owner's words".
- **Platform.** It needs the hardware ray tracing pipeline, which WebGPU does not expose
  [from memory, not checked against the current spec]. It has no wind and no growth.

## What is worth taking (recommendations, none approved, none built)

1. **Its calibration of far against near.** It renders one view both ways and compares tree-pixel
   statistics (sunlit fraction 56.9 against 56.4, brightness within about 7 %), and plots tree
   brightness against camera distance across the swap. Telperion's far-draw runs measured crown
   pixels and outline (fn-351 log, 15 Nov, runs eight and nine) and the host then judged
   "coarser, darker" by eye. Mean crown brightness and sunlit share against distance would put a
   number on "darker" for the leaf fade (fn-246) and name the distance at which it steps.
2. **One random number shared by both sides of a swap.** In its bands the mesh and the atlas read
   the same per-pixel, per-tree random value, so exactly one of them answers each ray and nothing
   is drawn twice or left out. If a twig built from its key ever has to fade in beside its
   thinned stand-in (the pop the 15 Nov entry lists as unknown), this is the form. It leans on
   temporal accumulation to hide the grain, and its README admits grain in fast motion; whether
   Telperion's renderer accumulates over frames was not read.
3. **A bias it found and fixed.** Testing stochastic coverage at every march step made crowns
   denser and shadows solid, because a ray got many chances to be blocked; it now decides once
   per crossing, and once per 1.2 m of crown depth for shadow rays. Any Telperion code that
   thins leaf or wood by a random test should make that test once per leaf, never once per
   sample. Whether any does otherwise was not checked.
4. **A compact form for directional shade.** Per texel it stores sky visibility as a linear
   function of direction, `V(L) = a + b.L`, fitted from 12 rays. `FAR-LEVEL-DESIGN.md` section 5
   wants a neighbour's shade as "a few numbers"; this is one candidate form [interpretation].

## Verdict

Nothing here moves the 0.2.0 bar (the site's per-tree time) or the forest route. Item 1 is the
only one cheap enough to use now, and only when the far draw is next measured.
