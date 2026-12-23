# Friction

- 23 Dec 2026: the first fetch was refused by the SSH key agent. Cost: one round trip to the host. An unlocked key at dispatch would have removed it.
- 23 Dec 2026: `telperion-heavy` needs systemd, so on macOS neither `status` nor the declared gate command runs. Commands ran directly at four jobs. A macOS branch that only counts jobs would remove it.
- 23 Dec 2026: two node tests fail on macOS whatever the change: `scripts/gift-agent.test.mjs` (macOS adds `__CF_USER_TEXT_ENCODING` to a child's environment) and `src/field/compile.test.ts` (two compiles instead of one on Node 22.23.2; cause not looked for). Cost: 5 minutes.
- 23 Dec 2026: 17 `telperion-render` tests fail on this Mac's GPU at the base too, so the gate cannot go green here and leaves no receipt for the suite. Cost: 8 minutes to run them on the base and compare. A list of the tests known to need the desktop's card, or tolerances measured on Metal, would remove it.
- 23 Dec 2026: the SSH key was refused twice more, before taking in master and before the push. Same remedy as the first entry.
