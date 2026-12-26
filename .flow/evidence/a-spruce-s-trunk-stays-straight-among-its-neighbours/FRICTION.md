# Friction

- 25 Dec 2026, drawing the accepted spruce: `headless` was called with positional arguments it does not take, which showed only after an 8-minute wait for the card. Checking a drawing command's arguments before queueing it (a `--check` flag that parses and exits) would have removed it.
- 25 Dec 2026, measuring trunks: no public call gives a `GrowthSession`'s skeleton, so the measurement needed a temporary probe in `mesh.rs`. About 5 minutes.
- 25 Dec 2026, drawing the before-and-after pictures: two short picture jobs waited about 15 minutes in all behind a job that held the card alone, at 0 % in use whenever it was looked at. Letting shared jobs in while a `--card` job is not using the card would have removed it.
- 26 Dec 2026, testing the new trees: many tests check a property on one chosen seed, so every change of growth breaks some (a dozen here), and each needs a count over many seeds on master and on the branch. About 2 hours. Tests that count a property over a few seeds would have removed it.
- 26 Dec 2026, the drawing half: `--minutes` without `--card` or `--share` is refused, and the refusal went unseen for 10 minutes.
