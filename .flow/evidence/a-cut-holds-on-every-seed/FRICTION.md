# Friction

- **30 Dec 2026, 09:00 to 09:30.** Building the core's tests after each edit. The machine stood at load 60 to 100 with other builders' work, and one build of the test binary took 7 to 10 minutes where it takes about 1.5 alone. Six builds, about 40 minutes of waiting. Would have removed it: a turn at the machine for the build, or a core split so that a test edit does not rebuild every core test.
- **30 Dec 2026, morning.** Asking a unit test of other seeds. Each of the six tests had its seed written in, so I wrote a throwaway module to pass seeds in from outside, and took it out again. About 25 minutes. `scripts/shift-seeds.py` on the branch `tests-can-shift-their-seeds`, which came during the work, does this.
