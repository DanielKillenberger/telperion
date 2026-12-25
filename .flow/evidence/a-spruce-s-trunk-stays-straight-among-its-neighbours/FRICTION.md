# Friction

- 25 Dec 2026, drawing the accepted spruce: `headless` was called with positional arguments it does not take, which showed only after an 8-minute wait for the card. Checking a drawing command's arguments before queueing it (a `--check` flag that parses and exits) would have removed it.
- 25 Dec 2026, measuring trunks: no public call gives a `GrowthSession`'s skeleton, so the measurement needed a temporary probe in `mesh.rs`. About 5 minutes.
