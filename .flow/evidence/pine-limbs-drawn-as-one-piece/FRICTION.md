# Friction

- 2026-12-22, repro and cause: short renders and one-minute CPU surveys waited
  for `telperion-heavy 8` while other builders held memory ("room 7 GB for 8").
  One survey waited from 20:09 to 20:14 for a job that needs far less.
  Cost: about 15 minutes over the evening. Would have removed it: asking for
  the measured need (surveys and single stills run in 3 GB) instead of 8. The
  host set that rule later the same evening.
- 2026-12-22, repro: `examples/headless.rs` frames a whole tree or a preset
  close-up; there is no way to put the camera at a named point on a limb, so a
  throwaway example was written for it. Cost: about 10 minutes.
  Would have removed it: an eye/target pair on `headless`.
- 2026-12-22, all-species check: a still that leaves wood out for want of
  budget looks like a thinner tree, and `headless` does not say so. The missing
  Telperion limbs were found by eye, then traced with another throwaway
  example. Cost: about 40 minutes. Would have removed it: `headless` printing
  `CurveReport`'s scale and overrun, and failing on an overrun.
- 2026-12-22, live proof: the MergeFoundry browser has no WebGPU adapter, so
  the Studio was driven by headless Playwright with Vulkan flags. With several
  builders on the card the page sometimes lost its device or failed the
  screenshot, on the base as on the fix. Cost: about 20 minutes of retries.
  Would have removed it: a WebGPU adapter in the session browser.
- 2026-12-22, final code: `generation_limit_guard` failed after the fix was
  thought done, since no narrow run includes it, and twice more as review
  reworded a bound. Cost: about 5 minutes. Would have removed it: running it
  with the first narrow test (AGENTS.md says before any gate).
- 2026-12-22 23:29, gate: the full gate was killed from outside seconds after
  it left the queue (exit 144), as was another builder's. Cost: none here, the
  commit had just been superseded. Would have removed it: stopping a job by
  its own process id, never by the name `gate.py`.
- 2026-12-22, merge with master: #316 left the Wasm module 591 bytes under its
  ceiling and the fix needs about 800, so time went into byte-saving variants
  until the owner raised the ceiling. Cost: about 25 minutes. Would have
  removed it: raising the question at the first failed package check.
- 2026-12-22, merge with master: `retire_bit_identity` stops at the first hash
  that moved, so all twelve rows had to be printed with a temporary edit.
  Cost: about 5 minutes, at each of two re-pins. Would have removed it: the
  test listing every row that moved, as `fluting_dormancy_tests` does. The open
  spec "Checks that name every fault at once" covers it.
- 2026-12-23, CI: `ffi_smoke`, the C++ harness, failed on the open pull request.
  `scripts/gate.py` does not run it, so neither the desktop nor the MacBook
  gate could have shown it. Cost: about 25 minutes and a second CI run. Would
  have removed it: the gate building `telperion-ffi` and running the harness
  after a core change (25 s to build, a few seconds to run).
- 2026-12-23, the same check: it judged one bough whose margin was 0.14 degrees
  above the bar, while the random part of a limb's stiffness is worth about
  half a degree. Would have removed it: a check that prints its margin.
