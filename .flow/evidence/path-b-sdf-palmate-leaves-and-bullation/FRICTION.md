## 14 Dec 2026 — R1 ownership mismatch

Initial inspection took about one minute. At ce16eb8c4 the leaf texture allocation is fixed to 512 in crates/telperion-render/src/material_atlas/pair.rs. Neither leaf.rs nor the bake shader can resize that allocation. Studio foliage.rs and forest/batch.rs both give their shadow pipelines only position vertices and no leaf atlas. forest/pass.rs does not exist. Allowing the actual allocation and foliage-only shadow binding paths would unblock R1 without touching sibling shaders.

## 14 Dec 2026 — serialized renders

The first after capture waited over 30 seconds behind another track's nextest invocation under the shared GPU lock. Prebuilding the test binary outside the lock before running the GPU tests would reduce the wait. The captures stay serialized.

## 14 Dec 2026 — local test fixtures

The first npm test took 123 seconds. Two gate fixture checks failed after Git status exited 128 inside a temporary test checkout. Recheck in a worktree-local temporary directory with fewer workers and preserve the assertions. The setup is local.

## 14 Dec 2026 — mixed storage tests

Two focused tests confirmed the expected 512² leaf storage in three assertions under the protected bark module. This check took about a minute. Allow a test-only change to the leaf part of these totals. The bark layer size and production code stay unchanged.
