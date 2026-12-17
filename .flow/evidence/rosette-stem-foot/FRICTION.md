# Verification friction

17 Dec 2026. Cargo rejected two positional test filters after a 30-second queue wait. Running the filters separately in the same queue scope required another 30 seconds to enter. Put a single filter per cargo test invocation and group commands in the admitted scope.
