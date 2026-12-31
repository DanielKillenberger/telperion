# Friction

- 31 Dec 2026. The protected measurement window deferred the baseline build by five minutes. The shared host had already assigned that time to another measurement. Scheduling this CPU comparison after the window would avoid the pause.
- 31 Dec 2026. The width test file is named mesh_cut_width_tests.rs but registered as mesh::cut::width_tests. Checking its parent module caught an incorrect filter before the run finished, costing a second Cargo invocation. The result records the working filter.
- 31 Dec 2026. The recovered core test build spent three minutes sharing CPUs 0–3 with other processes. Its compiler used about half a CPU during the serial phase. CPUs 8–10 were 78–90% idle in a one-second sample. I moved this build to 8–11 within its four-CPU allowance. Assigning disjoint CPUs at dispatch would avoid the overlap.
