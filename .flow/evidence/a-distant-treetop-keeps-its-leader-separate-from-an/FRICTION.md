31 Dec 2026. A shell safety check rejected a variable output path in the
local test wrapper. Switching to a literal filename inside raw took one
extra command (under a minute). Use a literal filename from the start.

31 Dec 2026. The isolated one-job ci build took over two minutes before
the first baseline trace, including the generation guard. A populated
compiler cache for dependencies would shorten cold builds. Each worktree
still needs its own target directory. Incremental compilation is enabled
for the repeated local probe.

31 Dec 2026. Rebuilding the ci unit-test binary after changing the
diagnostic cost 3m23s even with incremental compilation. The production
edit took another 3m. Keeping repeat measurements together in a single
diagnostic build per arm avoided a separate build per batch. The red
and green production runs stayed separate from the diagnostic.

31 Dec 2026. The generation guard identified two unclassified comparisons
in the fitter, costing about one minute to inspect and classify. Include
the inventory entries when changing a numeric comparison in core.

31 Dec 2026. The first renderer guard in the isolated worktree spent
over four minutes compiling the graphics dependencies. Like the core
build, it could reuse dependency objects through a compiler cache while
keeping its target private.

31 Dec 2026. Starting the preparation script in a subshell lost the
wrapper's raw path. Sourcing it instead cost one command (under a minute).

31 Dec 2026. The browser harness normally sets winter for bare trees.
That changed the base willow step from 414 to 396 triangles versus the
same-curve CPU comparison. Checking triangle counts caught the mismatch
before capture. A request for wood only
still supplies foliage to the step fitter. Two scratch builds passing
the same curve with no foliage to the fitter cost two more minutes.
Reusing the CPU test setup avoids the change of season.

31 Dec 2026. NVIDIA lists eleven idle desktop graphics clients under compute.
Checking the process types took under a minute. The launch check excludes
the inspected desktop PIDs and rejects new compute clients. The shell path
check also required literal server log names, two extra commands.
