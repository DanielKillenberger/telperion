---
id: a-tree-opens-in-the-browser-as-fast-as-it-did-in-0-5-0
title: A tree opens in the browser as fast as it did in 0.5.0
---

## Goal

Opening a tree in the Studio became about three times slower between 0.5.0 and today, and switching trees about twice as slow. Get both back to the 0.5.0 times without making any tree look worse. The owner noticed it: "opening a tree takes 5-12 seconds? that sounds like a massive regression?" (23 Dec 2026).

Measured on the desktop's RTX 3080 in headless Chrome (raw rows and scripts: `~/.cache/tp-open/probe`):

- Norway spruce, fresh page with a warm driver cache: 1.4 s on 0.5.0, about 4.4 s on master. Switching to it in an open page: 0.60 s, now about 1.3 s.
- 47 GPU programs were compiled for a first page at the older points of the range and 77 at the newer ones. Growth starts only after the renderer exists; `web.rs`'s `compile_programs` waits for every program asked so far. That wait went from about 0.6 s to 2.5 to 3 s, over several merges.
- #299 (ccab236ea) raised the spruce's foliage from 38,249 to 71,373 and its growth on a switch from about 360 to about 800 ms.
- First visit with an empty driver cache: cherry 39 s, spruce 9 s (one run each).
- After #339, laying the detail steps costs 397 ms on the cedar of Lebanon, 141 ms on krummholz, 21 ms on Scots pine and 11 ms on spruce (native).
- The landscape test's growth p95 read 167 ms after #340 against 67 ms earlier. Cause unknown.

Many of the loads were taken while the desktop was busy (load 10 to 60), so treat single numbers as rough and medians on a quiet machine as the truth.

## Acceptance Criteria

- **R1:** The probe is kept as a small script in the repository, with a summary of its old measurements in this spec's evidence. It opens a tree in a fresh page and by switching, and prints the stages: programs compiled, growth, upload, first picture, settled.
- **R2:** The merges that raised the program count from 47 to 77 are named, and each added program is listed with what needs it.
- **R3:** A fresh page with a warm driver cache shows Norway spruce settled in at most 1.6 s and a switch takes at most 0.7 s, as medians of at least five runs on the desktop at load below 4. Yoshino cherry, Scots pine and Oregon white oak are no slower than on 0.5.0 by more than 15 percent.
- **R4:** With an empty driver cache the first picture of the tree appears in at most 10 s for the cherry and the spruce, and nothing about the page looks broken while the rest compiles.
- **R5:** The slow growth of the landscape test is explained from a run, and fixed if #340 or #299 caused it.
- **R6:** No tree looks worse: stills of the four trees at three distances match master.
- **R7:** No lost graphics device in a live run that opens twelve trees in turn, the cedar of Lebanon among them.

## Boundaries

- No tree gets fewer leaves, coarser wood or a simpler placeholder to reach a time. A time that cannot be reached that way is reported with where the time goes.
- Growth stays the one CPU grower.
- The background compile stays: a synchronous compile once made Chrome end its GPU process (fn-243).

## Decision Context

- Order to try, cheapest first: start growth while programs compile; compile a program only when a tree or view first needs it; merge programs that differ only in a constant; then growth itself (what #299 added, and the detail steps' width search, where a quicker search saved about 150 ms on the cedar in a trial).
- R3's figures are the measured 0.5.0 values plus about 15 percent (host, 23 Dec 2026).
- R3 on the desktop after the merge (host, 24 Dec 2026): a fresh page takes 1.3 to 1.4 s for all four trees. Named rest: the switch to the spruce takes 1.05 s (0.61 in 0.5.0, 0.7 asked) and a fresh cherry 1.39 s (1.19 at #227). The spec is finished with these.

## Friction

What slowed the build, and what became of it. The proposals are the host's to spec.

- **The landscape and render tests found no graphics adapter on a Mac.** Fixed here: Vulkan's flags are for Linux only.
- **The page counted leaves over an empty scene while its programs compiled.** Fixed here: it says "Preparing the picture…".
- **An old commit built today's renderer.** Its linked `node_modules` led back to this checkout, so the first comparison measured the same code twice, about 20 minutes. Fixed here: the usage of `scripts/open-times.mjs` says that an old site is built with its own packages.
- **A Mac cannot check out 0.5.0's Studio.** `Environment.tsx` and `environment.ts` are one name there. No repository change; one was renamed in the scratch copy.
- **0.5.0 and #227 open a tree by another address.** Without `:query` they show the default beech and the time looks fine; five runs were taken twice. The leaf count in the last column gives it away.
- **Finding what tripled the forest's leaves took five old builds.** The landscape test failed on its 55 ms limit for weeks and nothing said which merge had done it. Proposed: keep the vegetation pass's time with each merge's landscape run.
- **`telperion-heavy` is not on this machine.** The suites ran without the queue; the session's own setup.

## Open Questions

None.

## Review

Flow-Review: b236182407266f557f5d30fe2f201987de1da92b NEEDS_WORK round=1 by=openai/gpt-6-astra family=other lenses=1/1 declined=-
Flow-Review: 5b769160938421ec5d125eaaff59530a24e436d2 SHIP round=2 by=openai/gpt-6-astra family=other lenses=1/1 declined=-
Flow-Review: 2c26d253f3730664ed55efda1688861103fe8841 SHIP round=3 by=openai/gpt-6-astra family=other lenses=1/1 declined=-
