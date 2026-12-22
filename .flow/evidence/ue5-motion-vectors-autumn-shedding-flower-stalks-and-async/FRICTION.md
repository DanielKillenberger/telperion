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
