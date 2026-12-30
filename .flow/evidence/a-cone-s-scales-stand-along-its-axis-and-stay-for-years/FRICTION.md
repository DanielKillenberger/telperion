# Friction

- 29 Dec 2026, joining master with the dead branches: each branch stayed under the Wasm's ceiling and both together were 6,867 bytes over. Only a full package build shows it, and only after the join. About 15 minutes to find what to save. One sort of byte arrays was 9 KB, and `sort_unstable` on a new type brings such a sort without a word. A check that lists the largest functions a branch adds would have shown it at once.
- 29 Dec 2026, running the drawing tests on the MacBook: 14 to 16 fail there on master too, and some fail by chance, up to half the time while another test draws. Telling those from a real fault took about 40 minutes of repeats on both sides. A list of the tests that need the other card would have removed it.
