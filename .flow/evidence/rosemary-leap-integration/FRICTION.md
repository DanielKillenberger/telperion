18 Dec 2026 — Native gallery compilation and focused checks queued behind the same Cargo target lock for about a minute. A separate parity run then waited one 30 s heavy queue interval. Group CPU checks and launch the prebuilt gallery binary directly under the GPU lock.

18 Dec 2026 — During Tuscan Blue tuning the gallery waited a 30 s queue interval behind both running check groups. One study edit also landed while the Rust test binary still embedded the previous recipe, costing a focused rebuild. Finish recipe tuning before compiling the final fixture tests and run the prebuilt gallery first.

18 Dec 2026 — Round three overlapped a review finding and compilation. Waiting on the CI target lock cost 38 s and the superseded package build was stopped during compilation. Run the red tests together after review, then start package and native verification.

18 Dec 2026 — The highest-shoot probe queued for 20 s behind the initial span tests on the same Cargo target. Include production-shoot coverage with the synthetic regression in the first test run.
