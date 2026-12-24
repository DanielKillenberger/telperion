# Friction

- **23 Dec 2026, 12:43.** The third of twelve short measuring runs waited over ten minutes for the card behind three other builders' holds of up to 9.5 minutes each. The work itself is about two minutes a run. A queue that lets a short hold go before a long one, or a stated time per hold in the lock's command, would remove most of the wait.
- **23 Dec 2026, 14:35.** The same queue again: a run of about 40 s for the last WebGPU numbers waited over 20 minutes for memory and then the card, and was lost twice to time limits. `telperion-heavy` admits by free memory in no order I can see, so a small job can be passed over many times. First come, first served would remove it.
- **23 Dec 2026, 14:00.** Two WebGPU facts cost two repeats of the shadow timings, about 40 minutes with the queue: three.js redraws a shadow map once per animation callback, and calls `onBeforeShadow` only in WebGL. Both are noted in `DESIGN.md`; a timing helper in the repository that counts frames itself would have avoided the first.
- **23 Dec 2026, 17:50.** Tuning brightness needed about eight looks at grown trees on the card. Each run of 3 to 8 minutes waited 10 to 30 minutes in the queue, with a load of 60 to 115 on the desktop. The same page on the software renderer with young trees answered in seconds to a few minutes and found the cause. Starting there would have saved about two hours.
- **23 Dec 2026, 19:35.** The shell guard refuses a whole command for one redirect into an existing file outside the repository or to a path held in a variable. Four long commands had to be split and sent again, some 5 minutes. Output under a literal `/tmp/<folder>/` path passes. A local setup matter.
- **23 Dec 2026, 19:55.** `generation_limit_guard` wants each clamp and loop of new code declared by hand: 48 entries for one module. A script that prints the undeclared sites as entries with the reason left blank would save the parsing.
- **24 Dec 2026, 03:50.** Measuring the grown trees again after the review took over two hours for about 25 minutes of card time: each of five holds waited 10 to 40 minutes behind seven others, and one job hit its 10-minute limit with nothing kept. The spruce's three steps were lost because the page reports a tree only when all its steps are done. Reporting each step as it finishes would keep them.
- **24 Dec 2026, 06:05.** The gate passed and CI's `bindings` failed on the same commit: a browser test imported `telperion/three`, which resolves to `dist/`. My checkout had a built `dist`, CI has none. One push and about 20 minutes. A gate step that runs the browser tests with `dist` moved away would have caught it.
- **24 Dec 2026, 09:00.** The gate's card part has 13 parts, each queued by itself. After four hours beside four other sessions it had done nine; the shell's limit on background commands ended it once after 30 minutes. One of its tests, `thinning::a_crown_of_small_leaves…`, fails on master too, so it cannot turn green whatever the change. A list of the failures known on master, checked by the gate, would tell a new failure from an old one.
- **24 Dec 2026, 09:00.** `steps.mjs` still loses a whole run to the 10-minute limit when its last tree is not done: four runs tonight. Smaller calls (`largest`, two sides) fixed it; starting there would have saved about 40 minutes.

## 24 Dec 2026: two failures a narrow run would have caught

The whole gate, 14 minutes, found a missing `#[cfg(feature = "geometry")]` that `cargo build -p telperion-core --no-default-features` names in 12 seconds. A guard for a change of a `use` in the core belongs with the two quick guards AGENTS.md lists. The same run failed `tests/gifts.test.ts`, "refuses a concurrent design based on a stale revision": on a busy machine one window could read the gift after the other had saved, which is not stale. The test now gives both windows the same reading.

## 24 Dec 2026, 12:30: the first half of the gate failed on the desk's load alone

At a load above 20, beside three other gates, the test run took 280 s of its 240 s and `apps/gift/face.test.ts` drew its map in 304 ms of 300 ms. Every assertion about the product passed. The second run, at a load of 9, passed in 221 s. It cost 25 minutes. A time limit read from the processor time a test used, and not from the clock, would not fail for a neighbour's work.

## 24 Dec 2026, 14:20: `test:three` beside the gate in one checkout ran out of memory

`node scripts/test-three.mjs --newest` stopped with its heap full at 1.5 GB, 12 minutes in, while the gate compiled in the same folder. Alone, with 5 GB, it passed. Its dev server probably watches `target/`, which I did not check. It cost about 20 minutes. A watcher switched off in that script would settle it.

## 24 Dec 2026, 14:45: CI's `bindings` failed on what the gate does not run

The gate's first half and 15 tests of the steps passed, and `tests/browser/bindings.mjs` still held each step to half the one before. One push and about 30 minutes. `npm run test:bindings` takes about a minute; the gate names it at its end as not run, and I did not run it. It belongs among the narrow checks for a change to the Wasm.
