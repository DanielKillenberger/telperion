# Evergreen apex coverage on 18 Dec 2026

Independent visual review rejected the bare points on d5f176ef4. The [same crops in Hero and Forest](V1.jpg) show that commit on the left and the correction on the right. Rows are Hero then streamed Forest. Both uncovered ends remain visible. Their rounded profiles match the solved wood.

| Pixel in the 1024 px view | Tip and supporting node | Bare extension | Before radius | Corrected radius |
|---|---|---:|---:|---:|
| (516, 770) | 18838 on 18837 | 25.64 mm | 0.0462 mm | 0.5779 mm |
| (448, 832) | 18840 on 18839 | 22.70 mm | 0.0467 mm | 0.5842 mm |

Projected the solved nodes with the gallery camera. Node centres fell at (516.03, 770.17) and (448.27, 831.76). Both are one-internode shoots where the terminal bend consumes nearly half the internode. Checking for a fitted spray on the bearing span alone left the spikes unchanged. The corrected profile subtracts the bare chord beyond the last attachment. Full taper begins when a surviving peg reaches the final tenth, with a smooth transition over the previous tenth. Neither exposed end needs any taper. The end of a genuinely covered shoot still contracts to 8% at full strength.

The focused test evergreen_bare_ends_keep_their_solved_radius failed on the draft with 228 tapered ends lacking a spray. It passes at full, 10% and zero seasonal retention. The bent-tip test compares long bends with shortened bends on the same solved tree. Display prefix does not change the curve. A direct carried field still builds without an element. At zero tuft share no coverage pass runs. The active path pays for a second fit pass, which stops before constructing instances.

[Composite sprays](../evergreen-shoot-tips/SPRAYS.jpg) and [single blades](../evergreen-shoot-tips/BLADES.jpg) are the recaptured sheets. The 24 full-resolution RTX 3080 PNGs are in the original evidence directory under raw/full and raw/single. The vetoed set remains under raw/v1. The gallery test promoted the tree through add_tree_streaming, with the same camera for both renderers. Original Studio and basal-gradient evidence is in the [first report](../evergreen-shoot-tips/RESULT.md).

The five focused core tests and two evergreen integration tests passed. The final capture reproduced all 24 corrected PNG hashes. The eight neutral views also matched the earlier draft. The packaged Wasm is 1,314,327 B. Coverage costs 3,792 B over the first draft, leaving a net saving of 8,244 B against e33c4a721. Three.js remains 15,973 B.

Both guards, 35 focused core tests and nine catalogue identity tests passed. The original native and Wasm hash tables in the first report are the reference for the 12-preset check. The host deferred the full local gate to integration while five builders share the machine.
