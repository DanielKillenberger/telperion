# Friction

- **2026-12-23, first probe.** The page says "foliage" for the default beech before the asked tree is up, so my first run measured the beech. About 3 minutes. The "first picture drawn" mark the species builder asked for would have removed it.
- **2026-12-23, families.** `families.tar.gz` lacks species 136 (it is one of the 191 in the table), and the server stub died on it, which lost 16 runs. About 3 minutes.
- **2026-12-23, no pass timing in the page.** The Studio cannot say what a frame drew or how long each pass took. I wrapped WebGPU from outside (`hook.js`). About 5 minutes; a debug readout would remove it.
- **2026-12-23, one card for probes and stills.** The commands I run here are cut at two minutes and go on in the background, so a build plus a probe is two steps. No minutes lost, only extra turns.
- **2026-12-23, git over SSH.** `git fetch` failed because the key agent did not answer; the GitHub API confirmed master had not moved. 1 minute.
- **2026-12-23, one card, two sessions.** Another session's QA draw held the graphics card at 100 % for about half an hour. My frames took seconds and one run lost its device, so that whole set was thrown away. Nothing on the machine says who holds the card; a lock or a note that a probe can read would have saved it. About 35 minutes.
- **2026-12-23, the browser module's size ceiling.** The new steps put `telperion.wasm` 51 KB over 1,400,000 bytes, found only by the package check. Every sort by a new key adds a copy of the sort. One shared ranking brought it down. About 25 minutes.
- **2026-12-23, the before numbers.** Master moved twice under the work (#322, #326), so the before build and its stills were made three times. About 15 minutes.
- **2026-12-23, the reviewer.** The named reviewer, `gpt-6.3-astra`, is not on this machine's account; the list of targets does not say so until a session fails. The host chose `gpt-6-astra`. 4 minutes.

## 23 Dec 2026, the colour measure needed a control

Doing: making the steps pass the 6 % colour test after review round 2. Slowed by: the test took the plant's light out of pixels it shares with a bright sky, and a hundredth of a pixel's cover is worth there as much as a needle in shade. A plant painted one flat dark colour read 8 % off by itself. Cost: about an hour of shader experiments against partly false numbers. Would have removed it: painting the plant one flat colour first, before believing any difference; the test now stands before black ground, where that control reads 1.6 %.

## 23 Dec 2026, a reversed blade passed five review rounds

Doing: the before and after stills. Every blade of the steps was wound backwards. The colour test passed because its plants are nearly alike on both sides, and master lost its device in Chrome on the trees that showed it, so there was no before picture. Cost: about two and a half hours, part of it tuning the light of blades that faced the wrong way. Would have removed it: a test plant with a dark upper side and a pale underside from the start, and drawing master's stills natively, where it survives.

## 23 Dec 2026, a shader Chrome refuses and the native tests accept

Doing: taking in #332. A `dpdx` landed inside a branch. The native tests, which compile WGSL with naga, passed; Chrome's compiler refused the whole module and drew no leaf. The live run found it within minutes, and the review had not. Cost: about 10 minutes. Would have removed it: a test that compiles every shipped shader with Chrome's rule for derivatives.
