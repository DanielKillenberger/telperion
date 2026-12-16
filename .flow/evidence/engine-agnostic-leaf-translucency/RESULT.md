# Leaf optics verification · 16 Dec 2026

All retained pictures follow the round-eight SHIP of
`80b016c0381fd43f0142c5712b07b19632e63807`. Only this summary, the
comparison sheets and the spec closure follow production. Review skipped
for that evidence-only commit per repository policy.

## R1 and R3 · Shader tests

Both adapters logged oak RGB (0.24, 0.52, 0.07) at strength 0.55.
The values already arrive in linear space. Neither decoded green to
0.235. Nominal oak transmission peaked at 0.1493 before this change.
The original backlit Studio crop measured 150 luma, midrib 128 and
opaque 48. The operator wanted more visible light through the blade.

[The follow-up](../../specs/backlit-leaf-radiometry.md) assigns
brightness to strength. Tint controls channel ratios with a soft floor
near black and extra green absorption in red-dominant leaves. At nominal
depth the peak coefficients are oak 0.285, maple 0.375, birch 0.373 and
spruce 0.0018. These are RGB calibrations, not spectral measurements.
GPU probes cover zero strength, black tint, woody connectors, flowers,
monotonic depth and withering. Naga HLSL drift passed.

UE 5.9 `ShadingModels.ush:942–953` multiplies wrap by
`D_GGX(0.36,saturate(-V·L))`. In `BRDF.ush:158,312` both Lambert
and GGX include 1/π. WebGPU's unwrapped diffuse is incident × N·L ×
albedo. Thus one WebGPU incident unit corresponds to π irradiance units.
For the directional endpoint, WebGPU divided by π matches UE's analytic
wrap × GGX per irradiance within 0.00001 at all six GPU probe angles.
There is no π multiplier on UE Subsurface Color. WebGPU blends in the
authored broad share and accounts for the cuticle. UE uses its native
lobe and indirect light. The tests establish directional unit agreement,
not equal final radiance or calibrated lux across the two scenes.

## R2 · Atlas measurements

Atlas A and B still occupy 11,184,808 bytes per layer including mips.
Each of 11 levels uses 32 probe coordinates × eight packed channels
(coincident coordinates at coarse levels). Bias compares the unweighted
whole CPU atlas mean peak-channel transmission to level zero. These are
mean errors, not worst individual texels or a silhouette-weighted integral.
The new vein depth pushed maple to −1.5267/255 at mip 6, exceeding
the 1.5/255 trigger. The bakers now integrate exp(−depth), convert
the mean to effective depth with −ln(mean), then encode it in Atlas A
alpha. The GPU uses up to 32×32 strata. Level 10 in byte units follows.

| Preset | Mean absolute CPU/GPU difference | Signed optical bias |
| --- | ---: | ---: |
| Japanese maple | 0.375 | +0.0366 |
| Oregon white oak | 0.250 | +0.3058 |
| Silver birch | 0.750 | −0.3570 |
| Norway spruce | 0.000 | −0.0082 |

All 44 comparisons passed. Maximum mean error was 0.750/255.

## R4 · UE 5.9.0, offscreen Vulkan

The editor target built and the material graph was regenerated with
`scripts/ue-visual-qa.sh --recook-defaults`. Bark and foliage share
the 3.9 version marker. The masked prepass still samples only Atlas B.
The main graph leaves Opacity and Emissive unconnected. Native Lumen
receives no extra bounce in Subsurface Color. In the oak interior the
mean display gray rose from 0.379 to 0.386 with Lumen enabled.

All 14 live guards passed on the reviewed code. Oak whole/close medians
were 0.418/0.401 with 0.25%/0.48% green above 175. Maple medians were
0.231/0.277, orange clipping 0%, close dark fraction 1.3%. The blue-wash
fractions were 0.87% for close oak and 0.29% for grazing maple. Foliage
darkened 13.53% of oak ground. The 120-frame oak test measured 4.396 ms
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

All 111 PNGs were inspected. Every file postdates the SHIP receipt
(checkpoint 02:12:06 CET, production commit 02:10:06 CET). Both
browser runs used the actual Vite HTTP origin and finished with empty
console, request and page error lists. The earlier dev socket failure
came from intercepting navigation to serve the probe page.

Seed 42 at age 40 except maple at 20. The left whole trees use Chromium
WebGPU on the RTX 3080 (NVIDIA Ampere, non-fallback). The session browser
could not provide an adapter, so the headless Vulkan shell loaded Studio
and its public renderer. Studio includes its scale figure. Cameras use
the UE target and direction with a dolly for the browser's fixed FOV.
For exact 10 cm isolated blades, cluster, crown and darkness, the native
Studio wgpu renderer replayed the UE poses and FOV from cameras.txt.
This fixture supports a single blade and arbitrary FOV unavailable in the
browser interface. No claim of equal radiometry across display transforms.

### Visual follow-up measurements

`python3 scripts/check-leaf-optics.py "$gallery"` passed. The spruce crop
at (525,545), 65×20 pixels, includes dark wood as well as needles.
The dark fraction counts pixels with all three channels at most 10.

| Backlit spruce | RGB median | Dark fraction |
| --- | --- | ---: |
| Studio before | 1, 3, 1 | 68.1% |
| Chromium before | 1, 2, 1 | 67.4% |
| Studio after | 31, 47, 26 | 7.5% |
| Chromium after | 32, 47, 26 | 9.8% |
| UE 5.9 | 24, 41, 27 | 4.0% |

A second check measures median green for pixels with G > 1.25 × max(R,B)
in a central 640×450 crop at (320,135). Maple uses dominant red instead.
This compares visible foliage, with different masks across engines.

| View | Studio before | Studio after | Chromium | UE |
| --- | ---: | ---: | ---: | ---: |
| Oak back | 60 | 88 | 86 | 129 |
| Birch back | 78 | 117 | 115 | 145 |
| Oak interior | 32 | 76 | 76 | 97 |
| Maple back | 102 | 135 | 133 | 140 |

Needles now separate clearly and birch and oak show brighter tissue.
Whole-tree oak remains darker than UE. Near clipping changes which
cluster leaves overlap. At the tip (600,120, 80×85), both Studio faces
went from roughly 2% of pixels below gray 55 to zero. The receiver now
follows the uncurled shadow caster without widening the global bias.

The [red and blue controls](faces.jpg) show that both engines select
upper red and lower blue. Neither face sign needed inversion. With the
sun rotated 180° alongside the camera, median upper/lower green in the
230×230 centre was 130/137 in Studio and 152/163 in UE.
The front-lit tips remain clear, with no sub-55 spots in either engine.

### Macro proof

Compare [oak](oregon-white-oak.jpg), [maple](japanese-maple.jpg) and
[crown details](crowns.jpg). The A/B controls vary only strength. Sky-only
retains transmission and removes direct sun. The oak petiole does not
change between the lit A/B frames. The maple camera frames the terminal
blade of the same grown shoot in each engine. The other leaf is barely
visible at the bottom edge. Different shadow filters give softer overlap
on the Studio oak. Supporting wood now appears in both engines.

Measured median RGB and median Rec.709 display luma on 8-bit PNGs.
For oak the 34×56 tissue box begins at (675,305), the 6×56 rib at
(637,305) and the 6×28 petiole at (637,647). For maple use 16×33 at
(661,343) and 5×33 at (637,343). The last two rows are a sunlit and an
overlap-shadowed patch in the oak cluster, 20×15 at (627,210) and 26×20
at (577,321). They show the range in one view, not a radiometric test.

| Sample | Studio RGB / luma | UE 5.9 RGB / luma |
| --- | --- | --- |
| Oak lamina | 161,195,114 / 182 | 176,208,94 / 193 |
| Oak midrib | 107,141,72 / 129 | 102,130,54 / 119 |
| Oak petiole | 59,73,56 / 69 | 40,58,34 / 52 |
| Oak opaque | 35,52,41 / 48 | 26,43,31 / 38 |
| Oak sky-only | 37,70,40 / 61 | 84,128,59 / 114 |
| Maple lamina | 219,89,97 / 117 | 229,69,59 / 102 |
| Maple midrib | 188,78,80 / 101 | 187,60,51 / 86 |
| Maple opaque | 87,36,54 / 48 | 58,27,30 / 34 |
| Maple sky-only | 79,28,45 / 40 | 121,37,39 / 55 |
| Oak cluster sun | 168,200,127 / 188 | 194,227,119 / 212 |
| Oak cluster shade | 104,140,77 / 128 | 84,131,52 / 115 |

All six dark controls had exact RGB maximum zero. Maple is pinker in
Studio. The UE sky-only frame transmits more ambient light. Birch's
auxiliary multi-leaf control crops its top edge, so use the requested
cluster and interior views to judge its colour and overlap.

The 8-tree streaming sweep used seeds 42…49, age 20, camera height 4 m
and 41 one-metre steps from 50 to 10 m. Chromium exercised addTreeStreaming,
wantedHeroes and submitted refinements. Native add_tree_streaming with
the same layout went from zero to four heroes. The largest consecutive
change in mean display luma of green/red pixels was 0.852/255 at 12→11 m
as framing tightened. No oscillating brightness jumps were apparent.
The mask includes some ground and the sweep measures aggregate change.

## Macro wood and highlight follow-up

The [macro fix](../../specs/leaf-macro-wood-and-highlights.md) addresses
the Round 3 visual veto. With the original headless renderer a jump
from whole tree to oak cluster gave overrun 3 and zero wood triangles.
The previous camera had room for 126,495 tube indices and this close-up
requested 10,191,384 at full detail. The same near plane worked after
feedback. A still now redraws after an overrun if demand grew. The
browser applies completed camera feedback before settling. The original
and new headless and curve tests passed, including this camera jump.

Support counts use fixed windows from `scripts/check-leaf-optics.py`.
These dark pixels are a regression signal. Visual inspection confirms
the twigs cross the sky and join the petioles.

| Support window | Studio before → after | Chromium before → after | UE |
| --- | ---: | ---: | ---: |
| Oak cluster | 0 → 3,266 | 1,283 → 1,291 | 2,741 |
| Maple cluster | 0 → 1,204 | 0 → 623 | 1,239 |
| Birch interior | 0 → 5,969 | 0 → 6,054 | 5,061 |

For red pixels (R > 1.25 × max(G,B)) the previous UE maple cluster
contained 10,418 clipped samples. A live strength sweep gave zero at
strength zero, 2,168 at 90% and 38 at 80%. The UE adapter now scales
all three channels together by up to 22% at strong red dominance.
This reserves ACES headroom without changing the shared coefficient.
The final cluster measured 6 clipped pixels
out of 107,741 (0.006%). Studio and Chromium both had zero. The isolated
UE backlit maple had zero. Browser poses settled in 2–6 animation ticks.

## Verification and inherited failures

The follow-up passed cargo fmt, both guards, 29 focused renderer tests,
five shadow tests, four leaf atlas checks, seven material tests, the
renderer Wasm build, UE editor build and 14 live guards. No thresholds in
existing tests were relaxed. The isolated parity fixture now uses 0.85
strength as explained in the follow-up spec. The first review cycle also ran the full
package and workspace verification below.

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
chroma. Round 5 cleared the original production diff. Independent visual review
then vetoed the spruce darkness, tip shadow and unmatched lighting.
Round 6 cleared the [follow-up](../../specs/leaf-translucency-visual-parity.md)
including security. The remaining S6 observation concerns the broad
canopy approximation on an isolated blade. Exposure alone cannot tell
a blade outside a crown from one on its outer shell. A future comparison
could gate neighbouring bounce on an independent crown-presence signal.
The marker and face ordering checks use equal incident conditions.

Round 7 cleared the radiometry follow-up, including security. S7 notes
the short parameter descriptions omit the tint normalization described
in the README. Authors should adjust strength to dim the transmission.
Generated parameter descriptions remain unchanged.

Round 8 cleared wood feedback, highlight calibration and security.
S8 raised the possibility of a browser completing the submitted work
callback before a previously requested mapping. This was not seen in
the hardware browser runs. The hardware harness passed 12 presets,
dial, views and two each of timing and orbit sessions using the
installed Chromium headless shell. The optional five-minute soak was
not requested or run.


```text
Flow-Review: 1729f9c73c0a4e5e3c7c40d19ab423cbd3b6c8a3 NEEDS_WORK round=1 by=claude/claude-fable-5-2 family=other lenses=3/3 declined=S4
Flow-Review: 58c523af1f9231b0be59a6ad90d286bd14926a8c SHIP round=2 by=claude/claude-fable-5-2 family=other lenses=1/1 declined=-
Flow-Review: 8e8d2987854f007c4d27ddc6e7c0f65776b74034 SHIP round=3 by=claude/claude-fable-5-2 family=other lenses=1/1 declined=-
Flow-Review: 4d219d027d497f0e5a57e323936f0a0f4ba3d2ce NEEDS_WORK round=4 by=claude/claude-fable-5-2 family=other lenses=1/1 declined=-
Flow-Review: b351a9c45837998eddeadedd7bd7108160f11cea SHIP round=5 by=claude/claude-fable-5-2 family=other lenses=1/1 declined=-
Flow-Review: e7809423daaea4b244fd2bd4e899f52aa33e17b0 SHIP round=6 by=claude/claude-fable-5-2 family=other lenses=1/1 declined=-
Flow-Review: a2c4daf2b41597b119bc0a132edf23ba1fc05588 SHIP round=7 by=claude/claude-fable-5-2 family=other lenses=1/1 declined=-
Flow-Review: 80b016c0381fd43f0142c5712b07b19632e63807 SHIP round=8 by=claude/claude-fable-5-2 family=other lenses=1/1 declined=-
```
