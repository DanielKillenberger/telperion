# Friction

- 23 Dec 2026: the first fetch was refused by the SSH key agent. Cost: one round trip to the host. An unlocked key at dispatch would have removed it.
- 23 Dec 2026: `telperion-heavy` needs systemd, so on macOS neither `status` nor the declared gate command runs. Commands ran directly at four jobs. A macOS branch that only counts jobs would remove it.
- 23 Dec 2026: two node tests fail on macOS whatever the change: `scripts/gift-agent.test.mjs` (macOS adds `__CF_USER_TEXT_ENCODING` to a child's environment) and `src/field/compile.test.ts` (two compiles instead of one on Node 22.23.2; cause not looked for). Cost: 5 minutes.
