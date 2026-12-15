# Friction: `multistem-and-caudex-trunk`

## 2026-12-15 — node-level tests passed while the drawn bole was wrong

Doing: final stills of the swollen bole. The node radii followed the bell and every test passed, but the still showed a fat shoulder and a crease at the crown's base. Cause: `surface/samples.rs::girths` eases every fall of radius over two radii, so the drawn girth lagged the bell by about a metre. Cost: about 45 minutes and three render rounds, including a wrong first guess (too few rings). Would have removed it: asserting on `mesh::build(..).curve` from the start, which the test now does; a one-line note in `docs/pipeline.md` that a node's radius is not the drawn girth.

## 2026-12-15 — shell hook refuses heredocs that contain Rust

Doing: scripted multi-file edits through `python3 - <<EOF`. The `dcg` hook reads `>` inside the heredoc's Rust text (`->`, `>=`, closures) as a shell redirect to a dynamic path and blocks the command. Cost: three blocked commands, about 6 minutes, each redone with the Edit tool. Local setup, reported only.

## 2026-12-15 — two review rounds inside the bole's own machinery

Doing: review rounds 1 and 2. Both found edge cases in what the swelling added (the bole's end, the extra rings, the eased hold), on trees no test grew: a one-year seedling and a sprout a hair long. Cost: two rounds, about two hours. Round 2 was answered by deleting, not adding: the bole's end is whole segments (no interpolation, three limit sites fewer) and the hold is never swollen. Would have removed it: running every drawn-curve assertion on a seedling and a just-born stem from the first build.

## 2026-12-15 — a third round on the same finding

Doing: review round 3. S1 (a newborn stem drawn past its collar) came back a third time, on a thinner seedling. Rounds 1 and 2 had answered it in the drawing. Cost: one more round, about 25 minutes. The cause was upstream: the stem was born at its full swelling. Would have removed it: asking after round 1 what must vanish with a stem's share, not where the drawing showed it.
