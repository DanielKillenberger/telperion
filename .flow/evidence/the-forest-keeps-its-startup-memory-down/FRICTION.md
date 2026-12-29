29 Dec 2026. A WebAssembly build was interrupted under load after about
two minutes. Reusing its target directory and reducing compilation to
two jobs produced the probe. The first two browser turns waited roughly
a minute each for the shared card. Keep the two-job build and arrange
a quiet slot for any timing decision. No change to product behaviour.

29 Dec 2026. The next comparison waited over nine minutes while a
drawing gate held the card and other tests waited. Build the browser
and native binaries before the reserved time and keep paired runs
under the same lock for the comparison. A first candidate launch
missed two static page assets. Reject that run and copy both assets
alongside the next test build.

29 Dec 2026. The package test and typecheck hooks started unrelated
WebAssembly builds during the first review fixes. Stopped both after
about half a minute combined. Use the local Vitest and TypeScript
binaries directly when the required modules are already built.
