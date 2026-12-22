# Friction

## 22 Dec 2026: a stale packaged material hides a fresh bake, without a word

- **Doing:** the first throwaway bake of material graph 5.6 in a staging project.
- **Slowed by:** the plugin's own `Content/Materials` still held the 5.5 assets. `LoadPackagedDefaultAsset` tries the plugin's path first and never the `/Game/TelperionDefaults` copy it had just baked, so every run built a transient material whose shaders never finished, and drew the tree grey. Nothing was logged.
- **Cost:** two UE runs and about 25 minutes, most of it spent suspecting the new `PreviousFrameSwitch` on a texture.
- **Would have removed it:** a warning that names the asset and its graph version when a packaged default is refused.

## 22 Dec 2026: Phase 0's blossom audit undercounted by half

- **Doing:** rewriting the audit as a check in the repository.
- **Slowed by:** the new count of loose flowers on the base (4,849) did not match the spec's (2,341). The old audit worked in metres, where `FMath::ClosestPointOnTriangleToPoint` calls a twig's triangle degenerate and answers with the point itself.
- **Cost:** six UE runs and about 20 minutes to find which of the two was wrong.
- **Would have removed it:** a control in the old audit, such as one flower known to hang free.

## 22 Dec 2026: the shell guard on scratch scripts

- **Doing:** writing small helper scripts and logs in the staging folder on the SSD.
- **Slowed by:** the guard refuses `>` to paths outside the worktree and any forced recursive delete, so each file takes `cat >>` or the Write tool, and a wrong scratch folder stays.
- **Cost:** a few minutes, spread over many commands.
- **Would have removed it:** a scratch path on the SSD that the guard treats as it treats `/tmp`.

## 22 Dec 2026, 12:40: one gate holds the GPU lock for its whole run

- **Doing:** rerunning the tree checks after two fixes. The run needs the GPU for about three minutes.
- **Hindered by:** the other builder's `scripts/gate.py --full` runs inside `flock /tmp/telperion-gpu.lock`, so every Unreal run on the machine waits for the whole gate, most of which never touches the GPU. My queued run hit its own background time limit before the lock came free and had to be started again.
- **Cost:** 27 minutes of waiting so far, from 12:14.
- **Would have removed it:** `gate.py` taking the GPU lock itself, only around the render suites.

## 22 Dec 2026: three hours spent on one or two frames per second

- **Doing:** finding out why the hinge and the two walks run about 1 to 2 fps slower than master, to meet R8's "no loss in any other beat".
- **Slowed by:** the unchanged build alone moves between about 27 and 34 ms a frame from run to run, a spread larger than the effect. No time limit was set beforehand. A message from the host that would have ended the hunt stayed queued, because the session was in one long turn.
- **Cost:** about three hours and dozens of UE runs, without an isolated cause. The host then changed R8.
- **Would have removed it:** a criterion that names the smallest loss worth finding, measured against the spread first, and a time limit on the search.

## 22 Dec 2026: a check that read the switch instead of the scene

- **Doing:** the stills of a bare maple with its shadow in frame.
- **Slowed by:** the tree check said the shadow thins with the crown, but the picture showed a full summer shadow. The check read `GetVisibleFlag()`, the switch the plugin sets. Unreal keeps a hidden primitive in the scene while `bCastHiddenShadow` or `bAffectIndirectLightingWhileHidden` is on, whatever that switch says.
- **Cost:** about 40 minutes and eight UE runs, first spent on suspecting stale virtual shadow pages.
- **Would have removed it:** a check that asks the engine what it draws (`ShouldComponentAddToScene()`), which it does now, and a look at the bare tree's shadow when the pieces were built.

## 22 Dec 2026: benchmark projects with old native libraries

- **Doing:** taking over the two staging projects for the stills and the benchmark.
- **Slowed by:** neither project held the library its name promised. The branch's held one from before #314, master's held one that was not master's build. Nothing in a run's output names the library.
- **Cost:** about 25 minutes for two release builds and the checks, and every earlier timing is unusable for the final table.
- **Would have removed it:** the benchmark printing the library's hash and the commit it was built from.

## 22 Dec 2026: a picture check that could not fail

- **Doing:** checking from pictures that every autumn leaf goes at its own moment.
- **Slowed by:** the first version compared the base colour of two crowns and passed even with a shifted clock, because a missing leaf shows another leaf behind it. The second compared depth and failed on correct trees, because leaves curl with the same clock. Reading a one-channel float target back then crashed on Vulkan.
- **Cost:** about 50 minutes and six UE runs.
- **Would have removed it:** breaking the plugin on purpose before trusting a new check. The check now lays every leaf in its own cell and finds a missing or an extra leaf.

## 22 Dec 2026: a benchmark on a desk that is in use

- **Doing:** the final benchmark, master and branch in turn.
- **Slowed by:** the browser, a video call and the other builder's runs share the GPU. Master's own hinge moved between 22.8 and 32.5 fps in one day. In the first attempt the 1080p run stopped with Vulkan out of memory.
- **Cost:** one discarded attempt and about 40 minutes of waiting for a quiet machine.
- **Would have removed it:** a criterion that compares paired runs and names the spread it accepts. The benchmark script now records what other programs take of the GPU beside each run.

## 22 Dec 2026, 18:00: a queued script holds the GPU lock between its GPU runs

- **Doing:** a tree check of about three minutes on the round 2 fixes.
- **Slowed by:** the other builder's script held `/tmp/telperion-gpu.lock` for the whole script, builds and CPU sums included.
- **Cost:** about 11 minutes.
- **Would have removed it:** taking the lock around each GPU run, not around the script.

## 22 Dec 2026, 18:20: a wall-clock limit on a shared runner

- **Doing:** waiting for the hosted checks on the first head.
- **Slowed by:** `core 3/4` was red on a wind test that allowed 80 ms. It was red on master too, since #314 merged, which I saw only when this pull request went red.
- **Cost:** about 20 minutes to compare ten hosted runs, rewrite the test and prove it, and one more review round.
- **Would have removed it:** a limit that does not read the machine's speed, which the test has now, and a notice when master turns red.
