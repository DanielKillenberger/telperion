# Friction

- **29 Dec 2026, building the core's test binary.** `cargo test --profile ci -p telperion-core --lib --no-run` with 2 threads took 9 min 19 s on a desk at load 50. A worktree starts with an empty `target/`, so every builder pays this once. More threads, or a quieter desk, would have removed most of it.
- **29 Dec 2026, one try at a smaller module.** Cargo's fat link takes 3 min 48 s and binaryen 1.5 to 2.5 min more, both on one thread, at load 50. Two tries were enough here. The size before binaryen, with names, told the saving to 3 KB and needed only the first.
- **29 Dec 2026, logs in `/var/tmp`.** The command guard refuses a shell redirect to `/var/tmp`, where large outputs should go. Logs went to `raw/` instead. Two minutes.
