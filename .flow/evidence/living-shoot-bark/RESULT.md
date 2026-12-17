# Living shoot bark · 17 Dec 2026

At 08c645ca5, the matched Oregon white oak Forest tip had a closed end but a nearly uniform grey highlight. Both wood shaders passed a weak filtered atlas signal to the young path and left the strongest relief to mature wood. The independent 1 mm cylinder in shoot_colour measured a mean absolute green-channel step of 0.13/255 over five pixels on the axis at 20 mm. The new test failed on this build (raw/red.log). No species-specific lenticels or geometry variation in this fixture.

The original end closed at the leaf seat but its full diameter persisted until the last 0.85 radius. The CPU fixture failed to find a narrowed ring one radius before the seat. The new profile passed that fixture and the existing Forest readback. Its radius is r cos(a) (0.28 + 0.72 cos²(a)), where sin(a) spans the axial length. The two paths take the same derivative. The taper stays within three radii and 60% of the distance to the preceding ring. A shorter span shortens the bud.

The first cortex trial brought out fibres and pale flecks. On beech and willow I saw regular highlights and near-complete rings. The next pass bends streaks around weathered patches and breaks the rings by the same local variation. Fewer aligned glints, with roughness coupled to pigment. The first exploratory timing pair (raw/probe-*) was contended. Reject it in full.

## Checks on the revised skin

The new 1 mm cylinder measures **9.87/255**, up from 0.13/255. This is a spatial contrast measurement along the shaft, not a temporal score. The three older pigment checks also pass. The four CPU shoot tests, Forest device socket and narrowed bud, CPU/Hero agreement, exact leaf contact, half-pixel sweep, shader validation, generation-limit and compile-size guards passed (raw/try2.log).

Standalone and eight-streamed-shoot continuity both passed. This follow-up reran affected checks on the RTX. The [full gate and its base comparison](../gpu-twig-quality-parity/RESULT.md#local-gate-and-reproduction) belong to the original draft.

## Matched views

Start with the central crops of the [Forest tips](native-tip-forestbare.jpg) and [Hero sockets](native-socket-bare.jpg). Left is the previous draft. Right is the revised skin and bud. The two sheets retain the original pixel scale.

[Hero bare](sheet-bare.jpg) · [Forest bare](sheet-forestbare.jpg) · [Hero leafed](sheet-leaf.jpg) · [Forest leafed](sheet-forest.jpg)

Columns show socket before and after, then tip before and after. The rows are European beech, Oregon white oak, silver birch, Telperion, Norway spruce and weeping willow. A is the prior draft 08c645ca5 and B is 89c950c96. The same 12 cameras at seed 101, age eight, produced 48 1024² PNGs each in raw/{A1024,B1024}/{preset}-{socket,tip}-{bare,leaf,forestbare,forest}.png. The large sheets are raw/full-{bare,forestbare,leaf,forest}.png. All 24 Hero records per build had scale one and zero overrun. Both builds reported a promoted tree in all 12 leafed Forest views. See raw/{A,B}.log and raw/verify-captures.py. The first-pass [base captures](../gpu-twig-quality-parity/RESULT.md#paired-images) are still available against eaac34859.

At native size the oak has warm, irregular cork flecks across its fibres and tapers into the same terminal point. On beech and Telperion the dark highlight breaks up and the end turns to a narrow bud. The willow socket now carries mottling across the golden stems. Birch and spruce show the taper clearly at the central tip. Thin twigs against the sky still read as lines when reduced to a contact sheet. The Telperion socket is covered in the leafed views, as is the willow tip. The bare shots show these targets. The unchanged overlapping stems around oak's tip remain visible.

## Motion and live checks

Birch seed 203 and oak seed 407, 12 small camera steps on the socket and nearly end-on views in Hero and Forest. All eight RGBA returns matched the start exactly. The largest single-step mean absolute RGB change in the central 192² was 1.3014/255, compared with 1.3143/255 on eaac34859. These paths do not establish a universal absence of shimmer. See raw/motionB.log and the original raw/motionA.log.

The MergeFoundry browser lacked a WebGPU adapter in the original check. Rebuilt render Wasm and repeated the same headless Chromium script on the NVIDIA RTX 3080 with Vulkan 1.4.357, no adapter fallback. Studio reported 66,616 foliage instances. The first readback caught the scale figure, then orbit and zoom showed the beech canopy. The wide grove had no Hero trees. The two promotions to the close view had two Hero trees and identical canvases (SHA-256 prefix ffe9645d57ce). With wind off, the canvas after releasing camera control and 60 frames later also matched (2523caf1e49a). No errors or failed requests in raw/live.log.

The [first CI run](https://github.com/DanielKillenberger/telperion/actions/runs/50149932636) caught four failures in the standalone bark plate probe. That probe assembles pieces of the shader by hand. It lacked the young wood functions in lenticel.wgsl. Added the same include as both production shaders in a3456b805. All four plate tests passed locally, with one existing diagnostic ignored (raw/focus.log).

For the 360×180 native-scale comparisons of the central shoot, see raw/native-{socket,tip}-{bare,forestbare}.jpg. The original images and the 1024² panels in each large comparison sheet are PNGs. The new 08c645ca5 captures matched 44 of 48 prior draft PNGs byte for byte. ImageMagick reported normalized differences below 1.1 × 10⁻⁷ on the other four Hero frames (birch bare tip, willow bare tip and both willow sockets, raw/late.log).

[CI on a3456b805](https://github.com/DanielKillenberger/telperion/actions/runs/50150852010) finished green. Eight successful jobs ran. Four core partitions, core without geometry and Wasm reused their passing results from the same inputs on 89c950c96.

## Timing

The exploratory pairs were both contended, including a stationary wide p95 of 3.264 ms. Neither is a formal result. The first formal preflight ended without measuring because the desktop stayed busy. Compare eaac34859 against the new production code from 89c950c96. The later plate probe change affects tests only.
