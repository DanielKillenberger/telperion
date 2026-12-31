# Telperion

A runtime tree generator built toward one continuous botanical tree space, every species a point in it (STRATEGY.md, "The tree space"); today's generator uses space colonization for the crown and botanical rules below the crossover, with one bias field for everything supernatural. Strategy lives in `STRATEGY.md`; specs live in `.flow/specs/`.

Use the Flow skill for development work in this repository.

## Dispatch and escalation (owner)

Generator parameters are primary; templates are reusable parameter presets, and supported parameter changes must require no renderer code changes.

Reasoning and system design escalate to the host (owner, 2026-09-19). A dispatched agent executes and stops at any design judgment, including capability assessment, gap analysis, candidate fixes and spec design. Escalation is not failure and costs nothing.

## Token and evidence budget (owner, 2026-09-08)

fn-13 task 5 consumed a full weekly quota on 22 full-forest GPU captures and image inspection. These rules bind every agent and the pilot loop:

- **Small before large.** Never start a 1,024-tree capture until the specific defect reproduces and is fixed on the 8-tree forest with a red/green test. At most one full-forest capture per commit.
- **Read summaries, not receipts.** Agents read `OUTCOME.json`, `INSPECTION.md` and `metrics.json`. Never open `receipt.json`, videos or frame sequences. View every image a verdict rests on (owner, 2026-10-03, which removed the earlier cap of four per capture after fn-190 judged eight rounds without looking at their stills). Raw receipts, videos and frame directories are gitignored and stay on disk.
- **QA.** Skip code review (owner, 31 Dec 2026). The host dispatches independent QA to Opus 5.6. Judge rendered fidelity, performance, botanical accuracy and adherence to Telperion’s engineering principles from the results for the exact commit. Record the SHA, evidence and verdict under the spec, including any gaps or dimensions that do not apply. Ask the host for missing proof. QA never starts test suites or full-forest captures (parallel suites overloaded the desktop in fn-308). For UI-observable acceptance with a startable target, use `npm run dev` for live proof. The capture budget above still applies.
- **No queue (owner, 26 Dec 2026).** There is no job queue, and none is built again. The host session decides how many heavy builders run at once. A builder runs one heavy job at a time, with at most 8 threads. Timings that decide something are taken when the host says the machine is quiet.

## Generator evolution (owner, 2026-09-20)

The generator is under active development. Fidelity and measured speed improvements may change seeded specimens, random sequences, topology and encodings. Prefer byte-identical output for performance improvements when practical because exact comparison simplifies verification; this preference must not block a worthwhile measured gain that passes visual and correctness checks. Use byte-equivalence checks where unchanged output is intended, including repeat runs, unaffected paths and behavior-preserving optimizations. Intentional improvements may change both the generated structure and its byte representation; historical hashes and cross-backend equality must not prevent that evolution. See STRATEGY.md, "Our approach" and "Attributability". Do not ask again for permission merely because an authorized improvement changes those outputs. Performance optimizations that change bytes are acceptable when measurements demonstrate the gain, visual comparison shows no perceptible regression at the supported views and in motion where applicable, and relevant correctness requirements still hold. Byte mismatch alone is not a failure in that case. Update affected tests and baselines with evidence of botanical validity, sound geometry, visual quality and cost; retain meaningful repeatability checks within the stated implementation and explicit correctness contracts such as spatial contacts. This policy supersedes blanket output-preservation and re-pin permission language in older specs, while retaining scoped equivalence checks where their premise still holds, but does not waive their remaining product requirements or declare an unbuilt feature complete.

## No artificial limits (owner, 3 Nov 2026)

"remove the shoot limit everywhere.. We don't want artificial limits like that i've said that before". The generator sets no cap of its own on how much a tree may grow: no phytomer budget, no node or shoot count past which it refuses. A tree stops only where the machine does, on memory a platform really lacks (a device buffer's size, 32-bit Wasm's 4 GB), and is then refused by name with the amount it needed. The 20,000,000-phytomer budget was such a cap: it counted every phytomer ever grown, the shed ones included, and refused the oak at age 80 although the full cycle grows it to 200 in 104 s and 9.1 GB (fn-330).

## Code rules (owner, 2026-09-08)

The mantra is "Minimalist af, efficient af and beautiful". Typed Rust and TypeScript only under `src` and `crates`; no untyped JavaScript in production. Readable line widths, functions that do one thing, files under about 400 lines. Nothing is copied from a prototype or experiment without a rewrite and a test. Presets are value tables; no species or template branch in generator or renderer.

## Botanical growth is the product (owner, 2026-10-13)

Telperion grows trees botanically, year by year, and that growth is part of the product, locked in (owner, 2026-10-13: "with this algo we want growth to be part of the product. It's great that we botanically grow trees. This should be locked in."). Every tree is grown through the one cycle (fn-255, fn-256) from its seed and parameters to the requested age; the years on the way are real states of the same build, and showing, querying or animating them is a product feature, never a debug path. The mature tree at the requested age is what the harness, the headless stills, the numeric protocol and every owner verdict judge. No speed-up may replace growth with a shortcut that changes the grown tree beyond its measured tolerance (fn-245 COUNCIL.md). Counting is not such a shortcut (owner, 11 Nov 2026, with the 0.2.0 plan): leafy shoots that cannot leave a cell of the tree's light are carried as counts moved by the species' same law, and a twig is built from its key when a view resolves it; that is the growth, on one grower, on the CPU (fn-351). This replaces the 2026-09-18 rule that kept growth out of the default view; that rule came from the old growth path (fn-11, fn-30), a separate algorithm that never landed on the mature tree and was removed on 2026-10-02 (fn-181); `docs/growth-path.md` keeps its lessons.

## Friction reports (owner, 2026-09-18)

Every agent on a build reports friction as it happens, in `.flow/evidence/<spec>/FRICTION.md`, one dated entry per report: what it was doing, what slowed or hindered it, what it cost in minutes, ticks or tokens, and what would have removed it (a missing flag, a hand step, a slow gate, a wait that dwarfed the work). A report is written the moment progress slows, never reconstructed at the end. When the slowness is obviously inefficient, the agent returns early with the report and `NEEDS_HUMAN` instead of pushing through; a build that burned its budget on a known inefficiency has broken this. At the end of a build, before the spec closes, the host reads every FRICTION.md entry of that spec, brings each one up in its report, and proposes a fix for it, as its own spec or as a line in an open one; the host specs and builds an obvious fix itself, one whose cause the entry names and whose remedy changes no product behaviour or owner decision (owner, 2026-09-23), and brings the rest to the owner, who decides which become specs (owner, 2026-09-18). A local setup problem on the owner's machine is reported, never specced, because it does not belong in the repository. The rule exists because fn-13 task 5 spent a weekly quota on captures nobody had flagged as slow and fn-34 ran 23 rounds before anyone wrote down that the loop had no finish line. Once a closed spec's Friction section records each entry's disposition, its FRICTION.md is removed with its other working records (`docs/evidence-retention.md`, "Closed specs"; owner, 2026-10-24).

## Gates and checked claims (owner, 2026-09-20)

While working, run the named narrow test only. After any Rust or shader edit run the two guards no narrow test includes, under a second each once built: `cargo test --profile ci -p telperion-core --test generation_limit_guard` and `cargo test --profile ci -p telperion-render --lib -- compile_size every_shader_parses_and_validates`. After a moved or added parameter row run `npm run check:pins`; `-- --write` renews the generated files. `npm run rust:test` and other `--release` suites are no second proof and are not run as one.

**Before a merge** a pull request is verified once, on its exact head, by two things (owner, 27 Dec 2026: "Yes, GitHub's result counts"):

- **GitHub's Tests run is green.** A suite it skips by receipt counts as green, a run on an older head does not. Only a pull request that changes no test input needs no run (`tests.yml` names them). A job over 15 minutes fails: make the check faster or delete it (owner, 27 Dec 2026). A Rust test over two minutes or 1 GiB of memory fails too.
- **`python3 scripts/gate.py` is green here.** It runs the tests that draw, which GitHub skips for want of a card. A change needs none of it when it touches no file those tests read: the `rust-render` and `rust-tune` inputs in `scripts/ci-key.mjs`. Comments do not count, nor the core's own tests, but for `tests/shoot_controls/` and `tests/over_seeds/`, which the drawing tests include. A change to the growth law runs it before its first QA pass.

Commit first and leave the checkout's files alone while it runs. A part that passed keeps a receipt that counts for every checkout on the machine, so a stopped or failed run is started again as it was; `--full` starts over. A different size or thread count needs a new measurement first.

**Deployment consent.** Before every merge, check the proposed master push against the path filters in `.github/workflows/tests.yml`, including the exceptions for test inputs. Ordinary Markdown and `.flow/` changes usually skip Tests. Check `.github/workflows/deploy-site.yml` too. A successful Tests run on a qualifying master push triggers production deployment of the site and configured MCP relay from the newest green master commit, even without an npm version bump. Obtain Daniel’s current approval for those deployments **before** any merge that can trigger them, including launch.

Daniel may explicitly approve routine automatic site and MCP relay redeploys for a single run. That approval satisfies the pre-merge deployment check for eligible, tested merges approved by Opus within that run. It expires when the run ends. Launch deployment always requires separate approval before the triggering merge. Documentation, merge consent and npm patch permission grant no deployment consent.

**The merge** gives the squash its own text (`gh pr merge --squash --body-file`): GitHub's own lists every commit's title, and one `[skip ci]` among them stops master's run, its deploy and the caches others start from (#457, 27 Dec 2026).

**Release consent (owner, 31 Dec 2026).** Before merging a version bump, the host checks every change from npm’s `latest` release through the proposed head. A green Tests run on master can publish that version automatically from the tested commit. Only a patch consisting of verified performance or fidelity improvements may ship under Daniel’s patch permission, and only from a green master run. Confirm the applicable checks and Opus 5.6 QA cover the entire delta, and recheck if the head or release baseline changes.

Get Daniel’s current consent for the merge itself. A spec, past approval or green run grants none. Anything outside that patch scope, including a minor release or 1.0, needs Daniel’s explicit approval for that release PR. Library publication, launch deployment and announcements each need separate current approval. Builders never release or deploy.

**Before a release** `npm run release:check` runs, once, what is too slow or too rare a fault for every change: every drawing test afresh, the newest three.js, the steps of a bare tree and of seven grown ones, and the explorer's opening pictures, which it refuses when they are older than the engine.

**Tests.** No test pins the digest of a grown tree (owner, 27 Dec 2026): that a build repeats is held by building twice in one run (`tests/same_seed.rs`), and that a row at zero changes nothing by comparing two trees. A test that judges a species rather than one named tree asks many of them through `over_seeds` (`crates/telperion-core/tests/over_seeds/mod.rs`), whose report tells chance from harm. So a test that draws compares a tree with itself or asks the mean of many, and what only the shader decides is asked of a made bole; one picture of a grown tree stays for each family of shaders (host, 27 Dec 2026). A test is deleted with the reason, never loosened to be faster, and no retry, ignore or loosened assertion gets one past a failure.

**A failure on the base** does not stop the run by itself (owner, 1 Nov 2026: "update the rule so you can judge and implement fixes by yourself"). The host names the cause from a run, makes the fix or builds the open spec that owns it, and logs the decision in the spec it serves. The run stops `NEEDS_HUMAN` only when the fix would change an owner decision or a product behaviour outside its scope, or cannot be finished inside its limits.

**A goal run** works to reach its goal, and a result does not end it (owner, 1 Nov 2026: "You should try and achieve a goal and stop only when stuck to where it doesn't seem achievable in the way the goal was initially planned/needs major rethink."). A failed attempt or a child's verdict is information: the host chooses the next attempt and goes on. It stops `NEEDS_HUMAN` only when the attempts it can think of are used up, or when going on would change an owner decision or the goal's bar.

**A spec rests only on claims somebody ran.** A defect's repro is run as a standalone test before a criterion is written around it, and a claim about existing code is checked against that code before the spec is marked ready. What was not checked is written as unknown.

Two checkouts never share a `target/` directory: cargo reuses the other checkout's test binary without rebuilding.

**Live proof.** Native stills and synchronous helpers do not prove browser streaming or interactive motion (owner, 2026-12-11). Any change to `apps/`, `packages/render/`, `crates/telperion-render/src/web/`, or `ForestRenderer` streaming/LOD must run the live browser harness check on the affected page (`docs/gpu-tests.md`, "Live harness proof") before asking the owner to inspect it, and must test async streaming paths (`add_tree_streaming`) directly rather than only `add_tree_with_recipe` or `SETTLE_FRAMES`-settled keyframes. Inside MergeFoundry use its session browser first, so the owner can watch and step in; fall back to the headless runner (`npm run test:landscape` / `npm run test:render`) only when it cannot do the job, and say why. Without a WebGPU adapter report `inconclusive`, never pass.

## Design principles (owner, 2026-09-25)

STRATEGY.md's "Our approach" is enforced by structure, not policing; `docs/principles.md` is the guide. Eight questions steer every decision:

- Does every tree still pass through the one pipeline, with no copy of a stage outside it?
- Does an input the pipeline cannot draw fail with an error, never take a fallback path?
- Does every parameter change the tree by degree, dormant where its structure is absent, never a switch between ways of building?
- Is each new output read by a consumer, each cost measured, and each new stop one that catches what its neighbours cannot?
- Does every requirement name who set it and why, and was deleting the work tried before making it cheaper (`docs/principles.md`, "Question, delete, then optimise"; owner, 2026-10-02)?

Three botanical checks come before any spec is written or code dispatched (owner, 2026-12-15; STRATEGY.md, "Botanical causes, not sculpted outcomes"):

- Is each proposed parameter a developmental cause or propensity, never a predetermined geometric outcome or count knob?
- Could an existing organ express this if an artificial restriction in the grower were removed or relaxed?
- Do different seeds at the same species point diverge organically in macro-structure rather than read as deterministic clones?

Three things hold them: the one pipeline, whose stages are private to it so a second chain does not compile (`docs/pipeline.md`); an ordinary test that builds every shipped preset's every artifact through the pipeline and through each package entry; and CI's size budget on every shipped artifact. A sanctioned trade-off names one of the exceptions `docs/principles.md` lists; a claim of approval without one is none.

## Pull requests (owner, 2026-09-20)

The format and the procedure are `docs/pr-format.md`. Every PR opened via the Flow skill follows that file. The body is Change, Proof, Look here, Decisions and Open, 1,500 characters for a small diff and at most 4,000 for a large one. The reason: bodies had reached 57 KB, and fn-72 recorded about 30k tokens of overhead before a three-criterion fix could open its PR.

## Tuning harness

`tune` (`crates/telperion-tune`) moves a species by hand: it checks a row change before anything grows, grows the tree, measures it, draws it and keeps the step in a session. It decides nothing and calls no model; the caller reads the reply and chooses. The runbook is `docs/tuning-harness.md`. What it measures and how a tree is made of a species' sheet are `crates/telperion-maker`, a library that holds no files, threads or card. The 31 `/traits/wood` physiology rows move only with a cited source; form, canopy, leaf, material and surface rows are fitted by eye (owner, 13 Dec 2026).

## Evidence retention

Follow `docs/evidence-retention.md` when collecting or staging evidence. Keep final summaries and reusable verification sources; put raw run output in ignored `.flow/evidence/<spec>/raw/`. Inspect evidence count and size before a PR. Never remove executable test fixtures as if they were generated output. A closed spec keeps its spec, its summary and its verdict sheets, and loses its other working evidence unless something live still reads them ("Closed specs" in that doc; owner, 2026-10-24).

## Model routing

The host writes specs, freezes protocols, makes design and integration decisions and reads every result. The host keeps push authority, QA dispatch, spec state and the goal log, and records each dispatch choice and reason.

Astra 6.3 implements for throughput (owner, 31 Dec 2026). The builder writes the code, runs measurements, drafts the result and escalates design questions to the host. Opus 5.6 independently judges the results under the QA rule above. Keep automated checks, evidence and forge requirements in force.

implementer: Astra 6.3
QA: Opus 5.6
thinking scout: opus
fast scout: haiku
