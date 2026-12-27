---
id: a-first-visit-never-holds-the-browser
title: "A first visit never holds the browser"
---

## Goal

A visitor reported that their whole browser froze for about 10 seconds the first time they opened the site. Chrome draws every tab and its own window through one GPU process. On a first visit our pages kept that process's main thread busy: they handed it all their shaders in one stretch, and Landscape and Grove made their programs there one after another. After this no first visit does.

## Acceptance Criteria

- **R1** On a first visit (fresh profile, empty driver cache) to home, Landscape and Grove, a second tab that asks the GPU process for an answer every 100 ms never waits more than 2 s, on the whole machine; the home page also on two cores.
- **R2** No program is made synchronously and no JavaScript task hands over more than one shader module, on any of the three pages, up to their first picture. In a small Landscape both hold until its last tree is grown.
- **R3** The page's own thread is held for at most 2 s on home and Landscape. [inferred: the same bound as R1]
- **R4** A settled picture is the same as on master, pixel for pixel, or each difference is explained by a control of master against itself.
- **R5** A test in the repository shows R1 to R3, red on master and green here, and a native test shows that a forest's frame draws through no program its page was not told to wait for.

Evidence: `.flow/evidence/a-first-visit-never-holds-the-browser/RESULT.md`.

## Boundaries

- No loading screen stands in for the fix.
- No change to what a tree, the ground or a scene looks like.
- The Grove grows its trees on its page's own thread at every visit, which holds that tab and not the browser. That is a spec of its own (host, 27 Dec 2026).
- The Studio's guides and collider overlay make one small program each where a visitor turns them on. They stay as they are.

## Decision Context

- **Three causes, three cuts.** Chrome reads a shader on the GPU process's main thread and has no asynchronous form for it. So a module is cut to what its stages reach (`reach.rs`); programs are asked for one at a time, the next once the device has answered (`programs::ask`), which gives other tabs their turn between two; and the forest asks in the background as the home page already did.
- **A late program costs a frame, not the browser.** Ground, undergrowth, fog, flowers, felt and peeling bark bring programs after the first frame. The page keeps its last picture until they are there, through the `skipped` frame it already knows.
- **Not the workers.** A page's workers taking every core was the other suspect. With the workers as they were, the fix alone brings the longest wait on two cores from 4.6 and 5.9 s to 0.5 and 1.0 s, so their number stays.

## Open Questions

None.
