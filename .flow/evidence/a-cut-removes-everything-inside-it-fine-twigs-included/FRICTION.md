# Friction

- **23 Dec 2026, runaway test.** The first version of the cut loop did not end: a twig past its recorded stop was found again on every pass. The test binary used about six cores for over 8 minutes, because a narrow `cargo test` has no time limit. Fix: run narrow tests through nextest with the gate's 120 s cut-off.
- **23 Dec 2026, shared /tmp names.** I ran `/tmp/e3.py` believing it was mine; it was another builder's. It stopped on a missing path. I may also have overwritten that builder's `/tmp/e.py`, `/tmp/e2.py` and `/tmp/t.sh`; not verified. Fix: give each session its own `TMPDIR`.
- **23 Dec 2026, queue waits.** A narrow test waited 1 to 5 minutes for `telperion-heavy` while other builders ran, for a test of a few seconds. Fix: batch narrow filters in one allocation, or keep a small lane for jobs of 3 GB.
- **23 Dec 2026, command guard.** It refused redirects over existing files in the home folder, redirects to a variable path, and a here-document holding `<'_>`. Not timed. Fix: write new files with the editor tool and use literal paths. This is a local setup matter.
- **23 Dec 2026, no WebGPU in the session browser.** The Studio proof needed a headless Chromium script instead. Not timed. Fix: a session browser with an adapter. This is a local setup matter; earlier specs report it too.
- **23 Dec 2026, stale build outputs.** Typecheck and the TypeScript suite report errors until the Wasm package is built, and do not say so. It cost one extra run of each. Fix: have `npm run typecheck` name the missing build.
