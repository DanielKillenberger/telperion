# Friction

## 26 Dec 2026, 02:01 to 02:30: a narrow compile waits behind another checkout

- Doing: the first compile of the render crate's tests after the flowers' groups were written.
- Slowed by: another checkout held rank "first" with four to six jobs of 6 to 10 GB each, so 0 to 3 GB stayed free and a 6 GB, then a 4 GB compile waited.
- Cost: about 30 minutes of waiting for a job that takes one.
- What helped: `cargo check` asks for 2 GB, ran in between and found every type error in 5 s.
- Would remove it: a note in `docs/heavy-queue.md` that a type check needs 2 GB, so a build is checked first and compiled once.

## 26 Dec 2026, 04:31 to 04:41: a gate started beside a review is thrown away

- Doing: the first half of the gate ran on the head the three reviewers were reading.
- Slowed by: their findings came back first, and an edit under a running gate would fail its compile, so it was cancelled.
- Cost: about 8 minutes of 8 GB of the desk's memory.
- Would remove it: the gate starts when the review says SHIP; a review takes 2 to 4 minutes, a gate 12 to 30.
