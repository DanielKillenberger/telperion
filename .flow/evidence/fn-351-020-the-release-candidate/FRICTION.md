# fn-351 friction

## 13 Nov 2026 13:30 Zurich: a desk freeze inside the gate is counted as test time (Opus, gate-5 diagnosis)

- Doing: placing the two time-outs of the phase-top gate (`walks a_walk_between_species_changes_the_tree_by_degree`, `packed_leaf every_station_stands_inside_its_box...`).
- What hindered: the yield watcher froze the gate's scope (cgroup freeze) from 12:15:53 to 12:16:59, 66 s, and both tests were running then (12:15:47 to 12:17:47 and 12:15:25 to 12:17:45 in the gate's junit). nextest's per-test clock keeps counting through a freeze, so 66 s of the 120 s and 139 s cut-offs went to the freeze. Alone, with no PAUSE inside, the two take 25 s and 48 s on the merged branch and the same on all three parents. The same freeze hit one of my own alone-timings (fn-361's packed_leaf: 276 s wall, 98 s CPU, PAUSE 13:10:04 to 13:13:42), which had to be rerun.
- Cost: about 15 minutes to place two time-outs that were not regressions, and one gate red for nothing.
- What would remove it: `gate.py` reading the yield log for its own run window and marking any time-out whose window holds a PAUSE as "frozen, rerun" instead of a failure (or rerunning those tests first, as it does for failures), or the watcher pausing nextest's clock (unknown whether nextest offers this). A local-machine matter in part (the watcher is the owner's setup), so the host decides whether it is specced.

## 14 Nov 2026 07:00 Zurich: a still depends on the renderer's frame history (Opus, bark-distance evidence)

- Doing: reproducing `bark_distance`'s oak numbers in a scratch example (`examples/bark_distance_frames.rs`).
- What hindered: one extra Bare draw before the test's clay draw moved the 2x mask from 4,150 to 4,049 pixels and the 4x reading from 6.0038 / 16.25 to 5.9570 / 16.00; the same still drawn twice is byte-identical, so the state the renderer carries between frames (sun's map, wood surfacing) changes what a later frame draws. Matching the test needed its exact draw order.
- Cost: one rebuild and rerun, about 3 minutes.
- What would remove it: a doc line on `render` naming which renderer state carries from one still to the next, or a reset a measuring caller can call; the host decides whether it is specced.

## 14 Nov 2026 09:20 Zurich: measuring one budgeted test the gate's way needs gate.py's private steps by hand (Opus, native peak)

- Doing: measuring the six over-budget tests' peaks the way `scripts/gate.py` does, filtered, without running the full gate.
- What hindered: the gate's per-test time-outs live in a tool config `gate.py` writes to `target/gate/budgets.toml` at run time; a filtered `cargo nextest run --profile gate` without it cuts every test at the profile's 120 s, so `flowers_cross_the_binding...` (budget 239 s) timed out and its peak was lost. The runner, `GATE_REPORT` and the tool config each had to be read out of `gate.py` and set by hand. Also: the brief named `.flow/evidence/fn-351-the-release-candidate/`, which does not exist; the spec's directory is `fn-351-020-the-release-candidate`.
- Cost: one 7-minute run whose sixth test was lost, plus about 10 minutes reading `gate.py`.
- What would remove it: a `gate.py --only <filterset>` (or `--measure`) that runs a named set through the same runner, tool config and report, and prints each test's peak and time against its budget.
## 14 Nov 2026 10:00 Zurich: the film's bounds pass builds every walk a second time (Opus, L5 film re-render)

- Doing: re-rendering the README film (`examples/film`, `release.json`) on the candidate for L5.
- What hindered: the film builds every tree once for the person's bounds (`film/bounds.rs`) before it builds them all again to draw, so a five-frame probe of segment 0 cost 55.7 min wall (bounds pass 3,289 s, of it Laurelin to Telperion 1,976 s). fn-310's bounds file could not be reused: it lives in another checkout's ignored `raw/` and the engine has changed since. Also, the brief's path `.flow/evidence/fn-351-the-release-candidate/film/raw/` does not exist on this branch (the spec's directory is `fn-351-020-the-release-candidate`), and a `raw/` one level under `film/` is not covered by `.gitignore`'s `/.flow/evidence/*/raw/`; the frames went to `fn-351-020-the-release-candidate/raw/film/` instead.
- Cost: about 55 minutes of queue time spent before the first full-film frame, and about 5 minutes finding an ignored path.
- What would remove it: the bounds pass kept with the build it measured (the drawing pass reusing its trees, or the bounds written while drawing in a two-pass order), and the brief naming the spec's evidence directory as it is on the branch; the host decides whether either is specced.

## 14 Nov 2026, the renderer's surface removal (render-off-thread worker)

- Doing: the native headless stills before the change (`headless --preset oregon-white-oak --seed 42`) through `telperion-heavy 12 --gpu 2`.
- What hindered: the job waited about 25 minutes in admission with no line I could see. I had piped it through `tail -2`, which holds the queue's "waiting" lines until exit. Another session's `film_grow laurelin` held the room, so a 12 GB claim could not start.
- Cost: about 25 minutes of wall time.
- What would remove it: claim what the job needs (the oak fits in 4 GB) and never pipe a queued job through `tail`. This was my own mistake, not the queue's.

## 14 Nov 2026 12:36 Zurich: every build and narrow test waits on a full queue (Fable, oak sapwood by size)

- Doing: building the base probe and running the girth unit tests for the oak's sapwood rows by tree height (OAK-SAPWOOD-BY-SIZE.md).
- What hindered: five heavy jobs of other agents held the queue (a full gate, two `--example early` builds, a film and a frames run), so at `TELPERION_HEAVY_RESERVE=8` the room stood at 0 to 2 GB; an 8 GB probe build waited 8 minutes without starting and was requeued at 4 GB, and a 3 GB `cargo test -p telperion-space --lib` waited beside it.
- Cost: see the closing line of this entry in OAK-SAPWOOD-BY-SIZE.md, "What was not run".
- What would remove it: a small-job lane in `telperion-heavy` (a compile or a unit test under 4 GB admitted against its own small reserve), so a narrow check never queues behind a gate.
## 14 Nov 2026 13:10 Zurich: the queue froze under the old-oak runs (Fable, oak sapwood by size)

- Doing: growing the oak to 80, 120, 200 and 300 with its new rows (`oak-sapwood/job-a.sh`, `job-b.sh`), admitted at 12:47 after a 20-minute wait.
- What hindered: every `telperion-heavy-*` scope read `cgroup.freeze` 1 from about 13:00 (the yield watcher, the owner at the machine). Seed 1007 at 300 stood at 16 min 47 s of CPU and 4.1 GiB, seed 1007 at 80 at 48 s, both asleep. A third job, the narrow tests that read the oak, was killed at its 4 GB cap inside `cargo test -p telperion-space --lib` and then waited for 8 GB.
- Cost: the old oak's measures on every seed, and the search for the oak's moved pins, were not finished inside the two hours (OAK-SAPWOOD-BY-SIZE.md, "What was not run").
- What would remove it: nothing in the repository; the pause is the owner's. A line from the watcher when it pauses and resumes (a file the queue's waiters print) would have told the run at once instead of after a look at `cgroup.freeze`.
## 14 Nov 2026 12:40 Zurich: a 20 s measurement waited ten minutes and more for the queue (Fable, Two Trees time)

- Doing: timing one Laurelin build at 80 (`early three laurelin 80 7 cycle`, 8 GB asked) to split the film's grow segment.
- What hindered: five heavy scopes ran at once (a full gate, a frames sweep, two other measurement loops); the queue showed room of -10 GB for 8, so the run sat from 12:29 and its seconds, taken beside a full gate at load 20 to 30, are noisy.
- Cost: over 10 minutes of waiting for one 20 s run; every later before/after run pays the same.
- What would remove it: nothing in the repository; the host staggering measurement dispatches so that timed runs do not share the desk with a full gate.

## 14 Nov 2026 13:45 Zurich: the desk at load 112 froze the measurement it had just admitted (Fable, Two Trees time)

- Doing: the before/after runs and the narrow tests for `begin_whole`, queued as one 8 GB batch and one 4 GB batch.
- What hindered: the queue showed room between -15 and 3 GB from 12:50 to 13:37, with four scopes holding claims (a full gate, two measurement loops and a frames sweep frozen since 09:35 on 36 MiB of its 6 GB claim). The 8 GB batch was admitted at 13:37 at load 67 and its scope was frozen by the watcher within minutes; at 13:44 the load was 112, most of it another project's test suites outside the queue. A waiting job cannot be told from a frozen one except by `systemctl --user status`.
- Cost: about 55 of the task's 120 minutes waiting; three queued jobs stopped and re-queued to ask for less.
- What would remove it: a local matter, reported and not specced: timed runs need a desk that is not running another project's suites. In the repository, `telperion-heavy` could print "frozen" for its own scope, and a frozen scope's unused claim could stop counting against the room.

## 14 Nov 2026 15:25 Zurich: a three-minute test took thirty, frozen for twenty-six (Fable, Two Trees time)

- Doing: `every_preset_grows_the_same_tree_again_and_on_any_cores`, admitted at 14:58 on the host's word that the desk was free.
- What hindered: the scope was frozen 18 s after it started, at load 30 to 42 from another project's suites, and thawed at 15:24. The test reports 1,815 s.
- Cost: 26 minutes, and the timed runs behind it started half an hour late, at load 7 to 15 instead of under 4.
- What would remove it: as the 13:45 entry; a test's own clock cannot tell a freeze from work, so a gate budget read during a freeze would fail a healthy test (the 13 Nov 13:30 entry is the same thing).
## 14 Nov 2026 12:28 Zurich: the first build sat frozen behind a tree grown outside the queue (speed round 2)

- Doing: the first build of `early` in the new `speed2` worktree, through the queue (`telperion-heavy 4 --threads 4`), admitted at 12:22.
- What hindered: the yield watcher froze every queue scope at 12:21:59 (`PAUSE (cpu 7 cores)`) and held them: a `target/ci/examples/film_grow laurelin 7 1 80 split` was running outside the queue at 2.2 cores beside a `walk_leaves` test binary run directly, which with the desk's own two cores stays over the watcher's four. The build had 2.4 CPU seconds after six minutes. `perf` is not installed either; the profile is taken with `samply` (present) and counts with `count.py` beside this file (`perf_event_open`, user-space instructions and cache misses).
- Cost: 6 minutes at the time of writing, the whole of the round's work so far; reading the grower's source filled it.
- What would remove it: every long tree run started through the queue, so the watcher counts it as the queue's own and not as the desk's; or the watcher naming the foreign process in its PAUSE line.
## 14 Nov 2026 12:39 Zurich: seventeen minutes in the queue bought fifteen seconds of build (speed round 2)

- Doing: the same two builds (the `early` example, and a second with line tables for the profile), both admitted, both frozen.
- What hindered: the watcher thawed the queue once, 12:33:46 to 12:34:01, and froze it again (`PAUSE (cpu 13 cores)`). The foreign load since 12:22 has been other sessions' work started outside the queue: `film_grow laurelin`, `catalogue_identity` test binaries from the `count` and `spruce` worktrees at two cores each, `walk_leaves` and `walk_sizes` from `cand`, a `node conformance/gate.ts`, and the vault's indexer. Each needs only to hold the desk over four cores for ten seconds in any minute to keep every queued job frozen, so the sessions that use the queue wait on the sessions that do not.
- Cost: 17 minutes of a two-hour round with no profile and no base binary yet; the time went to reading the grower and writing the measurement scripts (`count.py`, `speed2-ab.sh`, `speed2-ab.py`).
- What would remove it: the watcher counting only the owner's own work as foreign (the desktop session's cgroups), not other agents' test binaries; or every agent's cargo runs going through the queue, as this round's do.
## 14 Nov 2026 13:21 Zurich: no profiler on the desk, and the queue full of claims (speed round 2)

- Doing: the profile of the oak at 40 on one thread, then the first candidate's build.
- What hindered: (1) `perf` is not installed, and `samply` (0.13.1) cannot profile here: with the machine's 32 cores its buffers pass the 516 kB `perf_event_mlock_kb` (`mmap failed`), and pinned to one core it records no sample of the child. A sampler had to be written (`sample.py`: `perf_event_open` on the child's cycles, one 64-page ring, `llvm-symbolizer` for the names; `sample_report.py` reads it). It has no call chains, since the binary has no frame pointers, so `malloc`'s share cannot be laid at its callers. (2) The queue's room: eleven jobs of other sessions queued or running, 14 to 17 GB claimed against 16 to 24 GB available under the 8 GB reserve, so a 4 GB claim found no room from 12:57 to past 13:21; a 2 GB claim for the oak at 40 alone (its peak is 0.15 GB) was admitted at once, twice. (3) The same binary on the same tree took 1.48 s at 12:48 under the desk's load and 0.95 s at 13:11 pinned to a core: seconds cannot carry a 3 % verdict today, so each change is read in user-space instructions (`count.py`), beside the seconds.
- Cost: about 25 minutes (13 on the sampler, 12 waiting on admissions that were then withdrawn and repacked into one job).
- Done about it: every candidate is a patch against the base, and one admission builds each on its own and reads each against its base (`speed2-build.sh`), so the round needs two admissions, not ten.
- What would remove it: `perf` installed, or `kernel.perf_event_mlock_kb` raised so `samply` runs; a profile build with frame pointers kept beside the `ci` one; and a queue that admits by measured peak, as fn-368's FRICTION.md already asks.
## 14 Nov 2026 13:44 Zurich: the round's builds never ran (speed round 2)

- Doing: waiting on the one admission that builds the six candidates and reads each against the base (`speed2-build.sh`, queued 13:21 at 4 GB).
- What hindered: the queue has been frozen since 13:10:59 (`PAUSE (cpu 7 cores)`), 33 minutes at the time of writing, and thawed for about 12 minutes in the hour before that. The desk's load average stood at 62 at 13:37, 76 at 13:40 and 118 at 13:43, from another repository's test suite (`node --test`, `oxlint`, the vault's indexer) and a `scoreboard-probe` run directly; available memory fell to 10 GB against 17 GB of queue claims.
- Cost: the round's verdicts. In 82 minutes the queue gave this round one base run with counters, one sampled run, and two builds of the base; no candidate has been compiled.
- Done about it: the round returns early with its profile, its ranking and the candidates as patches (`SPEED-ROUND-2.md`, `speed2-candidates/`), and the one command that builds and reads them all, as this file's rule asks of a build stopped by a known inefficiency.
- What would remove it: a measurement window the owner grants (the watcher paused, or the other repository's suite held, for the twenty minutes six builds and their reads take); the fixes named at 12:39 and 13:21 above.
## 14 Nov 2026 16:00 Zurich: no quiet core for a verdict in seconds (speed round 2, second part)

- Doing: the round reopened at 14:52: six candidates built and read, five proved alone, the kept four timed against the base.
- What hindered: the queue froze again from 14:55 to 14:57 and from 14:58 to 15:24 (26 minutes, `PAUSE (cpu 15 cores)`), and from 15:46 to 15:48; outside the freezes the desk stood at a load of 4 to 9, so pinned runs of one binary spread by a third (the base on one thread, 0.97 to 1.41 s over 20 runs). The ruling's bar of 3 % in median seconds over five runs cannot be read cleanly from one batch at that spread: the tip's four one-thread batches read 2.8 %, 5.1 %, 4.9 % faster and 6.3 % slower, its four-thread batches from 5 % slower to 6 % faster.
- Cost: about 30 minutes frozen of the 68 the second part took, and a four-thread verdict that stays open.
- Done about it: verdicts carried by instructions and cycles, which the load does not move, with every batch's seconds given beside them (`SPEED-ROUND-2.md`, "Measurements").
- What would remove it: a measurement window with the desk at a load under 1, or an isolated core (`isolcpus`) kept for timings.
## 14 Nov 2026 09:10 Zurich: the release checks have no script of their own (Opus, release checks L3)

- Doing: finding the commands for fn-237 R2's checks (harness timing, the field against 0.1.4, sizes, docs, version) on the candidate.
- What hindered: no file lists them with commands. They are spread over fn-198 task 9's text, fn-259 `RELEASE.md`, `docs/gpu-tests.md` (the `frames` probe and `gpu-row.mjs`), and fn-352's scoreboard (`wasm.mjs`, `wasm014.mjs`). The scoreboard's `wasm.mjs` sets `family.fidelity`, which fn-367 retired, so it is refused on the candidate and needed a one-line scratch copy. `every_pipeline_within_2_5_s_cold`, the cold probe `docs/gpu-tests.md` still names, no longer exists (the GPU grower is gone), and the doc was not updated. The 0.1.4 package was found already unpacked in the session scratchpad from 11 Nov.
- Cost: about 20 minutes of reading before the first run.
- What would remove it: one `scripts/release-checks` entry (or a section in `docs/gpu-tests.md`) listing each check, its command and its bar, kept current when a probe is retired; the host decides whether it is specced.

## 14 Nov 2026 09:12 Zurich: a GPU row inside the queue holds its memory while it waits for the card (Opus, release checks L3)

- Doing: the cold `frames` rows (`gpu-row.mjs` inside `telperion-heavy 6 --gpu 2`), while `npm test` waited for 8 GB.
- What hindered: `telperion-heavy` admitted the row's unit at 09:07, then `gpu-row.mjs` waited for the three other heavy units (a codex review, the film probe, another worktree's gate) to end. The idle unit's 6 GB counted as claimed, so `npm test` sat at "room 0 GB for 8" behind a job that was itself only waiting. I stopped the row job at 09:12 to let the test run first.
- Cost: about 5 minutes of both jobs waiting; the cold rows moved after `npm test`.
- What would remove it: `gpu-row.mjs` waiting for an empty queue before `telperion-heavy` admits it (a pre-admission wait, or `telperion-heavy` not counting a unit that carries the `.row-waiting` marker as claimed); the host decides whether it is specced.

## 14 Nov 2026 10:06 Zurich: the cold rows wait for an empty queue that other sessions keep filling (Opus, release checks L3)

- Doing: the cold `frames` rows, queued again at 09:35 after `npm test` and the Wasm timings.
- What hindered: `gpu-row.mjs` starts only when no other `telperion-heavy` unit runs. Since 09:35 the queue has held, in turn, the film probe (from 09:03), the host's `gate.py --full` (from 09:39) and a film cut (from 09:59). Each new unit is admitted beside the waiting row, so the row's start moves with every one.
- Cost: 30 minutes of waiting by 10:06, still waiting; no agent time beyond checking.
- What would remove it: a GPU row holding a place in the queue (new heavy units wait behind a waiting row), or the host scheduling the release checks in a quiet window; the host decides.
- Update, 16:01: the rows ran in bursts between other units. The first started at 11:16 after 101 minutes of waiting. The second Telperion row then waited from 12:07 to 15:58. Each row runs for seconds to a minute, but the 24 rows took 6.5 hours of wall clock. Laurelin's third row is invalid because GNO's model worker came onto the card during it.

## 16 Nov 2026, leftover wait loops after the counts probe (recorded by the host)

The counts probe's worker waited on its queued runs with loops built on `pgrep -f`, whose pattern also matched the loop's own command line, so the loops outlived the runs by about half an hour and sent three late notices. Cost: no compute to speak of, three needless wake-ups of the host. `telperion-heavy --help` also fails on this desk (`line 18: $1: unbound variable`), reported by the site-call worker; a local setup matter for the owner, not specced. What would remove the first: workers wait on the job's own exit (the queue's return), never on a process search.

## 19 Nov 2026, 00:13, the flat shoot's instruction bar read through the tree's digest (flat-shoot worker)

Doing: stage A's A/B of instructions, oak at 40, seed 1001, switch off against on. Hindrance: the `members` example ends by formatting every phytomer for `tree_digest`, and its float formatting and SipHash were 28% of the on run's samples; with the digest in, on/off read 0.469, without it 0.545. SHOOT-REPLAY's R4 base, the `plain` process at 15.285e9, appears to carry the same digest (the off run here is 15.405e9 with it and 7.000e9 without), so the design's projected 0.30 rests on a denominator about twice the growth and settle. Cost: about 10 minutes and one rebuild. What would remove it: a timed mode in every example that counts instructions (here `MEMBERS_TIMED`), and R4-style projections taken against it.

## 19 Nov 2026, 00:49, stage B's runs and a node a unit in the plan (flat-shoot worker)

Doing: stage B's field bar and the site call. Hindrances: (1) the shell guard refuses a redirect to a path built from a variable and any `rm -rf`, so loops writing `raw/.../$name.txt` had to move into committed scripts (`flat-threads.sh`, `flat-site.sh`); about 5 minutes over three refusals. (2) `site-call.mjs` on `fn-351-sitecall-probe` fails on a cold count of 0 (`Math.min` of an empty list in `summarise`), so every row runs one cold build nobody asked for; 2 minutes to find. (3) The oak's field bar needed four diagnostic runs to learn that the leaf plan bears on any twig node whatever its girth, which a node a unit turns from one phytomer into a whole unit; about 15 minutes. What would remove them: the guard allowing redirects under a repository's ignored `raw/`; the script taking a cold count of 0; the plan's bearing rule written down beside section 9's design.

## 19 Nov 2026, 01:11, the site call's off runs killed by the queue's cap (flat-shoot worker)

Doing: the site's call in Wasm, every preset, through `telperion-heavy 4`. Hindrance: five off rows (spruce, telperion, laurelin) left no line; `flat-site.sh` kept only the JSON lines, so the cause showed only on rerun: laurelin off at 5678 is killed at the 4 GB scope (exit 137) and needs 8. Cost: about 15 minutes of reruns. What would remove it: the site script's runner keeping stderr per row, and the long presets run in an 8 GB scope from the start.

## 19 Nov 2026, 01:52, the kinds probe's whole-pass parts read as scans (flat-ages worker)

Doing: job 1 of FLAT-SHOOT-AGES.md, cutting the members' bookkeeping without changing the tree. Hindrance: FLAT-SHOOT-KINDS.md timed `balance: retire`, `sketch: frame members` and `sketch: deposit members` as whole parts, and its reading put their cost on scans over every record. Built to that reading, the scans were cut (lists visited 3,701 of 7,465 a year at age 39 on the oak) and the parts barely moved: framing stayed at 0.016 s, since it already framed each member once and the cost is `lateral`'s own work per new member; `stand_members` fell only from about 0.017 to 0.015 s, since what is left is moving and standing the 7,600 records let go a year, about 400 bytes each. Cost: about 15 minutes and three rebuilds, then a temporary counter to find it. What would remove it: a probe part per sub-step (scan, per-record work, the stands' sort) before a fix is designed on a part's name.

## 19 Nov 2026, 17:36, the shell guard refuses python heredocs and copies by variable (load-wood builder)

Doing: the load-wood probe's file edits and the still probe's copy into the build's evidence. Hindrance: the command guard refused a `python3 - <<'EOF'` edit whose text held backticks ("command substitution could not be parsed"), a `git diff > <scratch file>`, and a `cp`/`sed` pair whose redirect target was built from a shell variable; each had to be redone with Edit or literal paths. Cost: about 5 minutes and four retries. What would remove it: a line in the builder's brief that heredoc edits holding backticks are refused, so edits go to Edit first.

## 19 Nov 2026, 20:52, the limb-path runs' first start lost to a missing `/usr/bin/time` (limb-paths worker)

Doing: the limb-path probe's five trees through the queue. Hindrance: the run script wrapped the test in `/usr/bin/time -v`, which this machine does not have; the loop's `ls` check failed before any tree started. The previous probe's `peak.py` lives only in the session scratchpad, so nothing in the repository says how peak memory is read. Cost: about 2 minutes. What would remove it: a committed `scripts/peak.py` (wall and peak resident memory of a child) that every probe's run script names.

## 19 Nov 2026, 21:06, the unsagged oak draws four fewer nodes (limb-paths worker)

Doing: sag's part of the limb paths, the oak at 300 (seed 1007) grown a second time with every `form.sag` at 0. Hindrance: the probe matched the two trees' nodes by index and asserted equal counts; the conversion's merge (`behind` and `inside` in `space.rs` `unfolded`) reads positions, so the unsagged tree drew 4,864,852 nodes against 4,864,856 and the run panicked after 12.5 minutes, the first growth's work lost. Cost: about 13 minutes of queue time and a rebuild; the probe now checks the grown structures equal and finds path nodes by identity. What would remove it: a line in the conversion's doc that its node set depends on the pose, so a probe compares structures, not node indices.

## 19 Nov 2026, 22:43, the still probe is copied per probe with absolute paths into another worktree's crates (relay-chain worker)

Doing: the relay-chain sheets, reusing load wood's still probe (`load-wood/stills/`). Hindrance: the probe crate is a copy outside the workspace whose `Cargo.toml` names `/home/daniel/Projects/telperion/.worktrees/loadwood/crates/...` by absolute path, with that checkout's `Cargo.lock`; my path rewrite missed the leading dot of `.worktrees`, so the build resolved against the loadwood crates and failed on a feature they lack. Cost: about 3 minutes and one failed queue build. What would remove it: one committed still probe in the repository (an example or a `scripts/` crate with relative paths) that each probe builds with its own features, instead of a fresh copy per experiment.

## 22 Nov 2026, 15:43, E3 ran into the queue cap twice with no count of what it grew (old-limb worker)

Doing: the old-limb E3 tree at 120. Hindrance: the probe only reports at the end, so the 10 GB kills (seeds 1001, 1007) and a 16 GB retry said nothing about why; a trace at 40, 60, 80 had to be grown after to see the PA 7 buds multiplying about sevenfold every 20 years. Cost: about 6 minutes of queue time and one extra batch. What would remove it: a probe that grows to the request in decades and prints the counts at each (as `RELAY_DECADES` settles), so a runaway shows its growth before the cap.
