# Twig form on resolved curves

The CPU fixture on 19192a79b failed at “straight shaft” and “flat continuation cap” (raw/red.log). The parent end test in shoot_links marks a continuation whenever a child starts at or beyond the final station. It does not check whether the new axis covers that face. Preserve this distinction. A fine continuing run keeps its attachment ring, then closes with a dome extending 0.65 radius. A free bud closes on its original terminal seat.

The envelope 16u²(1−u)² and its derivative vanish at each station, the end of the contact patch and the start of the neck. A transported lateral offset of up to 19% of the smaller radius turns the local frame. A phase-modulated scar raises the radius by up to 10%. Two angular harmonics contribute 3.2% and 1.6%, with angular and longitudinal derivatives. The chord budget includes the envelope’s second derivative and the scar phase rate. The 40% shoulder returns to the ordinary sweep over 1.8 radii.

## Checks

The first candidate passed Tint but hit an uncached expression in naga's native SPIR-V writer on the argument pointing into a ring. Passing the local point and then assigning it to the ring fixed the failure. Review found a discontinuity between a tapered, curved shaft and the initially straight bud. The revised neck samples the same Hermite arc and multiplies the radius profile with a product-rule slope. It also preserves intervening fine stations and allows more room for acute sockets.

At 685a6e786 the RTX device test compared Hero and Forest bud meridians and checked contact and closure. The CPU/Hero curve comparison and five resolved shoot fixtures passed (raw/formtestlog3). Updated the classification of the new sweep intervals and numeric tolerances at d61353ef6. Both guards, the half-pixel reference twig and Dawn Tint on every shipped shader passed (raw/formguardlog). Piniburger gemini-4-neon returned SHIP after two rounds. Its remaining nit concerned culling padding on a cluster with a largest radius above 25 mm but a fine distal end.

## Reproduction

Use the retained age-eight terminal IDs and pose law from [GPU twig quality](../gpu-twig-quality-parity/RESULT.md). The reconstructed capture.rs draws seed 101 at 1024² in Hero bare, Hero leafed and Forest bare. Baseline frames and forest_grove rebuilt in an independent checkout at 19192a79b matched the frozen binaries byte for byte (raw/formpanlog). The moving variant offsets camera x by 10 mm per measured frame after warmup.

## Measured iterations

The first diagnostic ABBA block at d61353ef6 showed higher Hero surfacing times. Another checkout's nextest renderer ran concurrently despite the cooperating capture processes using the GPU lock. Excluded raw/abba1 in full. The follow-up at 9a8ae1f83 uses the same 24-word ring record grouped for loads and stores, pairs equal polygon edges without division and counts constant-side bud bands together. It also includes the mixed-girth culling margin and samples the drift and chord error directly. Piniburger gemini-4-neon returned SHIP on this revision in round three.

In the initial 72 matching images I saw the oak's exposed black disc turn into a rounded wood surface. The beech, oak, birch and Telperion profiles show a neck, a swell and a rounded end. The spruce shoot keeps its place among the needles. The willow socket shows the change to both hanging stubs. Flowers blocked the original leafed and Forest Telperion socket views and foliage obscured the willow tip. Supplemental side cameras and removing the separate flower organ from the bare Forest proof address those occlusions without altering the leafed trees.

## Matched images on 9a8ae1f83

Inspect [bare Hero](sheet-bare.jpg), [leafed Hero](sheet-leaf.jpg), [bare Forest](sheet-forestbare.jpg) and the [side angles](sheet-side.jpg). The three main sheets read beech, oak, birch, Telperion, Norway spruce and weeping willow from top to bottom. Each row has the socket before and after, then the tip before and after. The [bare](crop-bare.jpg), [leafed](crop-leaf.jpg) and [Forest](crop-forestbare.jpg) centre crops keep native pixels. The side pairs are Telperion then willow, in bare, leafed and Forest order. Originals are in raw/A-matched and raw/D-matched.

Inspected every frame via the full-frame comparison sheets and native centre details. All 84 PNGs are 1024 × 1024. Each Forest view had one Hero tree. Byte comparison with the first 72 images matched for all 68 unchanged camera/organ combinations. Only the four Telperion Forest images changed when the separate flower organ was hidden. The additional side view shows the wider Telperion shoulder clearly in both bare passes. A leaf still covers that socket in the leafed view, so it only proves occlusion. The leafed tip shows the bud. The willow side shows a rounded elbow with the existing angular fork still visible behind it. No new visible gap at the exposed leaf contacts. Foliage occludes some junctions and does not support a claim for every individual stalk.

The final focused checks passed on 9a8ae1f83 (raw/formchecksD), including the split-buffer test, CPU/Hero and Hero/Forest readbacks, the displaced midpoint test and both sub-second guards.

## Timing status

The initial probe of 9a8ae1f83 reduced Hero surfacing from 0.8394 to 0.5517 ms for the whole tree and 1.4874 to 0.8584 ms up close. The six moving Forest frame deltas ranged from −5.13% to +1.81%. These are diagnostic single samples against the first baseline and cannot settle the timing criterion. The second ABBA block (raw/abbaD) also overlapped other render tests. Baseline run A4 was flagged contended, with a p95 of 2.5 times its median. Rejected the block as a whole.
