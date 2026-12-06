# Telperion

A runtime tree generator built toward one continuous botanical tree space, every species a point in it (STRATEGY.md, "The tree space"); today's generator uses space colonization for the crown and botanical rules below the crossover, with one bias field for everything supernatural. Strategy lives in `STRATEGY.md`; specs and tasks in `.flow/` via `flowctl`.

## Dispatch and escalation (owner)

Generator parameters are primary; templates are reusable parameter presets, and supported parameter changes must require no renderer code changes.

Reasoning and system design escalate to the host (owner, 2026-09-19). A dispatched agent executes; it does not reason about the system. Such an agent carries the mechanical work of a species run: the seed and manifest draft, the literature stages, the readings the pipeline's question sets judge, the packet and the report. Anything that takes reasoning or system design stops and goes up to the host session conducting the run: the capability assessment that decides what the generator cannot express, gap analysis and the candidate fixes written for a gap, the shape of any spec a gap mints, and any judgment about how a part of the system should work. The host has the context and the authority; a dispatched agent has neither, and its guess is indistinguishable from an answer once it is written into an artifact. The reason for the line sitting here: a wrong reading costs one source and the next stage catches it, while a wrong design judgment sends the swarm to build the wrong thing, or parks a species the generator could already draw. Escalation is not failure and costs nothing; a cheap driver that reaches such a step reports it and stops.

## Token and evidence budget (owner, 2026-09-08)

fn-13 task 5 consumed a full weekly quota on 22 full-forest GPU captures and image inspection. These rules bind every agent and the pilot loop:

- **Small before large.** Never start a 1,024-tree capture until the specific defect reproduces and is fixed on the 8-tree forest with a red/green test. At most one full-forest capture per commit.
- **Read summaries, not receipts.** Agents read `OUTCOME.json`, `INSPECTION.md` and `metrics.json`. Never open `receipt.json`, videos or frame sequences. View every image a verdict rests on (owner, 2026-10-03, which removed the earlier cap of four per capture after fn-190 judged eight rounds without looking at their stills). Raw receipts, videos and frame directories are gitignored and stay on disk.
- **Review.** `review.backend` is `codex` (owner, 2026-09-26). Every review dispatch, plan, task or completion, runs inside the queue: `telperion-heavy 8 --threads 2 -- <the flowctl review command>`. A reviewer's sandbox is read-only, but it can still start the test suites itself. Inside the queue, whatever it starts shares one 8 GB scope with no swap and 2 threads. On 2026-10-22, fn-308's three-reviewer fan-out ran `walks` three times at once outside the queue, and the owner's desktop reached load 156 with 15 GB swapped (host). A review covers the child's own diff, and a task with no code change, or only `.flow/` and evidence, skips review with the reason recorded (fn-322). The QA pipeline stage is on `auto` (owner, 2026-09-19): `flow --auto` puts the spec's acceptance to Jev's `qa-gate` preset and drives the harness only when the answer is UI-observable and code resolves a startable target, so a generator, CLI or preset spec still skips it. A QA pass drives `npm run dev`, never a full-forest capture; the capture budget above is unchanged.

## Generator evolution (owner, 2026-09-20)

The generator is under active development. Fidelity and measured speed improvements may change seeded specimens, random sequences, topology and encodings. Prefer byte-identical output for performance improvements when practical because exact comparison simplifies verification; this preference must not block a worthwhile measured gain that passes visual and correctness checks. Use byte-equivalence checks where unchanged output is intended, including repeat runs, unaffected paths and behavior-preserving optimizations. Intentional improvements may change both the generated structure and its byte representation; historical hashes and cross-backend equality must not prevent that evolution. See STRATEGY.md, "Our approach" and "Attributability". Do not ask again for permission merely because an authorized improvement changes those outputs. Performance optimizations that change bytes are acceptable when measurements demonstrate the gain, visual comparison shows no perceptible regression at the supported views and in motion where applicable, and relevant correctness requirements still hold. Byte mismatch alone is not a failure in that case. Update affected tests and baselines with evidence of botanical validity, sound geometry, visual quality and cost; retain meaningful repeatability checks within the stated implementation and explicit correctness contracts such as spatial contacts. This policy supersedes blanket output-preservation and re-pin permission language in older specs, while retaining scoped equivalence checks where their premise still holds, but does not waive their remaining product requirements or declare an unbuilt feature complete.

## No artificial limits (owner, 3 Nov 2026)

"remove the shoot limit everywhere.. We don't want artificial limits like that i've said that before". The generator sets no cap of its own on how much a tree may grow: no phytomer budget, no node or shoot count past which it refuses. A tree stops only where the machine does, on memory a platform really lacks (a device buffer's size, 32-bit Wasm's 4 GB), and is then refused by name with the amount it needed. The 20,000,000-phytomer budget was such a cap: it counted every phytomer ever grown, the shed ones included, and refused the oak at age 80 although the full cycle grows it to 200 in 104 s and 9.1 GB (fn-330).

## Code rules (owner, 2026-09-08)

The mantra is "Minimalist af, efficient af and beautiful". Typed Rust and TypeScript only under `src` and `crates`; no untyped JavaScript in production. Readable line widths, functions that do one thing, files under about 400 lines. Nothing is copied from a prototype or experiment without a rewrite and a test. Presets are value tables; no species or template branch in generator or renderer.

## Botanical growth is the product (owner, 2026-10-13)

Telperion grows trees botanically, year by year, and that growth is part of the product, locked in (owner, 2026-10-13: "with this algo we want growth to be part of the product. It's great that we botanically grow trees. This should be locked in."). Every tree is grown through the one cycle (fn-255, fn-256) from its seed and parameters to the requested age; the years on the way are real states of the same build, and showing, querying or animating them is a product feature, never a debug path. The mature tree at the requested age is what the harness, the headless stills, `species:qa`, the numeric protocol and every owner verdict judge. No speed-up may replace growth with a shortcut that changes the grown tree beyond its measured tolerance (fn-245 COUNCIL.md). Counting is not such a shortcut (owner, 11 Nov 2026, with the 0.2.0 plan): leafy shoots that cannot leave a cell of the tree's light are carried as counts moved by the species' same law, and a twig is built from its key when a view resolves it; that is the growth, on one grower, on the CPU (fn-351). This replaces the 2026-09-18 rule that kept growth out of the default view; that rule came from the old growth path (fn-11, fn-30), a separate algorithm that never landed on the mature tree and was removed on 2026-10-02 (fn-181); `docs/growth-path.md` keeps its lessons.

One species per spec (owner, 2026-09-16). A new real species is onboarded by its own spec, never bundled with another. fn-34 took beech, ash and birch together, grew fifteen capability dependencies and ran 23 rounds before the ash moved to fn-56 and the beech to fn-62. A species spec is one authored manifest, one run of the onboarding method, its decisions resolved, and a checklist the owner ticks, as fn-62 does; the method itself lives in `docs/species-onboarding.md` and, once fn-58 lands, in the pipeline, never restated per species. A generator gap a species needs is its own spec that the species spec depends on.

## Friction reports (owner, 2026-09-18)

Every agent on a build reports friction as it happens, in `.flow/evidence/<spec>/FRICTION.md`, one dated entry per report: what it was doing, what slowed or hindered it, what it cost in minutes, ticks or tokens, and what would have removed it (a missing flag, a hand step, a slow gate, a wait that dwarfed the work). A report is written the moment progress slows, never reconstructed at the end. When the slowness is obviously inefficient, the agent returns early with the report and `NEEDS_HUMAN` instead of pushing through; a build that burned its budget on a known inefficiency has broken this. At the end of a build, before the spec closes, the host reads every FRICTION.md entry of that spec, brings each one up in its report, and proposes a fix for it, as its own spec or as a line in an open one; the host specs and builds an obvious fix itself, one whose cause the entry names and whose remedy changes no product behaviour or owner decision (owner, 2026-09-23), and brings the rest to the owner, who decides which become specs (owner, 2026-09-18). A local setup problem on the owner's machine is reported, never specced, because it does not belong in the repository. The rule exists because fn-13 task 5 spent a weekly quota on captures nobody had flagged as slow and fn-34 ran 23 rounds before anyone wrote down that the loop had no finish line. Once a closed spec's Friction section records each entry's disposition, its FRICTION.md is removed with its other working records (`docs/evidence-retention.md`, "Closed specs"; owner, 2026-10-24).

## Gates and checked claims (owner, 2026-09-20)

The local gate is the workspace's tests under nextest's `gate` profile (`.config/nextest.toml`), through `scripts/gate.py`. While working, run the named narrow test only. Verify once when the work closes, through one declared invocation, `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`: four tests at once and rayon at 4 inside the desk's 8 GB, the tests measured at 1.5 GiB or more taking one turn between them (fn-304, 2026-10-22). It reruns only what the commit can affect (fn-322, measured 1 Nov 2026): each `scripts/ci-key.mjs` suite keeps a receipt in `target/gate/receipts/` once green, and a suite whose key has one is skipped and printed. A `.flow/` or top-level Markdown commit verifies in 3 s and a rerun with nothing changed in 3 s; a commit under `src/` runs `rust-jev`, the package check and the node suite in about 2 minutes; a commit to the render crate runs no core or space suite, in about 10 minutes; a core change runs everything, 1,179 s of test run. It refuses a dirty tree, by name, because the keys read the commit. After a failure, the failed tests rerun first and the suites only if those pass. `--full` ignores the receipts, and runs once before any final pull request. Measured on the fn-304 branch after F4 at 26a3b19ab: 1,473 passed, 0 failed, 123 ignored; the test run's median is 1,241 s over its three passing runs (1,137 to 1,348 s), peak 5.3 GiB anonymous memory, and before it the build and listing take 155 s from an empty target directory at four jobs and 1 s when nothing changed (about 3.5 minutes after a change to the core crates' tests at two jobs). Its budgets fail the change that grows it: a test's own wall time is cut off at 120 s and its peak memory at 4 GiB unless `.config/gate-budgets.toml` lists it (a list that only shrinks), and the test run fails past 1,560 s, 1.25 times its median rounded up to the minute; the build is not counted, since it follows the cache, not the change. The gate needs cargo-nextest 0.9.145, CI's pin (`cargo install cargo-nextest --version 0.9.145 --locked`), as `cargo-nextest` or named by `CARGO_NEXTEST`; `gate.py` stops first with that command when it is missing or another version. A different size or thread count needs a new measurement before it is declared here. Before any gate, run the two sub-second guards no narrow run includes, which the gate also starts first: `cargo test --profile ci -p telperion-core --test generation_limit_guard` and `cargo test --profile ci -p telperion-render --lib compile_size` (fn-306; fn-298 and fn-301 each lost over half an hour of gate to one of them). The gate also runs two of CI's checks with `tests.yml`'s commands, since both once failed a PR the gate had passed (fn-314): the package check (`npm run build`, then `node scripts/artifact-budgets.mjs`, which locally holds the ceilings only, with no PR base to read growth from) costs 37 s after a change to the core crate's source and 2 s warm, so it runs before the test run; the core without geometry (`cargo build` and `cargo test --lib` on `telperion-core` with `--no-default-features`) costs 220 s after that change and 139 s warm, nearly all of it its lib tests, so it runs after the test run, outside the 1,560 s budget, and also when the test run failed (measured 2026-10-24 at four threads beside another checkout's gate). Either check failing, or unable to start (no npm, no `node_modules`), fails the gate. `npm run rust:test` and any other `--release` suite are not the gate and are never run as a second proof: the two profiles differ only in link-time optimisation, and fn-87 spent ten minutes re-proving a green result under fat LTO.

A failure a run finds on its base does not stop the run by itself (owner, 1 Nov 2026: "update the rule so you can judge and implement fixes by yourself"). The host judges it and fixes it: it names the cause from a run, makes the fix or builds the open spec that owns it, and logs the decision and its evidence in the spec it serves. A stale test changes only to keep checking what it promised; no retry, ignore or loosened assertion gets a test past a failure. The run stops `NEEDS_HUMAN` only when the fix would change an owner decision or a product behaviour outside the run's scope, or when it cannot be finished inside the run's own limits. The rule exists because fn-321's first run stopped overnight on a one-line stale test and a failure fn-320 already owned, about six hours lost on a decision the host had already made in its recommendation.

A goal run works to reach its goal, and a result does not end it (owner, 1 Nov 2026: "You should try and achieve a goal and stop only when stuck to where it doesn't seem achievable in the way the goal was initially planned/needs major rethink."). A failed attempt or a child's verdict is information: the host reads it, chooses the next attempt and goes on, and no child's rule stops the run on a verdict. The run stops `NEEDS_HUMAN` only when the attempts it can think of are used up and the goal as planned no longer looks achievable, or when going on would change an owner decision or the goal's bar. The rule exists because fn-324 stopped the run after an 8-minute probe on a rule the host had written itself, with the next attempt already named in its own recommendation.

A spec rests only on claims somebody ran. A defect spec's repro is run as a standalone test before an acceptance criterion is written around it, and an architecture claim about existing code is checked against that code before the spec is marked ready; a claim that was not checked is written as unknown. fn-92's first R1 asked a new test to be red on the base, and it crashed 0 of 65 runs while `bark_plates` crashed 5 of 12, which cost 35 of the task's 60 minutes. An unchecked architecture claim in fn-87 cost two bridge dispatches.

Two checkouts of the same crate never share a `target/` directory. Test binary names do not depend on the checkout path, so cargo reuses the other checkout's binary without rebuilding: fn-92 counted four crashes against the fix that most likely came from the base binary.

## Design principles (owner, 2026-09-25)

STRATEGY.md's "Our approach" is enforced by structure, not policing; `docs/principles.md` is the guide, and Jev review of specs and designs is planned in fn-156. Five questions steer every decision:

- Does every tree still pass through the one pipeline, with no copy of a stage outside it?
- Does an input the pipeline cannot draw fail with an error, never take a fallback path?
- Does every parameter change the tree by degree, dormant where its structure is absent, never a switch between ways of building?
- Is each new output read by a consumer, each cost measured, and each new stop one that catches what its neighbours cannot?
- Does every requirement name who set it and why, and was deleting the work tried before making it cheaper (`docs/principles.md`, "Question, delete, then optimise"; owner, 2026-10-02)?

Three things hold them: the one pipeline, whose stages are private to it so a second chain does not compile (`docs/pipeline.md`); an ordinary test that builds every shipped preset's every artifact through the pipeline and through each package entry; and CI's size budget on every shipped artifact. A sanctioned trade-off names one of the exceptions `docs/principles.md` lists; a claim of approval without one is none.

## Pull requests (owner, 2026-09-20)

The format and the procedure are `docs/pr-format.md`. Every run of `/flow-next:make-pr`, by hand or under `flow --auto`, follows that file in place of the skill's body phases and does not read the skill's `workflow.md` or its companion files. The body is Change, Proof, Look here, Decisions and Open, 1,500 characters for a small diff and at most 4,000 for a large one, ending in the make-pr marker. The reason: bodies had reached 57 KB, and fn-72 recorded about 30k tokens of skill reading before a three-criterion fix could open its PR.

## TypeSafe (owner, 2026-09-16)

The usage guideline is `docs/typesafe.md`. Tools live in `crates/telperion-jev`. Jev may run in evidence tooling, research checks, QA triage and report assembly. It never runs in generation, rendering, presets, the Wasm bindings, the browser source, or any test on the workspace test commands.

TypeSafe's Jev model is installed as the `typesafe:typesafe-ai` skill: `POST https://api.typesafe.ai/v1/systemone` with `Authorization: Bearer $TYPESAFE_API_KEY`. The key sits in `~/.bashrc` below its non-interactive guard (`[[ $- != *i* ]] && return`), so a plain shell never sees it; call through `bash -ic '...'`. Never read, echo or copy the key. Every call goes through the shared caller and leaves a ledger entry.

Jev selects; it never supplies a number. Code extracts every candidate and owns every calculation, render and measurement. Every question offers a no-match answer. Candidate coverage is tested before a selection is trusted. Thresholds come from the labelled set in `crates/telperion-jev/data`. A judgment proposes and never writes a memory entry, a receipt, a finding or an owner verdict.

Two uses fit (owner, 2026-09-16). Screening source literature: Jev judges which candidates are a measured value at a stated age and under what growing condition, and code copies the number; every such value is checked against its source text before it reaches a preset. Tuning presets: Jev maps each of the owner's written verdict notes to the preset rows that answer it and the direction to move them, and may rank candidate values code proposed from their measured comparison; the value that ships is one code proposed and a render measured. First use: OWIC's "1 to 2 ft per year for trees 10 to 30 years old", cited as O1 behind the oak's 2.4 m ten-year height, is a site-classification criterion, not a measurement.

<!-- BEGIN FLOW-NEXT -->
<!-- flow-next:snippet:v3 -->

## Flow-Next

This project uses Flow-Next for ALL task tracking. `flowctl` is the flow-next plugin install's `scripts/flowctl` — every flow-next skill resolves it itself; outside a skill, run it by path (last line). Do NOT create markdown TODOs or use TodoWrite. Cold session: `flowctl brief` first — one bounded call (specs, ready tasks, memory); go deeper with `show`/`cat`/`anchor <task-id>`.

- Lifecycle: `flowctl brief` / `show fn-N.M` / `start fn-N.M` / `done fn-N.M --summary-file s.md --evidence-json e.json` (e.json: `{"commits": ["<sha>"], "tests": ["<cmd>"], "prs": []}`)
- BEFORE any other flowctl operation, or when unsure of a flag: run `flowctl usage` (CLI cheatsheet) or `flowctl --help`.
- BEFORE bridging work to another model/CLI (`codex exec`, `cursor-agent`, `claude -p`, `grok`) or picking an implementation/review model: run `flowctl usage --orchestration` and follow "Orchestration & model steering" exactly.
- Creating a spec: write it directly with `flowctl spec create --title "Short title" --plan-file plan.md --json`. Scaffold cascade (first match wins): `SPEC.md` -> `spec.md` -> bundled template.
- Building, implementing or delivering a spec, whether a person or another agent asks: invoke `flow-next:flow-next-flow <spec-id>`; it picks the route. `flow-next:flow-next-plan` (task breakdown) runs only when a person asks for a plan or a task breakdown, or when flow routes there.
- Substantial replies (reports, reviews, multi-section answers): invoke `flow-next:flow-next-prose` BEFORE drafting — the artifact prose contract applies to chat replies too. Short conversational turns skip it.
- Running `flowctl` by hand: it is not on PATH. Resolve it the way the skills do - the plugin install's `scripts/flowctl` (Claude/Droid: plugin-root env var; Codex: `${CODEX_HOME:-$HOME/.codex}/scripts/flowctl`; Cursor/Grok: two levels above any flow-next SKILL.md) - or update/reinstall the flow-next plugin. A repo with no `.flow/` yet: run `flow-next:flow-next-setup`.
<!-- END FLOW-NEXT -->

A dispatched agent that reaches a review's round cap returns to the session that dispatched it; only the host session conducting the run resets a review counter (host, 2026-10-21; fn-301 recorded a worker resetting one).

## Evidence retention

Follow `docs/evidence-retention.md` when collecting or staging evidence. Keep final summaries and reusable verification sources; put raw run output in ignored `.flow/evidence/<spec>/raw/`. Inspect evidence count and size before a PR. Never remove executable test fixtures as if they were generated output. A closed spec keeps its spec, its summary and its verdict sheets, and loses its task files and other working evidence unless something live still reads them ("Closed specs" in that doc; owner, 2026-10-24).

<!-- flow-next:model-routing:start -->
## Model routing

The host conducts and Opus builds (owner, 9 Nov 2026: "you orchestrate the goal build and have opus do the build work. They should escalate to you for questions."). The host session writes specs, freezes protocols, makes every design judgment and reads every result; a dispatched Opus worker writes the code, runs the measurements and drafts the result, and stops and asks the host at any question about how the system should work ("Dispatch and escalation"). The host keeps push, review dispatch, spec state and the goal log.

The host judges per dispatch which model the work needs and logs the choice with its reason (owner, 11 Nov 2026: "judge where we need fable intelligence"). Fable takes anything whose error sends the build the wrong way: a rule's design, its arithmetic on paper, a source read against its text, a phase's survey, every verdict and every spec. Opus builds to a design the host has written. Sonnet or Haiku take mechanical work with a checkable result. Work that comes back wrong twice on a task moves up a tier.

implementer: opus
thinking scout: fable
fast scout: haiku

<!-- Scaffolded by /flow-next:setup as an EXAMPLE to edit. Every routing line
     below is commented out, so nothing is routed until you uncomment one.
     These are your preferences to fill in - never detected facts. flow-next
     does not know which models your account serves and never writes one here. -->

<!-- Grammar: <tier>: <model>   or   <tier>: <model> at <effort>
     Name the model ids YOUR harness and account actually serve - ask the
     harness for its list, then invoke one; ids change and vary per account. -->

<!-- reviewer: <model>                  - anything grading work someone else
     produced. Prefer a different family than the writer: a same-family review
     is not an independent verdict. Advice, not enforcement. -->
<!-- implementer: <model> at <effort>   - work handed to another harness (plan
     here, implement cheaper or faster there). Absent = the session model
     implements. -->
<!-- fast scout: <model>                - mechanical inventory scanning, where
     the cheapest tier is the correct one. -->
<!-- thinking scout: <model>            - analysis that degrades badly on a
     fast tier. -->

<!-- Unset is the default and the doctrine: planning, capture, interview,
     requirement analysis, every verdict, and the worker run on the session
     model. Effort strings pass through to the host untranslated. -->

<!-- Resolution at each dispatch site: an explicit instruction in the moment,
     then this block, then the agent definition's own default, then the session
     model. A model this harness cannot reach falls back to the session model
     with one note - routing never fails closed, and nothing here is validated. -->
<!-- flow-next:model-routing:end -->
