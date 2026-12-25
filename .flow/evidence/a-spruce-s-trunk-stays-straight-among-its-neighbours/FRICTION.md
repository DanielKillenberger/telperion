# Friction

- 25 Dec 2026, drawing the accepted spruce: `headless` was called with positional arguments it does not take, which showed only after an 8-minute wait for the card. Checking a drawing command's arguments before queueing it (a `--check` flag that parses and exits) would have removed it.
- 25 Dec 2026, measuring trunks: no public call gives a `GrowthSession`'s skeleton, so the measurement needed a temporary probe in `mesh.rs`. About 5 minutes.
- 25 Dec 2026, drawing the before-and-after pictures: two short picture jobs waited about 15 minutes in all behind a job that held the card alone, at 0 % in use whenever it was looked at. Letting shared jobs in while a `--card` job is not using the card would have removed it.
