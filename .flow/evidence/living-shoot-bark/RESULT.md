# Living shoot bark · 17 Dec 2026

At 08c645ca5, the matched Oregon white oak Forest tip had a closed end but a nearly uniform grey highlight. Both wood shaders passed a weak filtered atlas signal to the young path and left the strongest relief to mature wood. The independent 1 mm cylinder in shoot_colour measured a mean absolute green-channel step of 0.13/255 over five pixels on the axis at 20 mm. The new test failed on this build (raw/red.log). No species-specific lenticels or geometry variation in this fixture.

The original end closed at the leaf seat but its full diameter persisted until the last 0.85 radius. The CPU fixture failed to find a narrowed ring one radius before the seat. The new profile passed that fixture and the existing Forest readback. Its radius is r cos(a) (0.28 + 0.72 cos²(a)), where sin(a) spans the axial length. The two paths take the same derivative. The taper stays within three radii and 60% of the distance to the preceding ring. A shorter span shortens the bud.

The first cortex trial brought out fibres and pale flecks. On beech and willow I saw regular highlights and near-complete rings. The next pass bends streaks around weathered patches and breaks the rings by the same local variation. Fewer aligned glints, with roughness coupled to pigment. The first exploratory timing pair (raw/probe-*) was contended. Reject it in full.

## Checks on the revised skin

The new 1 mm cylinder measures **9.87/255**, up from 0.13/255. This is a spatial contrast measurement along the shaft, not a temporal score. The three older pigment checks also pass. The four CPU shoot tests, Forest device socket and narrowed bud, CPU/Hero agreement, exact leaf contact, half-pixel sweep, shader validation, generation-limit and compile-size guards passed (raw/try2.log).
