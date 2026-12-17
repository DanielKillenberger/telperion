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

The next two preflights also stopped before taking any frame samples. The three attempts recorded 178, 418 and 377 utilization readings respectively. See raw/abba{1,2,3}/idle and raw/waiting.md. For the resumed run the host allowed light desktop background work. The runner took the exclusive /tmp/telperion-gpu.lock. A competing GPU test or renderer, a contended Hero timing or a Forest p95 over twice its p50 invalidates the entire block.

After five consecutive readings at or below 25% with no competing renderer, raw/abba4 started. A headless job reached 77% SM at 22:13:53 CET. Rejected this block. The same preflight passed with five zeros for raw/abba5, then fruit_study took 11% SM concurrently with Hero and 91% a second later. Rejected the block and increased preflight to 20 consecutive readings, checking explicitly for fruit_study between samples. In raw/abba6, chrome-headless recorded five active samples during Forest, peaking at 25% SM concurrent with the benchmark. The stationary oak p95 reached 1.65 times its p50 in the last candidate run. Stopped and discarded the full block, including Hero. None of these measurements enter the results. See raw/bench4.log and raw/abba{4,5,6}/pmon.

## Final RTX block

**14 of 14 views met the frame target.** All 14 median p95 values fell as well. The closest result was stationary wide at 1.036 to 1.029 ms. The five-run ranges overlap, so this establishes no speed advantage for that view. Hero close spent an additional 0.0399 ms on draw but saved 0.3261 ms on surfacing. Moving wide surfacing took 0.231 ms instead of 0.440 ms.

A is unmodified eaac34859. The A executables match the three original abba17 SHA-256 hashes. B is the production code at 89c950c96, unchanged at reviewed HEAD 12e8bfc9e. Separate ci builds on an RTX 3080, Vulkan driver 620.85.02, 1920×1080, telperion-heavy 8 --threads 2. Ran ABBA ABBA AB separately for frames (Oregon white oak, seed 11, age 40), forest_grove and the same moving eight-tree grove. Kept all five runs per revision in each view.

17 Dec 2026 CET, 22:19:31.934 to 22:22:50.023. The 20 readings before the run were 14 at 0%, 6 at 2%. Across 199 one-second GPU readings including idle and startup, minimum/median/maximum utilization was 0/1/100%, used memory 3254/3753/4321 MiB, SM clock 210/1935/1980 MHz, temperature 44.56/56/64.72 °C and power 35.42/137.57/346.02 W.

No other test or renderer recorded SM activity. Of 26 active desktop distractio readings, 24 coincided with a benchmark and peaked at 13%. Its peak of 46% fell between GPU samples from the benchmark. Both active renderD128 readings were 2%. The maximum p95/p50 across all 120 Forest records was 1.09842. See raw/bench7.log and raw/abba7/{head,sha256,idle,preflight-pmon,gpu,pmon,checks,summary.md} alongside every run output.

All Hero timings had 120 measured frames, 4× MSAA, unit wood scale, shadow casters and zero camera or sun overrun. Forest tier, draw and leaf counts matched across all ten runs per view. Each moving sample included nonzero surfacing. Medians for Hero allocated memory were 484.2/489.0 MiB (A/B) with 768 MiB reserved on both, and median peak process RSS was 531/591 MB. Forest reported 262.34/262.64 MB stationary and 262.34/260.77 MB moving for the same 314,850 leaves.

Each frame column shows the median GPU p50 in ms and its five-run range. The remaining times are medians in ms for A/B. Draw means Hero draw or Forest vegetation. Deltas use the frame median of each build.

|View|A ms [range]|B ms [range]|Δ %|p95 A/B|Draw A/B|Select A/B|Shadow A/B|Surface A/B|
|---|---|---|---:|---|---|---|---|---|
|Hero whole|2.5585 [2.5574–2.5779]|2.4133 [2.4084–2.4141]|-5.675|2.5746/2.4284|1.5626/1.5677|0.0100/0.0097|0.0000/0.0000|0.9871/0.8335|
|Hero close|3.9836 [3.9808–4.0077]|3.6982 [3.6969–3.7020]|-7.164|3.9900/3.7061|2.1709/2.2108|0.0105/0.0105|0.0000/0.0000|1.8022/1.4761|
|Still establishing-tiered|2.8360 [2.8310–2.8380]|2.7540 [2.7530–2.7560]|-2.891|2.8530/2.7670|2.8330/2.7510|0.0000/0.0000|0.0020/0.0030|0.0000/0.0000|
|Still establishing-tiered-wind|3.1640 [3.1570–3.1720]|3.0370 [3.0350–3.0550]|-4.014|3.1810/3.0490|2.9660/2.8650|0.0000/0.0000|0.1910/0.1730|0.0000/0.0000|
|Still wide-tiered|1.0360 [1.0310–1.0380]|1.0290 [1.0260–1.0330]|-0.676|1.0420/1.0330|1.0330/1.0260|0.0000/0.0000|0.0030/0.0030|0.0000/0.0000|
|Still close-hero-oak|2.8700 [2.8560–2.8760]|2.7360 [2.7220–2.7400]|-4.669|2.8850/2.7450|2.8670/2.7330|0.0000/0.0000|0.0020/0.0030|0.0000/0.0000|
|Still close-hero-birch|4.0620 [4.0260–4.0820]|3.8880 [3.8660–3.8970]|-4.284|4.0970/3.9050|4.0590/3.8860|0.0000/0.0000|0.0030/0.0020|0.0000/0.0000|
|Still close-hero-spruce|7.2810 [7.2610–7.2900]|7.0500 [7.0260–7.0500]|-3.173|7.3460/7.0950|7.2780/7.0470|0.0000/0.0000|0.0020/0.0020|0.0000/0.0000|
|Moving establishing-tiered|3.6040 [3.6030–3.6140]|3.2660 [3.2580–3.2740]|-9.378|3.7950/3.4410|2.8250/2.7450|0.0960/0.0960|0.0030/0.0030|0.6760/0.4170|
|Moving establishing-tiered-wind|3.9190 [3.9140–3.9300]|3.5440 [3.5440–3.5470]|-9.569|3.9420/3.5680|2.9570/2.8570|0.0960/0.0960|0.1900/0.1730|0.6760/0.4170|
|Moving wide-tiered|1.6630 [1.6460–1.6760]|1.4310 [1.4260–1.4330]|-13.951|1.6810/1.4460|1.0210/1.0180|0.1050/0.1060|0.1040/0.0830|0.4400/0.2310|
|Moving close-hero-oak|3.5230 [3.5210–3.5480]|3.1920 [3.1760–3.2080]|-9.395|3.5910/3.2320|2.8140/2.6960|0.0830/0.0840|0.2050/0.1830|0.4230/0.2290|
|Moving close-hero-birch|5.0230 [5.0140–5.0580]|4.6250 [4.5930–4.6390]|-7.924|5.0850/4.6640|4.0290/3.8590|0.0880/0.0890|0.2490/0.2310|0.6470/0.4340|
|Moving close-hero-spruce|7.9090 [7.8780–8.0070]|7.5780 [7.5710–7.6150]|-4.185|8.1550/7.8310|7.4350/7.1980|0.0620/0.0630|0.0030/0.0030|0.3790/0.2930|


### Startup and build cost

The medians above measure steady GPU frames. The median time from Renderer::new to the first fenced Hero frame, including shader compilation, was **334.8 ms for A and 10,349.0 ms for B**. All five candidate processes showed the long delay. The second build in the same process took 88.4/111.7 ms. These are separate wall-clock costs and the initial launch difference is material. The default driver cache was in use on this shared workstation. The frame test does not establish why startup differed. Median grove build and upload were 1.36/1.36 seconds stationary and 1.39/1.35 seconds moving.

## Independent checks

The host reported SHIP from Piniburger gemini-4-neon on the delta to 12e8bfc9e, with zero blocking or should-fix findings. Independent Astra 6.3 visual QA passed all 96 full-resolution PNGs at that revision. [CI on 12e8bfc9e](https://github.com/DanielKillenberger/telperion/actions/runs/50151891586) passed with six fresh jobs and eight matching receipts.
