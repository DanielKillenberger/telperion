# Friction

## 24 Dec 2026, 01:05 to 01:17: the first build waited behind other sessions

A build of two example programs, about 3 minutes of work, waited 8 minutes in
`telperion-heavy`: three other checkouts held 8, 8 and 8 GB. Nothing was lost,
because the new code was written meanwhile. What would have removed it: a small
share of memory kept for jobs of 5 GB or less.

## 24 Dec 2026, 01:16: the harness starts rust-analyzer by itself

Editing a `.rs` file with the agent's edit tool starts a rust-analyzer of about
2 GB, outside the queue, on a desktop where none should stay open. Found by its
error report, ended by hand, and the edits went through scripts from then on.
What would have removed it: the language server switched off for this
repository's agents.

## 24 Dec 2026, from 02:50: a 6 GB drawing job waits while bigger ones hold the card

The three.js trial (about 8 minutes of work) and eight stills (about 20 seconds)
waited over 17 minutes each: another checkout's 8 GB drawing job held the card
for its whole 10 minutes, at 0 to 2 % use most of the time. The measurements also
read the checkout, so the leaf branch's new head had to be merged in a scratch
worktree meanwhile. What would have removed it: the card released while a job
only computes, or short drawing jobs let in between.

## 24 Dec 2026, 05:15 to 06:50: the landscape check fails on its base

`npm run test:landscape` stops on a 404 the base has too, and one run under load
also missed the first tree's five seconds. Telling machine and base from change
took two runs of each, and the job waited over an hour for the card. What would
have removed it: the missing file served or no longer asked for, and the check
run where the base is known to pass.

## 24 Dec 2026, 07:06: a web test that needed luck stopped the gate

"files one issue when two report the same gap at once" expected two requests to
overlap. On a loaded desktop the first was done before the second began. The gate
stopped after 20 minutes. Mended here: the test now holds the first report open
until the other has its answer. It still fails when the lock is taken out.

## 24 Dec 2026, 08:20: CI found two faults no narrow run had looked at

The first push failed `render` and `bindings`. A leaf placed on its own was
taken for a shoot in two more places: the light field counted shoots, not
leaves, and the forest no longer built its coarsest shape for the birch. The
drawing half of the gate then found a third. It had waited 40 minutes for the
card without starting; the bindings are in no local gate. What would have
removed it: `npm run test:bindings` (35 seconds) in the gate's first half.

## 24 Dec 2026, 16:00 to 17:52: time limits measured the desk, not the change

At load 25 to 30 four gates of the stack failed on wall time alone and passed
again: the compile test `boundary` (trybuild, 39 s alone, cut at 120 s in a new
checkout, twice), two web tests of the largest trees (limit 60 s), and the Rust
run's 240 s budget (287 s, then 227 s). A face test of the gift page had missed
its 300 ms before. Cost: about 50 minutes. What would have removed it: a budget
in processor seconds, as the drawing half has, and `boundary` compiled in the
gate's build step.

## 24 Dec 2026, 16:20: CI alone knew which words a leaf shader may not use

`tests/conformance.rs` refuses "needle" and "blade" in the shared shaders. No
narrow check runs it, so two pushed branches went red. Cost: about 25 minutes.
What would have removed it: that test, under a second, beside
`every_shader_parses_and_validates` in the checks before any gate.
