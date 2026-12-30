---
id: a-session-hands-out-the-tree-it-draws
title: A session hands out the tree it draws
---

## Goal

A Rust program that draws its own bark and leaves needs the grown `Tree`. `mesh::GrowthSession` returns meshes only, so a tree that was cut, or grew beside a wall, cannot be had without them. And `generation_limit_guard`, which every Rust or shader edit runs, fails on Windows. Both points come from GitHub issue #410.

## Acceptance Criteria

- **R1:** `GrowthSession::tree(at)` returns the `Tree` that `drawn(at)` builds its meshes from: with the session's cuts and occluders, at the same dates, refused by the same error at any other.
- **R2:** Wood, leaves, flowers and prickles built from the returned tree equal those of `drawn(at)` to the bit: after a cut beside a wall, in summer and in the winter after, two years on, and for a palm, whose frond bases are hung on after it is grown. Without cuts the tree equals the one `mesh::drawn_with_tree` returns.
- **R3:** The pipeline's stages stay private. No mesh is built to answer `tree`. (Replaced by R7.)
- **R4:** `docs/native-entry.md`, `docs/pipeline.md` and the changelog name the call.
- **R5:** `generation_limit_guard` compares its paths with `/`, whichever way the system parts them.
- **R6:** Every other test, script and reply that compares or states a repository path in the same way does so too. `[inferred]`: a reply counts where a test compares it.
- **R7:** (replaces R3) The pipeline's stages stay private. `tree` builds none of the tree's meshes. A palm's dressing still builds one leaf to measure how long it is, as it always did; it stays (host, 30 Dec 2026), since it is one leaf and not the tree's wood and foliage.

## Boundaries

- No Windows job in CI, and no promise that the crate's tests pass on Windows.
- Nothing for C, npm or Unreal.
- No tree and no mesh changes.

## Decision Context

What the issue says, checked on c387e08cc:

| Claim | Found |
| --- | --- |
| the session returns meshes but no `Tree` | true; `tree_at_season` is `pub(crate)` |
| `docs/native-entry.md` describes `growth::settle(&state, at) -> Tree` | no longer: #416 took it out. Nothing in the repository names it |
| `pipeline::growth` is `pub(crate)` | true, and it holds something else today: the leaf and shoot dates of `mesh_with_growth` |
| the guard compares native paths with the inventory's `/` | true by reading. Not run on Windows here: there is no such machine. A Windows path given to the comparison fails before and passes after |

- **`tree(at)`, with a date, and no second call for summer.** `drawn(at)` takes one, and a tree without a date could not be the tree of those meshes. A tree in full leaf is `tree` at a date in summer. A whole age is summer unless the family moves it by `/bloom/displayPhase` or `/bloom/seasonAdvance`: the Yoshino cherry's is its blossom time.
- **The tree is dressed.** `tree_at_season` alone lacks what is put on a grown tree before it is drawn: a palm's frond bases and rachises, and the seats of flowers on old wood. The pipeline does this in the first half of `from_tree`, which now has a name, `dressed`; both `from_tree` and `tree` call it.
- **Why not `drawn_with_tree(at)`**, which would return both: a caller that draws its own would pay for meshes it throws away. Measured once on trees of ten years cut at half height, on a busy machine: 0.4 to 2.2 ms for the tree, 21 to 34 ms for `drawn`.
- **Paths elsewhere.** Two more had the fault. `tune promote` lists the tests that name a preset, and its test compares them with `/`. `scripts/ci-key.test.mjs` looks up crates and files by paths that Node joins with `\` on Windows, so there its first check would find no crate and pass without looking. The tests of `tune look` and of the harness's pictures compared text where they now compare a path.
- **Left alone:** the digest in `crates/telperion-maker/build.rs` hashes file names as the system writes them, so the same sources have another digest on Windows. It compares no paths, and it says which build measured, which is another one there.

## Open Questions

None.
