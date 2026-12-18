# Verification friction

17 Dec 2026. Cargo rejected two positional test filters after a 30-second queue wait. Running the filters separately in the same queue scope required another 30 seconds to enter. Put a single filter per cargo test invocation and group commands in the admitted scope.

17 Dec 2026. The main workspace verification queued behind three heavy jobs for over four minutes. The independent control build finished first and its first comparison read the main workspace's pre-fix Wasm files, costing 38 seconds. Require both module build timestamps to postdate the fix before comparing. The stale comparison itself confirmed that only Date Palm changed from the old build.

17 Dec 2026. The base archive used to isolate the stem correction lacked three test fixtures read at compile time. Building the age-20 fluting control lost about 30 seconds. Include fn19/protocol.json and the fn9 and fn34 profiles.json files from the same revision whenever archiving core library tests.
