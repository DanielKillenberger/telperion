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
- **Review.** Review uses `codex` (owner, 2026-09-26). A reviewer's sandbox is read-only, but it can still start the test suites itself, which the review brief forbids: on 2026-10-22, fn-308's three reviewers ran `walks` three times at once, and the owner's desktop reached load 156 with 15 GB swapped (host). A review covers the child's own diff, and a change with no code change, or only `.flow/` and evidence, skips review with the reason recorded (fn-322). The QA pipeline stage is on `auto` (owner, 2026-09-19): `flow --auto` puts the spec's acceptance to Jev's `qa-gate` preset and drives the harness only when the answer is UI-observable and code resolves a startable target, so a generator, CLI or preset spec still skips it. A QA pass drives `npm run dev`, never a full-forest capture; the capture budget above is unchanged.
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

While working, run the named narrow test only. A pull request is verified once, when the work closes, by two things on its exact head (owner, 27 Dec 2026: "Yes, GitHub's result counts"):

- **GitHub's Tests run is green.** It runs everything but the tests that draw; a suite it skips by receipt counts as green, a run on an older head does not. Only a pull request that changes no test input needs no run (`tests.yml` names the inputs among the documents and `.flow/` records); any other without one is not verified.
- **`python3 scripts/gate.py --device` is green here.** It runs the tests that draw, which GitHub skips for want of a card. A change needs none of it when it touches no file those tests read: the `rust-render` and `rust-tune` inputs in `scripts/ci-key.mjs`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and `.config/nextest.toml`. Comments do not count, nor the core's own `tests/` but for `shoot_controls/` and `over_seeds/`, which the drawing tests include. A change to `.config/gate-budgets.toml` or a code fence in a Rust doc comment always needs it, since nothing else checks those (host, 27 Dec 2026).

A GitHub job over 15 minutes fails: make the check faster or delete it (owner, 27 Dec 2026).

Before a release, run once what is too slow or too rare a fault for every change:

- `python3 scripts/gate.py --full --base v<last release>`, then the same with `--device`: tests that slowly grew in time or memory. GitHub holds no such budget, and against `master` the growth is already merged.
- `npm run test:three -- --newest`: the Three.js tree on the newest three.js.
- `STEPS_TREES=winter npm run test:three -- three-steps`: the steps of a bare tree. Then with `webgl` and with `webgpu`: those of the seven grown trees, on the card.
- `npm run finds:build`: the explorer's opening pictures. A picture that comes out changed is committed with the release.

`--device` runs the render crate in 12 parts and the tuning harness's pictures in one, two parts side by side, since the card's 256 MiB mapping window ran full with many jobs on it (26 Dec 2026), then alone the part that times frames. It needs a card that answers before the first part and after each, because the tests would skip without one. The parts ran 8 to 201 s each, 849 and 1,151 s together in two whole runs, one after the other (24 Dec 2026). The command without `--device` takes about 12 minutes and 5.5 GB at its peak (23 Dec 2026): the package check, the other Rust tests four at once, the ones measured at 1.5 GiB or more taking one turn between them, the core without geometry and the node suite. Both set rayon and cargo to 4 threads; a different size or thread count needs a new measurement before it is declared here.

Both refuse a dirty tree, by name, because their keys read the commit. Leave the checkout's files alone while one runs: a part that passed after a file changed is not kept. Each suite and part keeps a receipt once green, under its `scripts/ci-key.mjs` key, and is skipped while that key stands, so a stopped or failed run goes on with the rest: start it again without `--full`, which starts over. The Rust suites' and card parts' receipts, in `~/.local/state/telperion-gate/receipts/`, count for every checkout on the machine. The budgets fail the change that grows them: a test's own wall time is cut off at 120 s and its peak memory at 4 GiB unless `.config/gate-budgets.toml` lists it (a list that only shrinks), and the test run fails past 1,140 processor seconds, the card's parts past 1,020 together. The gate needs cargo-nextest 0.9.145, CI's pin, as `cargo-nextest` or named by `CARGO_NEXTEST`, and stops first with the install command when it is missing or another version.

Before any gate, run the sub-second guards no narrow run includes: `cargo test --profile ci -p telperion-core --test generation_limit_guard`, and `cargo test --profile ci -p telperion-render --lib -- compile_size every_shader_parses_and_validates` (fn-306; fn-298 and fn-301 each lost over half an hour of gate to one of them). The second takes 0.5 s for both, 35 s with the render crate to compile (24 Dec 2026); it is the only check short of the drawing half that reads every shader, so run it after any shader edit too. Run `cargo test --profile ci -p telperion-core --test generation_limit_guard` with every narrow test of a Rust change. When a change adds or moves a parameter row, run `npm run check:pins` (`scripts/check-pins.mjs`) to check `docs/generation-limits-inventory.json`, `docs/parameters.md` with `src/browser/parameters.generated.ts`, `catalogue::tests` and `src/browser/presets.generated.ts` together without re-pinning; `node scripts/check-pins.mjs --write` renews the generated ones. A change to the growth law runs the drawing half of the gate before its first review, because CI has no card and #392 found three red tests there only after its review said SHIP. No test pins the digest of a grown tree (owner, 27 Dec 2026): that a build repeats is held by building twice in one run (`tests/same_seed.rs`), and that a row at zero changes nothing by comparing the two trees. A test that judges a species rather than one named tree asks many of them through `over_seeds` (`crates/telperion-core/tests/over_seeds/mod.rs`), whose report tells chance from harm. `npm run rust:test` and any other `--release` suite are not the gate and are never run as a second proof: the two profiles differ only in link-time optimisation, and fn-87 spent ten minutes re-proving a green result under fat LTO.

A failure a run finds on its base does not stop the run by itself (owner, 1 Nov 2026: "update the rule so you can judge and implement fixes by yourself"). The host judges it and fixes it: it names the cause from a run, makes the fix or builds the open spec that owns it, and logs the decision and its evidence in the spec it serves. A stale test changes only to keep checking what it promised; no retry, ignore or loosened assertion gets a test past a failure. The run stops `NEEDS_HUMAN` only when the fix would change an owner decision or a product behaviour outside the run's scope, or when it cannot be finished inside the run's own limits. The rule exists because fn-321's first run stopped overnight on a one-line stale test and a failure fn-320 already owned, about six hours lost on a decision the host had already made in its recommendation.

A goal run works to reach its goal, and a result does not end it (owner, 1 Nov 2026: "You should try and achieve a goal and stop only when stuck to where it doesn't seem achievable in the way the goal was initially planned/needs major rethink."). A failed attempt or a child's verdict is information: the host reads it, chooses the next attempt and goes on, and no child's rule stops the run on a verdict. The run stops `NEEDS_HUMAN` only when the attempts it can think of are used up and the goal as planned no longer looks achievable, or when going on would change an owner decision or the goal's bar. The rule exists because fn-324 stopped the run after an 8-minute probe on a rule the host had written itself, with the next attempt already named in its own recommendation.

A spec rests only on claims somebody ran. A defect spec's repro is run as a standalone test before an acceptance criterion is written around it, and an architecture claim about existing code is checked against that code before the spec is marked ready; a claim that was not checked is written as unknown. fn-92's first R1 asked a new test to be red on the base, and it crashed 0 of 65 runs while `bark_plates` crashed 5 of 12, which cost 35 of the task's 60 minutes. An unchecked architecture claim in fn-87 cost two bridge dispatches.

Two checkouts of the same crate never share a `target/` directory. Test binary names do not depend on the checkout path, so cargo reuses the other checkout's binary without rebuilding: fn-92 counted four crashes against the fix that most likely came from the base binary.

Native stills and synchronous helpers do not prove browser streaming or interactive motion (owner, 2026-12-11). Any change to `apps/`, `packages/render/`, `crates/telperion-render/src/web/`, or `ForestRenderer` streaming/LOD must run the live browser harness check on the affected page (`docs/gpu-tests.md`, "Live harness proof") before asking the owner to inspect it, and must test async streaming paths (`add_tree_streaming`) directly rather than only `add_tree_with_recipe` or `SETTLE_FRAMES`-settled keyframes. When working inside MergeFoundry (where `browser_open`/`browser_run` are available), use MergeFoundry's built-in session browser first so the owner can watch in the Browser tab and step in; fall back to the standalone headless runner (`npm run test:landscape` / `npm run test:render`) only when the MergeFoundry browser cannot do the job (e.g., missing WebGPU adapter or scripted regression telemetry), and say why. Outside MergeFoundry, run the standalone headless script directly. On failure to obtain a WebGPU adapter, report `inconclusive`, never pass.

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

A dispatched agent that reaches a review's round cap returns to the session that dispatched it; only the host session conducting the run resets a review counter (host, 2026-10-21; fn-301 recorded a worker resetting one).

## Tuning harness

`tune` (`crates/telperion-tune`) moves a species by hand: it checks a row change before anything grows, grows the tree, measures it, draws it and keeps the step in a session. It decides nothing and calls no model; the caller reads the reply and chooses. The runbook is `docs/tuning-harness.md`. The 28 `/traits/wood` physiology rows move only with a cited source; form, canopy, leaf, material and surface rows are fitted by eye (owner, 13 Dec 2026).

## Evidence retention

Follow `docs/evidence-retention.md` when collecting or staging evidence. Keep final summaries and reusable verification sources; put raw run output in ignored `.flow/evidence/<spec>/raw/`. Inspect evidence count and size before a PR. Never remove executable test fixtures as if they were generated output. A closed spec keeps its spec, its summary and its verdict sheets, and loses its other working evidence unless something live still reads them ("Closed specs" in that doc; owner, 2026-10-24).

## Model routing

The host conducts and Opus builds (owner, 9 Nov 2026: "you orchestrate the goal build and have opus do the build work. They should escalate to you for questions."). The host session writes specs, freezes protocols, makes every design judgment and reads every result; a dispatched Opus worker writes the code, runs the measurements and drafts the result, and stops and asks the host at any question about how the system should work ("Dispatch and escalation"). The host keeps push, review dispatch, spec state and the goal log.

The host judges per dispatch which model the work needs and logs the choice with its reason (owner, 11 Nov 2026: "judge where we need fable intelligence"). Opus 5.6 takes anything whose error sends the build the wrong way: a rule's design, its arithmetic on paper, a source read against its text, a phase's survey, every verdict and every spec. That work was Fable's until the owner moved it (owner, 23 Dec 2026: "that repo rule is outdated just do with opus"). Opus builds to a design the host has written. Sonnet or Haiku take mechanical work with a checkable result. Work that comes back wrong twice on a task moves up a tier.

implementer: opus
thinking scout: opus
fast scout: haiku
