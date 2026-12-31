# Provisional trial only

Local command at `037c09f62` on `9e7b38d01`. No comparative result yet.
In an isolated copy on CPUs 12–15 with four Cargo jobs, the quick profile
took 66.14 s wall and 100.50 s CPU from an empty target running only the
Japanese maple growth transition test. After changing AR1_PHI in
pipeline/grow/engine.rs from 0.45 to 0.451, `cargo core-test` recompiled
telperion-core and passed both the maple test and the age wire round trip
in 12.83 s wall and 13.75 s CPU, including 3.88 s running tests.
These were setup checks. Quiet pairs, failure propagation and disk comparison
are pending.
