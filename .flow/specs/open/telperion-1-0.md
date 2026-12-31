---
id: telperion-1-0
title: Telperion 1.0
after: [a-three-js-forest-of-whole-trees-runs-at-game-speed, three-js-trees-look-as-good-as-the-studio-s, a-game-can-ask-how-much-of-a-target-a-tree-hides, every-library-tree-opens-and-turns-smoothly-in-the-browser, release-0-6-0-for-npm-and-a-linux-unreal-plugin-zip, the-film-s-unreal-forest-holds-30-pictures-a-second-at-1080p, unreal-keeps-the-twig-under-every-leaf-it-draws, the-library-opens-with-over-two-hundred-species, a-tree-opens-in-the-browser-as-fast-as-it-did-in-0-5-0, a-grown-tree-s-leaves-sit-the-way-its-species-says, qa-brings-a-species-as-close-as-its-parameters-reach]
---

## Goal

1.0, for npm and the Linux Unreal plugin, is stunning: a developer who tries it in three.js or Unreal gets a beautiful tree within minutes and a fast forest after that, finds 200 audited species in the library, and can wander from them into the tree space and bring back a tree nobody has named.

Owner, 23 Dec 2026: "let's just make that version 1.0 and make sure it's stunning 1.0 release", and "1.0 should ship with 200 species after being audited with the QA flow". On 25 Dec 2026 the owner put a 0.6.0 for npm before it, with the tree fixes and line of sight (`release-0-6-0-with-the-tree-fixes-and-line-of-sight`), and asked for unique trees drawn by our own renderer inside three.js. 0.6.0 was published on 25 Dec 2026.

Owner, 26 Dec 2026, on what matters most: "what i value most is that we have the continuous tree space to be explored [...] we have a couple trees we tested but really we have so much more in that tree space waiting to be discovered", and "let's make sure that we're the first to make a continuous tree space and really build on this".

## Acceptance Criteria

- **R1 First ten minutes.** Somebody following only the README, in an empty three.js project and in an empty Unreal 5.9 Blueprint project, has a good-looking tree on screen and then a small forest. The host does both from the release candidates and writes down every stumble; each is fixed or named.
- **R2 Looks.** For every shipped preset one whole and one close picture from the Studio, three.js and Unreal. The host screens them all and shows the owner the set. The owner's word decides.
- **R3 Speed.** The bars of the three.js forest, the browser library and the Unreal film scene are met in one run on the release commit, on named machines.
- **R4 A promise worth 1.0.** The public surface is written down: entries, functions, options, output layouts and family format. Names a user would find odd are changed before the release, not after. What may still change, such as the exact shape a seed grows into, is said plainly. From 1.0 on, a breaking change means 2.0.
- **R5 Known faults.** Every known visible fault is fixed or listed in the notes in plain words. The open issues and the friction reports of the merged specs have been read for this.
- **R6 Files.** `package.json`, lockfile and plugin say 1.0.0. The changelog and one migration guide from the last published version cover every user-facing change. The Unreal zip and its checksum come from the release commit through the checked-in script, and both packages are tried in empty projects again.
- **R7 Publishing.** Merging the version change publishes to npm by itself and cannot be cleanly undone. It happens only on the owner's word for that pull request. Afterwards npm shows 1.0.0 as latest, the tag names the merged commit, and the GitHub release carries the notes, the zip and its checksum, downloaded again and compared.
- **R8** Docs, README and the site describe 1.0 and claim nothing that was not measured.
- **R9 Two hundred audited species.** The live library shows at least 200 species, built-in ones included, and every one went through `qa-brings-a-species-as-close-as-its-parameters-reach` on the code that ships: it is "at reach", with no severe fault open, and what the engine cannot reach yet is filed as a gap. A gap does not hold a species back by itself. One that reads as another plant is shown to the owner, or replaced by another species. The owner sees the pictures before anything goes live; publishing needs the owner's word.
- **R10 The tree space can be explored.** Somebody in the Studio, and a game through the package, can move from the known species into the country between and around them, get a grown tree at each place, keep one they like and grow it again exactly from its recipe. How often such a tree is a believable one is measured on points drawn at random and said in the docs. What the page and README claim about the space rests on that measurement. The exact scope is set from the survey named in the goal log.

## Boundaries

- Windows and macOS builds of the plugin stay parked.
- No announcement or post without the owner's word for that text. The launch film is made beside this and is not part of it.
- Games do not bring their own leaves (owner, 24 Dec 2026); foliage is shaped with our own parameters.
- Speed work goes into our own renderer, not into `telperion/forest` (owner, 25 Dec 2026).

## Children

- `automatic-site-deployments-cannot-roll-back-a-green-master` — Protect routine deployments against stale workflow results.

### Launch execution order agreed 31 Dec 2026

This section supersedes the earlier scheduling notes. Preserve R1–R10. The film runs alongside release engineering as a launch priority. The host conducts fresh parallel sessions. Never restart stopped workers or discard their local work.

- `astra-builds-and-opus-judges-telperion-releases` — Make AGENTS.md agree with Daniel’s 31 December workflow.
- `one-tested-forest-candidate-from-the-december-branches` — Recover the useful unmerged work without restarting workers. Own integration for the host.
- `a-view-builds-only-the-foliage-it-can-resolve` — Reduce time and memory from seed to a walkable forest through selective construction in the existing pipeline.
- `growing-the-creek-spruces-takes-less-time` — Reduce the time spent growing trees before a visitor can walk.
- `the-first-twenty-species-test-the-mcp-workflow` — Validate the production route to 200 audited species on the candidate engine.
- `oak-fissures-grow-with-the-bark` — Test whether growth-driven cracking can deliver the bark fidelity Daniel wants at real-time cost.
- `coast-redwood-sprays-look-alive` — Repair the artificial foliage in the 0.8 coast redwood while preserving its accepted bark.
- `the-full-launch-film-shows-the-continuous-tree-space` — Produce the complete companion film alongside the browser loop and Unreal take.

- P0 integrate against 0.8.0 (81c67123f). Check the local join 68085a937, #550 → #566 → #574, lighting 9d92e07d2, #614 → #617, #616, #618 → #607 and #589, #594, #600, #612, #613, #615 for superseded and missing changes. Keep branches independent until host integration, prove the combined tree. Finish README #619 separately.
- P0 continue `the-landscape-is-a-forest-worth-filming-live-in-the-browser` (#515 a597e8034, plane, 34 sword ferns) then `the-website-opens-with-a-landing-page-that-shows-the-forest`. Check the actual combined lighting, vegetation and shadows. At 1440p the 10–12 s browser loop requires 95% within 16.7 ms and none over 33.3. Measure the handover to live without a growing or empty stand. For `the-film-s-unreal-forest-holds-30-pictures-a-second-at-1080p` repeat the full take at native 1080p, 99% within 33.3 ms and none over 50. No holes or offline footage presented as real time.
- P0 loading and growth are separate from drawing. Recheck cold browser entry (70.32 s to walking under load), useful first picture, complete stand, CPU and device memory. Native 64.8 → 33.6 s excluded upload and display. Preserve dirty detail-on-request-trial and study. [inferred] Aim for a useful live picture within 3 s and walking within 5 s. Treat as experiments. Keep decisive measurements uncontended. Use incremental local rebuilds only when useful, isolate targets, no incremental benchmark or gate.
- P1 materials and species. Coordinate oak with `ridged-bark-is-as-convincing-as-the-plane-s-flakes` and `bark-looks-its-age-and-no-two-trunks-carry-the-same-marks`. Judge sprays, fruit, flowers, prickles and thorns in motion. Preserve the accepted redwood bark. After Opus judges the first 20, drive `the-library-opens-with-over-two-hundred-species` to R9, rechecking all 200 on shipping code. Eleven live cards on 31 Dec do not establish the audited count.
- P2 keep R1–R8 and R10, including reproducible exploration in Studio and games, three.js, Linux Unreal, fresh installs, API and migration guide. Use #365 only after checking claims.

Daniel chose Astra 6.3 for implementation throughput and Opus 5.6 for independent QA of visual fidelity, performance, botanical accuracy and engineering principles. Skip code review. Keep tests and exact-head checks. Publish only verified performance or fidelity patch deltas under current consent. Check all changes since npm latest. Owner keeps minor releases, 1.0, library publication, launch deployment and announcements. Written history never grants merge consent.


Finished:

- `a-three-js-forest-of-whole-trees-runs-at-game-speed`
- `three-js-trees-look-as-good-as-the-studio-s`
- `every-library-tree-opens-and-turns-smoothly-in-the-browser`
- `a-tree-opens-in-the-browser-as-fast-as-it-did-in-0-5-0`
- `unreal-keeps-the-twig-under-every-leaf-it-draws`
- `release-0-6-0-for-npm-and-a-linux-unreal-plugin-zip` (tooling only, nothing published)
- `qa-brings-a-species-as-close-as-its-parameters-reach`
- The leaf stack: #350, #376, #352, #377 and #356
- `a-game-can-ask-how-much-of-a-target-a-tree-hides` (#379)
- `prototype-our-renderer-draws-the-trees-inside-a-three-js`: joining works, speed does not hold yet
- 0.6.0 with `the-norway-spruce-preset-is-the-one-the-owner-accepted`, `a-distant-spruce-in-three-js-is-as-bright-as-the-tree-itself` and `a-three-js-forest-holds-less-and-draws-less-close-by` (#381), published
- `the-library-s-official-trees-are-the-ones-we-ship` (#385)
- `a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is` (#384)
- `a-leaf-corner-is-cheap-to-draw-and-the-forest-s-cost-is` (#383)
- `near-trees-are-made-ready-off-the-page-s-thread` (#386), leaf detail (#391), the beech (#392), `the-forest-does-no-work-twice-while-nothing-changed` (#394) and growth tests over many trees (#396)

Earlier order (26 Dec, superseded above):

1. Our renderer's speed: `lighting-the-forest-s-leaves-takes-half-the-card-s-time` and `a-growing-forest-never-copies-itself-whole` (#397), then what the ground view still lacks.
2. Our renderer's looks: `a-distant-tree-in-the-forest-has-the-light-of-the-tree`, `bark-looks-its-age-and-no-two-trunks-carry-the-same-marks`, then `a-tree-s-own-shed-leaves-lie-on-the-ground-beneath-it`.
3. The tree space (R10): its specs are written from the survey.
4. `our-renderer-draws-unique-trees-inside-a-three-js-game`. After 1, once its start condition is measured.
5. Unreal's conifer steps (#372), to be judged again because the leaf stack left out steps it adds, then `the-film-s-unreal-forest-holds-30-pictures-a-second-at-1080p`.
6. `the-library-opens-with-over-two-hundred-species`. The leaf stack it waited for is in.
7. `the-size-row-acts-on-every-grown-tree-or-goes-away`, before the public surface of R4 is written down.
8. The release itself: R1, R2, R4, R5, R6 and R8 on one release candidate, with the texts of #365, then R7. It gets its own spec when 1 to 7 have landed.

Not part of 1.0 unless a game shows the need: `a-three-js-forest-is-fast-from-the-ground-and-as-bright-as` and `every-step-of-a-tree-is-as-bright-as-the-tree`. If 4 lands, the three.js forest is the way for WebGL only.

## Decision Context

- The release tooling, plugin packaging fixes and docs prepared for 0.6.0 land first through `release-0-6-0-for-npm-and-a-linux-unreal-plugin-zip`, without a version change.
- The specs in `after` are the host's reading of what 1.0 needs. The owner can take any of them out.
- 23 Dec 2026: the host had proposed to ship with every species that passes instead of waiting for 200; the owner chose 200. In the first 36 judged, 11 would be published, 15 repaired, 9 shown to the owner and 1 has a bad card. R9 supersedes the boundary "no new species" in `the-library-opens-with-over-two-hundred-species` where a replacement is needed.
- 23 Dec 2026, merging: the owner lets the host merge each pull request once the gates, checks and review pass ("you can merge as things pass our gates and quality checks"). R7 and the publishing in R9 stay separate questions.
- 24 Dec 2026, R9: the owner set what QA is for: "makes sure that within the tree space that we currently expose with our parameters we're as close as we can get. And then it lists the gaps that the generator cannot bridge." This replaces the pass or refuse bar, and in `the-library-opens-with-over-two-hundred-species` the sentence of R3 that leaves out whatever cannot be made good.
- 25 Dec 2026, going on: the owner said "yes and just go right into developing fully fledged 1.0 once prototypes confirms feasibility". The host works through the open children without asking again. Still the owner's: looks, publishing 1.0 to npm ("i'll review that before publishing"), and anything going live in the library.
- 25 Dec 2026: the library's eleven official trees always show the versions we ship (owner: "Yes, always show the current versions").
- 26 Dec 2026, R10: added by the host from the owner's words above. Tested species are landmarks in the space, not the size of the product. Research has blended finished tree shapes between species before (Wang et al. 2016, Wang et al. 2018), so our words are that every point is grown, and never that nobody has done it.

## Open Questions

The 31 Dec plan resolves the earlier QA scheduling question. Pilot first, then scale after QA.

## Goal log

- 25 Dec 2026: the ten pilot species are all accepted by the owner, the Norway spruce and the teak last.
- 25 Dec 2026: the QA process (#373, #378), the parameter search (#374) and the gate's fixes (#375) are merged.
- 25 Dec 2026: children listed in landing order and this log started; criteria and boundaries unchanged.
- 25 Dec 2026: line of sight taken up again; a 0.6.0 put before 1.0; the prototype of our renderer inside three.js started, with the full version to follow if it holds.
- 25 Dec 2026: the owner approved the distant spruces ("lgtm!", with more foliage at 100 m as a follow-up). The leaf stack and line of sight are merged.
- 25 Dec 2026: prototype done. Our renderer and three.js draw one picture on one device, but 1,000 trees take 66 ms at 1440p, because our forest became 3.4 times slower since 11 Dec. Four speed specs come before the three.js entry; criteria and boundaries unchanged.
- 25 Dec 2026: 0.6.0 published to npm and tried from the registry in an empty project: first tree, small forest and line of sight work.
- 25 Dec 2026: #385, #384 and #383 merged. The 1,024-tree flight at 1080p went from 35.8 to 27.3 ms with #383. Found on the way: flowers are drawn only on near trees, so a distant cherry in blossom is bare; it has its own spec under 2.
- 26 Dec 2026: #386, #391, #392, #394 and #396 merged. 1,000 trees at 1440p take 20.6 ms from above and 35.3 ms from the ground; the bar is 16.7.
- 26 Dec 2026: R10 added. A survey started: 40 points between known species and 40 away from any, grown and judged one by one, with walks that look for jumps. Its result sets R10's scope and specs.
- 31 Dec 2026: Daniel approved the launch-first run. Recorded eight child specs in 690437874, mapped the 0.8.0 handoff and preserved prior trials. README draft #619 at d6d431e2d passed 109 focused tests. No launch publication.
- 31 Dec 2026: Opus 5.6 passed #620 at 5cd31b6998e400d1a7a164acd18aa8a6ef25a139 after the deployment-order correction. Merged e0667c660. Markdown only, no Tests trigger. Daniel authorized routine automatic redeploys for this run only. Integration at 58ccb1b1f awaits live evidence. #621 is a preliminary source check only. Launch approvals remain separate.
- 31 Dec 2026: Merged README #619 as fa28450c7 after Opus outcome QA and Tests 52874513549 on 09ee68944. Packed examples passed resize checks. Phone panning and Unreal still need release verification. Creek trial 242a0b052 entered at 79.961 s, last annual step 78.217 s, under shared load. Eight-tree summaries deferred work to refinement. First blind hornbeam failed on ground clearance, leaf form and limb colour. Repair before scaling. Oak and redwood probes remain experimental.
- 31 Dec 2026: #619 redeploy succeeded. #626 cff50c377 combines #594 and #600 with 20 regenerated readings. #615 b557ad14b awaits drawing tests and renewed QA. Opus passed the repaired hornbeam on three seeds, with its portrait still blocked under `library-portraits-keep-the-tree-s-seasonal-colour-and`. Creek fa558d5d5 missed entry, memory and frame targets. The bare bank lies beyond the 28 m grass cutoff and the return triangle counter includes estimates. #613 failed the stump test on oak seeds 1 and 10 in run 52820012919.
- 31 Dec 2026: Merged Studio portrait fix #627 as c4b559063 after Tests 52885893924 and Opus 5.6 QA on 0d074bd31. The hornbeam portrait fault is minor. Stored cards unchanged. Four more species from #624 ad8efe3f0 entered blind QA. #622 oak material trials rejected. Redwood whole-tree cover loss from thinning measured by proxy at 1.78–2.49%, insufficient to explain the thin crown. #615 passed 775 drawing tests but exceeded the 1,020 processor-second budget by 102. #625 still needs matched lighting and motion evidence.
- 31 Dec 2026: #627 deployed without an npm release. Opus passed #625 at 5b0b865de for intermediate integration only. Host accepts 39.34 MiB more peak renderer memory for clearer near plants and lower measured flicker. Both desktop runs timed out at 7,787 simulated steps, with 346 skips versus 265 on master. Merged timeout diagnostics #628 as 08cfb0344 after six fixtures, Opus QA and Tests 52889640047 on 4350c8d04. Live timeout path remains unverified. Species 2–5 need repairs. #626 willow passed 6 of 12, below 7 required. #613 remains held for older wood crossings.
- 31 Dec 2026: Merged #623 as 3979d8cb1 after Tests 52893005011 and Opus QA on e94e4a314. The drawing gate passed at 906/1020 on identical code. Median elapsed time for 153 independently grown trees fell 1.22%, with all final states unchanged in two runs. Live creek entry remains unmeasured for this change. #615 passed 775 assertions but used 1027/1020 processor seconds. Investigating duplicate work separately in the-drawing-tests-grow-each-bare-birch-once.
- 31 Dec 2026: Deploy 52894988741 rolled Pages and MCP back to #513 after #623. Holding other merges for “Automatic site deployments cannot roll back a green master”. Astra 6.3 for workflow implementation and Opus 5.6 for independent outcome QA. #624 at 1670f6a91 has four repaired packets for blind recheck. #613 remains held after 14 limb and 55 twig crossings.
- 31 Dec 2026: Merged #629 as ca5cd8864 after Opus 5.6 PASS at 2c1bbb08f and Tests 52896930523 attempt 2. Package first compared against stale dd3077c06, then passed unchanged against 3979d8cb1. Live checkout, site asset and MCP proof pending. #624 at 29662a2c1 has 3/5 provisional passes after all 24 repair images. Foliage experiment e11ba9326 preserved bytes across 24 runs without repeatable time savings.
- 31 Dec 2026: #629 R3 verified. Tests 52898819638 passed. Deploy 52899463603 selected and checked out ca5cd88641b46a43f7506c14ded7137b8d2fa148 despite newer spec-only f4b8aef1e. Production HTML and /index-CkSyUogB.js match Pages 31e5632b byte for byte (JS SHA-256 2f617c68370e8085ee36574c3af44afdb07f7b34ed8754850d6958df4a136b77). Same job deployed MCP 16343b99-0f34-4bec-843a-e09e4815c65e, GET 405 and ping 200 with empty result as expected. No npm publication. Deployment hold lifted. #625 remains blocked on drawing tests.
- 31 Dec 2026: Merged #615 d53189780 after Opus 5.6 PASS and Tests 52894343831 on 9d6f9aebc, 775 drawing tests at 760/1020 CPU seconds. Survey reproduced all 1120 records and seven coverage losses over 1% among 615 bodies. Historical oak best-of-25 range corrected here and on the PR to 1.55–2.36 ms (supersedes 1.7–2.2 in the spec). Unreal minimum radius can still leave 10 mm first-cut and 12 mm second-cut overlaps. #630 QA passed on 3f95efb0b, full drawing gate outstanding.
- 31 Dec 2026: #615 deployment 52907686220 checked out d53189780. Production HTML and JS matched Pages a7b50c3d and MCP ping passed. No npm publication. Creek probes 23cb64d5e and e2c1493e0 found a reporting spike and a separate 1.315 million foliage triangle difference after walking. Look-ahead and cache history explain different resident sets, with no missed refresh demonstrated. Walkable in 77.11–78.49 s, p95 33.4 ms. Keeping the creek opt-in. Recovered #618 fb1529b08 and #607 7a84927a3 locally for focused tests.
- 31 Dec 2026: Opus blind QA of #624 evidence 162af69a9 and host inspection leave hornbeam and paper birch provisionally passing, 2/5. Local 5b416d8fd distinguishes a grown cherry bend from collar swelling and projected beech overlap from proven intersections. April cherry pigment and beech husks remain unresolved. Astra to trace aspen thickness before further fitting. #631 b00d208ae passed focused QA, drawing gate pending. #626 leader split rejected after two new birch outline failures.
- 31 Dec 2026: Merged #632 as 0d0ae718b after Tests 52922177058, 25 local tests and Opus 5.6 QA at c6f3571a9. Species sheets preserve explicit bounds across the 191-species replay and show the typical aspen diameter neutrally. #624 stays at 2/5 provisional, aspen site variants rejected. Opus and host rejected both redwood scatter settings in six paired views. All three #625 drawing failures first appeared in the lighting group 2864296cc. #626 seed 9 remains unresolved despite aggregate gains from splitting unusually wide leaders.
- 31 Dec 2026: Deploy 52923627613 checked out #632 at 0d0ae718b. Production HTML and /index-ChdtKiKJ.js matched Pages 3bbfdbb6. MCP ping returned 200 after deployment of f4a235e9-64c4-49be-813f-98b592aa3707. No npm publication.
- 31 Dec 2026: Merged test-only #630 as ec80ac6c7 after Tests 52924892138 and independent Opus 5.6 QA on 1750470e9. All 2,060 readbacks matched and 775 drawing tests passed at 759/1,020 processor seconds. Removing 24 duplicate growths and 80 repeated reductions saved 0.72 s in isolated measurements. Whole-test timings and memory ranges overlap. The spec records the 35.82 s interruption and distinguishes the local drawing limit from GitHub’s.
- 31 Dec 2026: Deploy 52926565116 checked out ec80ac6c7 after master Tests 52925725920. Production HTML and /index-BosSzV7z.js matched Pages ab96f554 byte for byte. MCP ping returned 200 after deployment of 286970a1-6f79-42ae-a267-2d2ca0b2476d. Release 52926565086 skipped npm, tagging and GitHub release creation.
- 31 Dec 2026: Creek replay f697be67c matched 8,615 annual summaries and 337 files. One serial pair cut packing from 92.505 to 85.840 s, with only 0.050 s saved across the first 20 applied trees. No live entry claim. Analysis 941f6a51b located 20.875 MiB of the 28.8125 MiB WASM capacity increase within pack 116. Holding C while Astra measures live requests and allocator history through that pack.
- 31 Dec 2026: Merged #631 as 17f586fdc after Opus 5.6 QA, Tests 52915454974 and 775 drawing tests at 757/1,020 processor seconds on b00d208ae. Both named thick twigs kept their cut width and position. Two uncut samples matched. Older file compatibility is indirect and historical shifted-seed misses remain open. Astra to reapply the isolated #607 growth change for fresh checks.
- 31 Dec 2026: Deploy 52932883215 checked out 17f586fdc after master Tests 52931749690. Production HTML and /index-CCrgI-1_.js matched Pages 2828e04f byte for byte. MCP ping returned 200 after deployment of d2c9bdda-603f-41f9-9551-8d0efc9d2c3a. Release 52932883221 skipped npm, tagging and GitHub release creation. The recovered #607 patch at f003e5dad matches all 27 paths of 7a84927a3, pending tests.
- 31 Dec 2026: Switched to resource-based handoffs. Closed #618 after matching its code and test changes to merged #631 with the CarriedSpan import adaptation. The branch remains. Recovered #607 f003e5dad passed 19 core, two FFI and six active guard checks (a6c3fc037), pending drawing tests. Resumed #626 after transient swap activity and kept the redwood seed 5 framing failure in the record.
- 31 Dec 2026: #607 drawing gate failed 1/775. At 72.44 m both cypresses exceeded cover at 1× and both passed at 80.24 m (d27acd076). Isolating twig and foliage contributions. On frozen #625 only the combined lighting diagnostic passed all three tests (005788c38). Pairwise checks pending.
- 31 Dec 2026: #626 trace cf052c1e9 confirmed three seated leaves plus rounded overflow in each age-50 stack. Interval turn traded willow 6→8 for birch 9→6 of 12 (8c98afd2c), rejected. Checking mixed leader simplification separately on master. Both redwood area trials rejected (32f5ef1cf, 33c05a7f7). Far geometry repeats under reflection (dd9bade00).
- 31 Dec 2026: Creek scratch E matched all 337 files and 8615 annual summaries, peak WASM 341.375→330.5625 MiB. All three supplied views failed the distance check before any omissions (9fdc5f01c). Whole-stand admission pending. No browser speed claim.
- 31 Dec 2026: Astra 6.3 started a-distant-treetop-keeps-its-leader-separate-from-an for independent recovery of the wood fit after ea72e0fa2 improved master willow 8→11/12 and kept birch 10/12. Check outline and cover losses visually before acceptance. #625 lighting pair de02175a0 passed three scene tests but removing both terms would break strict shade contracts. Testing separate sky accounting. #607 cypress overlap 2ce46693d was 1.01% of fine cover. Symmetric fade 45a1871fe passed named spruce and cypress checks, distance sweep outstanding at dispatch.
- 31 Dec 2026: Creek tree-level admission 0760bbbaf omitted only 0.71%. Pre-transform piece bounds d05bdb813 contained all 12,599,023 children in scope. Unrestricted substitution 5817f2e25 escaped on both spruces. Guarded 4b1ba0131 avoided a net 210,198 transforms on three controls with matching full refinements, but one crown contracted 145 mm. Testing protection of outermost pieces. No speed or dynamic equivalence claim.
- 31 Dec 2026: Creek 07c141c27 restored exact mesh and crown bounds on three controls with 208,450 fewer transforms before prepass cost. Testing the original logical grouping target because culling padding grew. Requested matched leader views after 11 height improvements with eight outline and five cover losses. #607 fade sweep b47e03162 still failed at 60–69 m. #625 sky accounting comparisons assigned.
- 31 Dec 2026: #625 sky diagnostics f58c96f5f preserved both contracts but failed all three scenes. Checking duplicate screening in returned and transmitted light. #607 trace 20745754d found L1 drawn under a fit for L0. Measuring camera-space coverage under actual stretch. Assigned GPU to matched treetop stills.
- 31 Dec 2026: Creek c44dc852c rejected the original grouping target after substitution. Three packets grew 323,820 bytes over baseline. Testing whether the smaller extrema packets cause extra visible-page work at recorded cameras.
- 31 Dec 2026: Cypress e2f768036 matched 472 gathered pieces. At 72.44 m the finer mesh covered 4.18× the projected area with the coarse fit versus 0.96× under equal scales. Testing the fitted mesh through group splitting in scratch. No whole-scene result yet.
- 31 Dec 2026: Creek 96556dc3b found all three controls already inside every saved frustum by at least 8 m. No extra pages on those controls. Expanded the guarded CPU replay to all 153 trees to check boundary cases and reconstruction. Prepass cost remains unmeasured.
- 31 Dec 2026: Creek extrema stopped before omission on tree 143 at the single-seat assertion. Queued a separate scratch variant retaining the assertion, preserving multi-seat shoots in full and checking 143 before the stand replay.
- 31 Dec 2026: Native cypress diagnostic 0fe2e14bc assigned the GPU for 67 paired distances. Source trace ac8e443c8 found that base packets lack a reliable marker for fitted groups in placement slots. Native results cannot establish browser behavior.
- 31 Dec 2026: Creek f446fea3a preserved all 39,980 placements on 143. After 112 passes the swap guard stopped the run. With swap-out clear, resumed the last 41 from frozen inputs. Assigned matched treetop stills after the cypress GPU release.
- 31 Dec 2026: Host inspected treetop sheets f0be89fda. Height improved in 67/88 views and worsened by one pixel in six. Small edge changes including the leaning willow 2 tip are acceptable for further testing. Gate and Opus QA pending. Native cypress 4ff28e545 passed cover in 134 views with 35 closer colour failures and no verified handoff to singles.
- 31 Dec 2026: During 0.8.1 verification, assigned Opus 5.6 independent treetop outcome QA at f0be89fda and Astra 6.3 lightweight Creek monitor preparation and cypress colour analysis. Creek cdd6e0dee has 147 monitored passes, five to repeat and one unfinished. GPU stays with release verification.
- 31 Dec 2026: 0.8.1 candidate 88b26cb5 failed aggregate drawing CPU budget at 1040.941/1020 s versus 757.271 on #631. Same 775 test names. Parts 5, 2 and 1 contributed 64% of the increase. Largest elapsed changes were hawthorn 14.2→35.3 s and gliding cherry 1.8→20.1 s. No cause established. Sent partition profile to release owner.
- 31 Dec 2026: Opus 5.6 passed treetop outcomes f0be89fda, with drawing gate and GitHub Tests still outstanding. Verified only .flow changes since the Wasm build. Creek d7f3036e9 prepared a monitored repeat for six trees. Cypress 3664e4019 located worst colour jumps during group splits. Reserved a short stutter comparison before the treetop gate.
- 31 Dec 2026: Correction to the 757.271 s comparison. The #631 run tested b00d208ae before #630 changed two drawing tests, although merge commit 17f586fdc includes them. The 775 names matched, implementations differed. gate.py selects its own shader directory when both NVIDIA cache variables are absent. Release team reports a fresh cache after restart. Its contribution remains unmeasured in isolation.
- 31 Dec 2026: While the release checks held the GPU, assigned a source and saved-recipe trace of copper beech fruit within the five-species pilot. Shared #630 paired measurements with the tooling audit to distinguish operation savings from whole-test results.
- 31 Dec 2026: Copper beech trace 579d80a8e found no inner scales in the current recipe. Retained sheets share flower controls and no independent bristles were found. Checking saved botanical constraints before any recipe experiment. Pilot remains at five.
- 31 Dec 2026: Copper beech 1f14c4aa1 predicts paired 15.56 mm parts at nominal vigour with unchanged calculated fruit load. Assigned offline preparation of one matched two-seed trial. Spring stalk positions, angular nuts and the spiny cup remain unverified. No pilot expansion.
- 31 Dec 2026: After 0.8.1 released the machine, assigned #625 lighting variants C and D serial GPU checks alongside the six remaining monitored Creek CPU repeats. Release team reports two failures, 1040.941/1020 drawing CPU seconds and 20 stale starts. Cache comparison follows both handoffs.
- 31 Dec 2026: Creek scratch 78a66ceb1 passed 153 trees and 8,615 annual states with exact full refinements. Far packets shrank 6.88% overall, unchanged for nearest 20. Reach alone changed no page decisions across 289 poses with or without sway. Assigned offline cost test preparation including repeated prediction work. No speed or visual verdict.
- 31 Dec 2026: Lighting diagnostics C and D at 74b17c91f passed strict contracts but failed all three scenes with 240 matching reference rows. Both missed the cypress green tolerance by 0.02 and reached 16.3806 approach maximum against 15.6630. Neither adopted. Creek CPU and lighting GPU released for cache diagnosis and the 20-start refresh.
- 31 Dec 2026: The full Creek cost comparison is estimated at 50–75 minutes. Requested a small paired screen first and a separate scratch variant skipping the witness pass only when existing inputs prove no substitution is possible. Frozen packets and full refinements remain the controls. No timings yet.
- 31 Dec 2026: Spruce profiling released the GPU. Assigned the full local drawing gate for the Opus-approved treetop candidate f0be89fda after a quiet check with 6736 MiB free. Release candidate 677392a7d separately passed 775 drawing tests at 818/1020 CPU seconds. Its browser validation stopped during WebGL.
- 31 Dec 2026: Treetop f0be89fda passed both guards, 775/775 fresh drawing tests and 15 device checks. Budget 813/1020 processor seconds. Requested evidence and spec closure only, followed by final-head outcome QA and GitHub Tests. Keeping the machine clear for the spruce comparison.
- 31 Dec 2026: Opened draft #636 at 8227917e3 with only spec and evidence changes since the full drawing gate. Assigned final outcome QA to the same Opus 5.6 reviewer. GitHub Tests pending. All eight friction dispositions recorded in the filed spec.
- 31 Dec 2026: Opus 5.6 passed final outcome QA for #636 at 8227917e3, including both matched sheets. Recorded the verdict on the PR. CI and coordination with the 0.8.1 candidate remain outstanding.
