# Leaf optics verification · 15 Dec 2026

All retained pictures follow the round-five SHIP of
`b351a9c45837998eddeadedd7bd7108160f11cea`. Only this summary, the
comparison sheets and the spec closure follow production. Review skipped
for that evidence-only commit per repository policy.

## R1 and R3 · Shader tests

The authored RGB weights multiply strength and exponential attenuation.
The baked depth owns vein relief. The GPU probes exercise both faces,
empty connectors, flowers, monotonic depth, disabled strength and withering.
The Naga include drift test passed. The WebGPU adapter keeps the broad
fraction separate from the intrinsic colour. The signed six-angle comparison
to the UE wrapped GGX reference distinguishes the responses, including
+0.1253 at 30°/0° and −0.3359 at 75°/75°. The adapters differ most at
grazing angles. Both overcast canopy tests and direct shadow tests passed.

## R2 · Atlas measurements

Atlas A and B still occupy 11,184,808 bytes per layer including mips.
Each of 11 levels uses 32 probe coordinates × eight packed channels
(coincident coordinates at coarse levels). Bias compares the unweighted
whole CPU atlas mean peak-channel transmission to level zero. These are
mean errors, not worst individual texels or a silhouette-weighted integral.
Initial peak bias was 0.363/255, below the 1.5/255 trigger. The initial
birch error of 1.625/255 prompted 32×32 coarse GPU integration. Arithmetic
depth stayed in place. Final level 10 values in byte units follow.

| Preset | Mean absolute CPU/GPU difference | Signed optical bias |
| --- | ---: | ---: |
| Japanese maple | 0.250 | −0.1656 |
| Oregon white oak | 0.375 | −0.5945 |
| Silver birch | 0.625 | −0.3809 |
| Norway spruce | 0.000 | −0.0119 |

All 44 comparisons passed. The largest mean error was 0.625/255.

## R4 · UE 5.9.0, offscreen Vulkan

The editor target built and the material graph was regenerated with
`scripts/ue-visual-qa.sh --recook-defaults`. Bark and foliage share
the 3.7 version marker. The masked prepass still samples only Atlas B.
The main graph leaves Opacity and Emissive unconnected. Native Lumen
receives no extra bounce in Subsurface Color. In the oak interior the
mean display gray rose from 0.309 to 0.320 with Lumen enabled.

All 14 live guards passed on the reviewed code. Oak whole/close medians
were 0.343/0.327 with 0.91%/1.87% green above 175. Maple medians were
0.233/0.277, orange clipping 0%, close dark fraction 1.3%. The blue-wash
fractions were 0.88% for close oak and 0.30% for grazing maple. Foliage
darkened 13.53% of oak ground. The 120-frame oak test measured 5.861 ms
per GPU frame on this machine.

**Substrate live check inconclusive.** UE 5.9
`Engine/Shaders/Private/Substrate/SubstrateLegacyConversion.ush:432–456`
maps legacy Two Sided Foliage to `SSS_TYPE_TWO_SIDED_WRAP`. The separate
run logged r.Substrate=1, then global shader compilation received SIGTERM
after about three minutes. The cause is unknown. No converted frame was
rendered. All UE images here use the default legacy path.

## R5 · Paired captures

See [front](front.jpg), [back](back.jpg), [leaf and crown](detail.jpg)
and [controls](controls.jpg). Originals are local in
`/tmp/telperion-gallery/engine-agnostic-leaf-translucency/`. See
[the capture instructions](../../../docs/unreal-qa.md).

All 55 PNGs were individually inspected. Earliest capture 22:52:12 CET,
after the production commit at 22:50:48 CET. Both browser scripts reported
a Vite hot-reload WebSocket error and exited nonzero after captures. The
HTTP modules loaded and the renderer reported live draws through the last
camera on the non-fallback hardware adapter.

Seed 42 at age 40 except maple at 20. The left whole trees use Chromium
WebGPU on the RTX 3080 (NVIDIA Ampere, non-fallback). The session browser
could not provide an adapter, so the headless Vulkan shell loaded Studio
and its public renderer. Studio includes its scale figure. Cameras use
the UE target and direction with a dolly for the browser's fixed FOV.
For exact 10 cm isolated blades, cluster, crown and darkness, the native
Studio wgpu renderer replayed the UE poses and FOV from cameras.txt.
This fixture supports a single blade and arbitrary FOV unavailable in the
browser interface. No claim of equal radiometry across display transforms.

On the backlit oak, mean gray in the six-pixel midrib strip at x=637,
y=258…457 was 0.475 in Studio and 0.389 in UE. Adjacent strips at
x=606 and 668 averaged 0.519 and 0.476 respectively. Both 1280×720
dark controls had RGB maximum 0. Measured with ImageMagick, alpha off,
Gray colorspace. The upper face shows a stronger Studio highlight.
The native macro shows a small dark stippled patch near the upper tip
that is absent in UE. Its cause is unverified. UE has a lighter sky and interior. Near clipping changes which cluster
leaves overlap. Backlit spruce is considerably darker in Studio, with
visible green in the front view. Maple retains red and amber edges.

The 8-tree streaming sweep used seeds 42…49, age 20, camera height 4 m
and 41 one-metre steps from 50 to 10 m. Chromium exercised addTreeStreaming,
wantedHeroes and submitted refinements. Native add_tree_streaming with
the same layout went from zero to four heroes. The largest consecutive
change in mean display luma of green/red pixels was 1.781/255 at 11→10 m
as framing tightened. No oscillating brightness jumps were apparent.
The mask includes some ground and the sweep measures aggregate change.

## Verification and inherited failures

Format, generation_limit_guard, compile_size, seven materials tests,
four atlas leaf tests, canopy, transmission, volumetric sky, conformance,
blade colour and detail checks passed. The package build, artifact
budgets, typecheck and 557 JS tests passed. Core lib, seven FFI tests
and 176 no-default core tests passed.

The full queued gate ran 1,308 tests with 1,300 passing, eight failures
and 65 skipped. Focused reruns passed the anatomy check and both overcast
tests after corrections. Five GPU assertions also fail on the requested
base 929bdacd7. The host confirmed the baseline and explicitly deferred
those fixtures. No assertion was relaxed. The full local gate remains red.

| Fixture | Observed |
| --- | --- |
| Felling, fallen log | 315 pixels against >400 |
| Fresh close view | 62,862 against >65,536 |
| Batched forest | 15 draws against ≤14 |
| Prefix crown coverage | ratio 1.406 |
| Thinning | 0.0571 against 0.0466 |

## Cross-family review

Main Codex implemented. Main Claude reviewed correctness, architecture and
security. Round 1 tightened angular comparison and documentation. S4 was
declined because stronger underside vein prominence is explicit scope.
Round 4 replaced an abrupt green reflectance correction with relative
chroma. Round 5 cleared the final production diff.

```text
Flow-Review: 1729f9c73c0a4e5e3c7c40d19ab423cbd3b6c8a3 NEEDS_WORK round=1 by=claude/claude-fable-5-2 family=other lenses=3/3 declined=S4
Flow-Review: 58c523af1f9231b0be59a6ad90d286bd14926a8c SHIP round=2 by=claude/claude-fable-5-2 family=other lenses=1/1 declined=-
Flow-Review: 8e8d2987854f007c4d27ddc6e7c0f65776b74034 SHIP round=3 by=claude/claude-fable-5-2 family=other lenses=1/1 declined=-
Flow-Review: 4d219d027d497f0e5a57e323936f0a0f4ba3d2ce NEEDS_WORK round=4 by=claude/claude-fable-5-2 family=other lenses=1/1 declined=-
Flow-Review: b351a9c45837998eddeadedd7bd7108160f11cea SHIP round=5 by=claude/claude-fable-5-2 family=other lenses=1/1 declined=-
```
