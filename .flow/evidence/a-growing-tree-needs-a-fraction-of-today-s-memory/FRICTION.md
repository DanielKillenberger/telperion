# Friction

- 2026-12-27, first page run on two dev servers: the second checkout linked the first's `node_modules`, so both wrote one Vite cache and React loaded twice. Cost about 5 minutes. What would remove it: a cache folder of each checkout's own.
- 2026-12-27, rebuilding the renderer's Wasm under a running dev server: the page then loads the module under a new address and `landscape-memory.mjs` finds a second, unstarted copy. It failed only at its last read-out, and the run's figures were lost (5 minutes). What would remove it: the script writing its figures before it reads the Wasm sizes.
- 2026-12-27, finding what a pack holds at its highest moment: nothing in the repository says it; it took a counting allocator with backtraces, written by hand (15 minutes). What would remove it: such an example kept beside `geometry_benchmark`.
