# Friction

- 26 Dec 2026: survey of 40 species. The first draw jobs grew their trees and then waited for the card while holding up to 24 GB, so I cancelled them and ran fewer, smaller ones. Minutes not measured. A way to hold the card only for the drawing part of a job would have removed it.
- 26 Dec 2026: stored library families are refused as they are (`/canopy/divergence` is retired) and need `library/hydrate.ts` first. The refusal could name that step.
- 26 Dec 2026: a timing run of the 1,024-tree forest and a small test both waited over 10 minutes for the desk's memory and the card's, taken by other checkouts' gates and builds.

## 26 Dec 2026, timing the 1,000-tree forest for F1

Each timed run grows its 1,024 trees again (5 to 6 minutes) and then waits up to 15 minutes in the queue, for 20 seconds of measuring. Six runs took about two hours. One run read 0.4 ms high in every pass while it held the desk quiet, so a single run per build proves nothing. What would remove it: a program that keeps the grown trees on disk, or that swaps only the shaders and measures both builds inside one quiet window.

## 26 Dec 2026, `bark_marks` takes minutes

`bark_marks` took 439 s on a desk with a load of about 20. It draws 40 stills and builds a new renderer for each. The gate cuts a test off at 120 s. What would remove it: one renderer per place for all its stills, or one test per species. Done on 27 Dec 2026: one renderer per place, two tests, 42 s together, every seed and species still drawn.

- **27 Dec 2026.** After fixing a review finding in one TypeScript file, four vitest files took 6 min 20 s: 1 min 38 s built a release binary the four do not read (`tests/release-binaries.setup.ts` runs for every file), and 288 s built each shipped tree once for `three.test.ts`. What would have removed it: the release build started only by the tests that read it.

- **27 Dec 2026.** `npm run test:landscape` failed on pace on a desk with a load of 56, after a 2 min 19 s renderer build and a 2 min run. Its picture and error checks passed, but one exit code covers both. What would have removed it: a flag that reports pace without failing on it when the card is shared.

- **27 Dec 2026.** The drawing half of the gate failed three times without a wrong picture: another program (an Unreal run of up to 7.9 GB) filled the 10 GB card before or during it, and every part then stopped with `Out of Memory`. About 90 minutes of waiting and reruns. What would have removed it: `gate.py --device` reads the card's used memory before each part, names the program that holds it and waits for it to end, instead of counting a full card as a failed test.
- **27 Dec 2026.** Two runs of the 72 narrow drawing tests (93 s and 408 s) failed on a full card: 56 and 11 tests got no memory, while an Unreal Editor beside them held 7 GB of 10. The first one hid nothing, but each run had to be read message by message to know that. What would have removed it: the runner naming how much card memory is free, and who holds it, before it starts.
- **27 Dec 2026.** Two shader constants changed without rerunning `emit_three`, so the three.js shader was stale for four hours. The drawing tests that were run do not see it; `cargo test -p telperion-materials` does, in 9 s, and belongs after every shader edit.
- **27 Dec 2026.** `npm run test:three` took 37 min in one piece on a busy machine. CI splits it into four with `--part=1/4`; what would have removed the wait: naming that split where the script is listed for local use.
- **27 Dec 2026.** A second checkout that borrows the first one's `node_modules` by one link reads the first one's `@telperion/*` packages, and the type check failed on a name only the newer branch has. What removed it: a folder of links, with `@telperion/*` pointing at the checkout itself.
- **27 Dec 2026.** The rename broke five small tests that no narrow run of mine had covered (a value file with a row at its default, the parameter search, two saved trees, the inventory). The whole node suite found three of them in 4 min 31 s. What would have removed it: a rename of a row listed beside `check:pins` with the tests it moves (`preset_values`, `fit.test.ts`, `saved.test.ts`).
- **27 Dec 2026.** The forest draws neither the patches of tone nor the curling strips, so forest comparisons of every preset showed no change while birch strips grew 4.44 times as long in Studio and three.js. Three reviewers found it by reading. What would have removed it: before and after pictures of a surface row taken in Studio too, whenever `skin.wgsl` or `plates.wgsl` reads it.
- **27 Dec 2026.** GitHub had been red on the Unreal materials for hours before I read it: `cooked_materials` refuses a changed shader signature until `scripts/ue-visual-qa.sh --recook-defaults` has run. No narrow run of mine included it, though it takes 0.02 s without a card. What would have removed it: naming it beside the shader guards in AGENTS.md.
- **27 Dec 2026.** A narrow run took the whole render library in by mistake and stood still for 9 min 40 s of a 27-minute turn on the card, with 30 s of processor time used. Its output did not say which test was running. What would have removed it: running these by `cargo nextest`, which names a slow test and cuts it off.
