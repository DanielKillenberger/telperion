## 14 Dec 2026 — R1 ownership mismatch

Initial inspection took about one minute. At ce16eb8c4 the leaf texture allocation is fixed to 512 in crates/telperion-render/src/material_atlas/pair.rs. Neither leaf.rs nor the bake shader can resize that allocation. Studio foliage.rs and forest/batch.rs both give their shadow pipelines only position vertices and no leaf atlas. forest/pass.rs does not exist. Allowing the actual allocation and foliage-only shadow binding paths would unblock R1 without touching sibling shaders.
