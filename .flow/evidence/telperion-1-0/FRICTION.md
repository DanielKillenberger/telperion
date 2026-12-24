# Friction

- **24 Dec 2026, the gate's own tests on a Mac.** `scripts/gate.test.mjs` with three small files beside it took 889 s here, because each case starts git, Python and shell processes. I waited about 15 minutes for four changed lines. Fix: let `gate.test.mjs` share one prepared repository between cases, or name in AGENTS.md which case covers the list of CI jobs.
- **24 Dec 2026, a session stopped with its work uncommitted.** Its limit for two versions of three.js was set before the cherry was added and was red. Finding out whether the tree or the limit was wrong cost about 10 minutes. Fix: commit work in progress with the last test result in the message.
- **24 Dec 2026, the changelog conflicts with every merge.** The rewrite for 1.0 moves every line of "Unreleased", so #361, #362 and #364 each had to be carried over by hand, about 5 minutes. Fix: merge the rewrite soon, or let other pull requests leave the changelog alone until then.
