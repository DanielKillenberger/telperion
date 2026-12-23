# Friction

- **2026-12-23, the size of `dist/three.js`.** Master's adapter was 15,970 bytes under a 16,000 ceiling, so any feature crosses it. Fitting the mask in took about 25 minutes and five rebuilds, and it leaves 25 bytes. The owner has never confirmed that ceiling ("the owner confirms or sets it"). A ceiling the owner sets with room for the next feature would remove this.
- **2026-12-23, waiting for `telperion-heavy`.** The first 4 GB build waited about 10 minutes: other jobs and several idle `rust-analyzer` processes held the memory. Stopping idle language servers in finished worktrees would remove most of it. This is a local setup matter.
- **2026-12-23, waiting for the graphics card.** One still of one leaf waited over 8 minutes behind another builder's walk, because `flock` held the card for the whole of its job. Taking the lock per picture would remove it.
