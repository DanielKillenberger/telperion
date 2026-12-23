Next step (2026-12-23 14:05): second review round, gate and pull request for the flower bounds, equal area and `GrowthYearsAhead`. Then, on a second branch:

- f60: the trace shows the engine making its scene-instance and payload buffers bigger (two allocations, 90 ms) and writing every instance again (45 ms). `GPUScene.cpp`, `UpdateBufferAllocations`: the payload buffer grows to the next power of two of the highest slot in use, so this comes when the trees on screen pass such a mark. To test: whether a year swap that frees the old tree's slots before it takes the new ones keeps that mark down.
- f946 and f956: read `raw/tmp/trace946.utrace`.
- The needle steps from `every-library-tree-opens-and-turns-smoothly-in-the-browser` (9ae5ab957), and the twig spec.
