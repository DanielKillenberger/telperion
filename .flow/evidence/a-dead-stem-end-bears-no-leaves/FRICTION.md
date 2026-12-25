# Friction

- 24 Dec 2026: a still of a tree in spring (R5) could not be made with the headless tool, because `build` refuses a fractional age. Only `GrowthSession::drawn(at)` draws one. Cost: about 15 minutes for a scratch renderer. Remedy: an `--at` option on the headless tool that draws through the session.
- 24 Dec 2026: `docs/evidence-retention.md` asks a branch that changes trees for `space_hash` lines, but `crates/telperion-render/examples/space_hash.rs` is gone. Cost: 2 minutes. Remedy: name the tool that replaced it, or drop the line.
- 24 Dec 2026: a close look at a dead stem end needs its position and a free camera; the headless camera aims only at the trunk's axis. Cost: about 10 minutes for a scratch renderer. Remedy: a target point in the headless camera.
