# Friction · gpu-twig-brush-flex

## 15 Dec 2026 · The length criterion had no model that meets it

Doing: choosing the twig's deformation field. The brief asked wood segment length within 0.5 % from a field `eval_limb` computes from a point and its limb. Three fields were built and measured before it was clear that none can hold real sub-twig segments to that; the lever can be held, the sub-twig cannot. Cost: about ten measurement rounds and a second shader rewrite. Would have removed it: a spec criterion a standalone probe had run first (`AGENTS.md`, "A spec rests only on claims somebody ran").

## 15 Dec 2026 · Leaves mapped to another limb than their twig

Doing: the leaf-on-twig test. 167 of 1,350 oak leaves rode a different limb than the wood they sit on, which nothing showed while twigs were rigid. Fixing the map tripped Laurelin's 80 ms budget (210 ms at first) and took about ten timing rounds on a machine at load 11 to 19 to bring to 43 ms. Would have removed it: a quiet machine, or a budget test that reports its median over several runs.

## 15 Dec 2026 · Stick-like twigs only showed in a close frame

Doing: the GPU proof frames. Every numeric test passed on the rigid turn; the first close frame showed a kink at the twig's foot, and the second showed forks shearing off under the limb contact's kernel. Cost: two more model changes after the tests were green. Would have removed it: rendering one close frame before writing the tests around the first model.

## 15 Dec 2026 · Exact return compared cold with warm

Doing: the renderer test that a brushed tree returns to its rest picture. It failed by 681 pixels for a cause that has nothing to do with twigs: the sun's first map is drawn from other wood than its later ones. Cost: five GPU runs to isolate, one more on the base to confirm. Would have removed it: the cause written down when `studio-limb-contact-poke` first met it.

## 15 Dec 2026 · A shell guard refused an edit script

Doing: rewriting a test through a Python heredoc. The command guard read `>` inside the embedded Rust as a redirect and blocked it. Cost: one retry through the file tools. A local setup matter, reported and not specced.

## 15 Dec 2026 · Two checks no narrow run includes failed at the end

Doing: closing the build. `generation_limit_guard` failed on twenty sites of the new wind code, which no narrow `--lib wind` run touches, and the first full gate stopped after 129 s because the worktree had no `node_modules` (`tsc: command not found`). Cost: about 15 minutes and one wasted gate start. Would have removed it: running the two guards after the first commit, as `AGENTS.md` says, and a gate that names a missing `node_modules` before it builds.

## 15 Dec 2026 · The gate cannot pass on this base

Doing: the full gate before review. Its one failure, the forest's 14-draw-call test, fails identically on the untouched base, so no change of this spec can turn the gate green. Cost: one base rebuild of the forest test and a 20-minute gate whose verdict was decided before it started. Would have removed it: a base that passes its own gate, or a gate that names failures already present on the merge base.

## 15 Dec 2026 · A guard written for one finding cost two more rounds

Doing: answering the security pass's overflow finding. I added a guard with a factor of four for safety, both reviewers refused it for dropping brushes single precision still holds, and I then wrote a decline on a claim about the capsule's products that reading `apart_sq` showed to be wrong. Cost: two review rounds, one full gate stopped after it had started, about 35 minutes. Would have removed it: reading the kernel's arithmetic line by line before choosing the guard's condition.

## 15 Dec 2026 · A red run needs its own worktree

Doing: showing each review fix's test red on the commit before it. The command guard refuses writing a committed version back over a working file, so each red run was a fresh detached worktree with its own target directory. Cost: six runs at 60 to 90 s of build each. Would have removed it: a `scripts/red.py <sha> <test>` that keeps one such worktree and target warm. A local setup matter in part (the guard), a missing script in part.

## 15 Dec 2026 · Live pixel counts I could not reproduce

Doing: writing the live Studio run into the result. The counts in my notes came from a tolerance I had not written down, and a recount of the same stills gave other numbers. Cost: about 10 minutes recounting and finding that 2,518 differing pixels were one panel tile. Would have removed it: `raw/live-brush.mjs` printing its own counts with the metric named.

## 15 Dec 2026 · After one failure the gate runs no suite

Doing: the full gate on the reviewed head. `gate.py` reruns the last failed set first and stops when it fails again; that set held the forest test that fails on the base, so `--full` ran five tests and none of this head's suites. Cost: one gate start and ten minutes before I read why. I set `target/gate/failed-run` aside and ran again. Would have removed it: `--full` ignoring the failed-run record as it ignores the receipts, or the gate saying in its last line that the suites did not run.
