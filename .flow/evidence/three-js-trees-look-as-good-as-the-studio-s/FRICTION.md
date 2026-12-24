# Friction

- 2026-12-23. Drawing the picture pairs for R1. The graphics card and the heavy queue are shared with three other
  checkouts; each pass of under three minutes waited up to ten for its turn. What would remove it: the queue printing
  who holds the card and how many wait, so that a waiting run is not mistaken for a stuck one.
- 2026-12-23. The first three.js still of two passes came out blank: the graphics process dropped the first page's
  WebGL context. I first blamed a Vite reload and lost a second pass (about 15 minutes each with the wait). Removed:
  `tests/browser/three-looks.page.mjs` draws again after a lost context and fails when nothing was drawn.
- 2026-12-23. The Studio's still did not say which camera it drew from, so nothing else could stand in the same place.
  Removed: `headless` prints its camera.

## 2026-12-23, the shared machine's queue

Between 14:09 and 14:40 most of my time went to `telperion-heavy` saying `waiting (room 0 to 3 GB for 6)`, with a gate, a UE run, a Rust suite and three graphics holds of other sessions ahead of me. One narrow Rust test run waited 12 minutes to start and a two-tree WebGPU draw 26 minutes for the card. Smaller memory claims (3 GB) start sooner. A draw that waits for the card already holds its 6 GB while it waits, because the card's lock is taken inside the memory queue; taking both at once would free that room for others.

## 2026-12-23, a new WGSL function collided only in the full shader set

`wood_ambient` already existed in `bark.wgsl` with other arguments. `cargo check`, the generator and the browser all passed, and only the render crate's `every_shader_parses_and_validates` said so, after a 10-minute wait and build. That one test should run before anything else after a shader edit.

## 2026-12-23, the whole spruce under WebGPURenderer

45 ms a frame at 1200 px against 25 ms under WebGLRenderer, before my change as after it. The tree is 170 million triangles, nearly all smaller than a pixel. The likely cause, not measured: ANGLE and WebGPURenderer give the vertex stage different work, since WebGPURenderer rebuilds each instance's matrix and normal from its node graph. Not chased, as agreed.

## 2026-12-23, three review rounds on one representation

Rounds 3 to 5 each found a new colour case at a petal's eye or a leaf's back. All had one cause: the mesh carried an already varied colour and the shader worked backwards from it. Each local fix opened the next case. Asking after round 3 what the mesh should carry would have saved two rounds.

## 2026-12-23, editing while the gate ran

The full gate reads the working tree for its node suite. I lowered a size ceiling while it ran, and three budget tests failed for that alone. A gate run needs a tree nobody edits, or its own checkout.

## 2026-12-23, part B: the card's queue and the shell guard

Each look at a picture cost 5 to 15 minutes of waiting for the card behind four other sessions, for 20 seconds of drawing. Two mistakes in B were visible in the first picture, so waiting was most of the cost of finding them. A software renderer cannot stand in for WebGPU; for WebGL it did (`npm run test:three`).

The shell guard refuses a heredoc whose text holds `->` or `>`, which is every line of Rust, WGSL and TypeScript arrows. Each refusal cost one more turn; scripts written with the editor tool pass.

## 2026-12-23, part B: `a.mix(b, t)` in three/tsl

A node's own `.mix` takes itself as the share, not as the first colour. The wrong normal still looked like bark; only the pair beside WebGL showed that the furrows no longer shaded themselves. `mix(a, b, t)` as a function is unambiguous.

## 2026-12-23, part B: the gate cannot close on this card

After a failure the gate reruns the failed set first and stops there while it still fails. Four tests fail on this card on master too, so the gate ends after 145 s without running anything else, and the rest had to be named by hand (26 minutes, one test at a time). A list of failures known on this driver, which the gate prints and passes over, would have closed it in one run.

## 2026-12-23, part B: a gift test that fails under load

`tests/gifts.test.ts`, "refuses a concurrent design based on a stale revision", got 200 twice instead of 200 and 409, once, while the machine was busy. Two designs written at once may both be accepted; whether the race is in the gift's revision check or in the test is not known.

## 2026-12-23, part C: rows read before the supernatural share

Laurelin's rachis was missing because the metadata read `family.bloom` where every drawn row must come from `family.applied()`. Nothing says so at the field, and both compile. It cost one round of pictures, about 5 minutes. A test now compares the metadata with the applied rows.
