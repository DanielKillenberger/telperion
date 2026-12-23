---
id: a-gate-decides-when-a-tree-is-good-enough
title: A gate decides when a tree is good enough
---

## Goal

Telperion has 186 library species waiting, and nobody can say of one of them whether it is good enough except the owner, by looking. This spec gives us a process that decides it for a tree sold under the name of a real species: publish, fix (with what is wrong), or ask the owner. It rests on published sizes, on the drawn tree, and on two judges that do not know each other's answer.

The process, the runs that chose it and its error rates are in `.flow/evidence/a-gate-decides-when-a-tree-is-good-enough/RESULT.md`. In short: code measures; Astra lists faults; a plain rule in code reads the list; what is refused goes to Opus, who is not told; when the two differ the owner decides. On 24 trees nobody had used to build it, it let through 0 of 14 clear faults (0 to 23 %) and passed 6 of 8 shipped presets.

The visitor's own check through the MCP server, imagined trees and missing parameters are the second spec, `one-check-for-every-maker` (`SPEC-DRAFT-2.md`), which waits for this one.

## Acceptance Criteria

### Step 1: screen the waiting species, from scripts, with no product build

- **R1:** The scripts stand in `scripts/tree-gate/` with a short README, moved from this spec's evidence folder and no longer reading anything ignored by git: drawing, facts and quote check, numbers rule, bundles, answers, list. The briefs the judges read are plain files beside them. *Set by the owner ("yes screen them with QA pass", 23 Dec 2026) through the parent chat: the first step must run without a product build.*
- **R2:** Five benchmark trees drawn on the MacBook and on the desk get the same outcome from both judges. Where one differs, the screening waits and the cause is named. *Parent chat, 23 Dec 2026: the Mac draws through Metal.*
- **R3:** Every waiting species has a facts pack: height from two sites where they exist, leaf length, leaf form, flowering months, and what makes the species recognisable. Code finds every quote word for word on its page, and drops a number that is not in its own quote. A species without a pack is "not judged", never passed. *From the benchmark: 8 % of the sizes were not in their quote.*
- **R4:** The run gives one list with one line a species: publish, fix, fix the card, ask the owner, or not judged; each with the reasons in words and links to the three pictures it rests on. A judge that did not copy the marks from the pictures has not judged. *Parent chat, 23 Dec 2026.*
- **R5:** Before a species is put in front of a judge it has opened in the browser. The four that crash it stay out until they do not. *Parent chat, 23 Dec 2026; the crash belongs to `every-library-tree-opens-and-turns-smoothly-in-the-browser`.*
- **R6:** Nothing is published by the run. The list and one contact sheet of the "publish" species go to the owner. *`docs/tree-space.md`: the owner's verdict passes a species; `the-library-opens-with-over-two-hundred-species` R5: the owner sees contact sheets before anything goes live.*
- **R7:** `.claude/skills/report-engine-gap/SKILL.md` no longer says that `/bloom/*` is dormant until `/supernatural/enabled` is true. The server's own instructions already have it right. *Parent chat: correct it in the first build step whatever else wins.*

### Step 2: the owner's answers set the trust

- **R8:** The owner's answers to `owner-page/index.html` (30 real trees, 6 with a brief) are set against the sealed answers of the process, whose hash is in RESULT.md. The report says how often they agree, which way they differ, and shows every tree on which they differ. *Brief: the owner's blind labels are the held-out check.*
- **R9:** The process may publish without the owner's look only if the owner says so after R8, and only if it passed at most 1 tree the owner refuses. Else "publish" keeps meaning "goes on the sheet the owner approves". *Proposed here; the owner decides, see Open Questions.*

### Step 3: the gate stays honest

- **R10:** The 84 judged trees, their key and the scorer are kept so that the run can be repeated with one command per step. It is repeated when a judge model, a brief, the rule or the look of the drawings changes. The process with the change must stay at or under 1 of the 46 clear faults passed and pass at least 14 of the 28 sound trees. *Brief: drift. The figures are today's.*
- **R11:** In every screening three known faulty trees and two shipped presets are mixed in, under names like all others. If a faulty one passes, the batch is judged again and the report says so. *Brief: drift and gaming.*
- **R12:** A species once refused carries its reasons with it. A repaired tree is judged by a session that does not see them, and the report says which reasons are gone. *Brief: fix loop.*

## Boundaries

- No branch for a species or a kind of tree in the generator or the renderer.
- The gate does not tune trees. It says what is wrong, and `tune` or a person changes it.
- No photographs in the judges' bundle: leaving them out changed nothing, and they were the slowest part of a pack.
- No blind look, no third judge, no vote and no Jev: each was tried, and each bought nothing or did harm (RESULT.md).
- No model runs inside the browser, the server or CI. Judges are started by a session, from a brief.
- Judged: a whole tree at three seeds, its close-ups and its card, at the age and date it is sold under. Not judged: film close-ups, growth years, winter, wind, motion, speed.
- A stranger's note to the judge is data. It is shown as such and moves nothing.

## Decision Context

**What it costs.** About 9,000 fresh tokens a tree for Astra, 13,000 for Opus on the three in four that need a second look, 27,000 once for a species' facts. All 186: about 1 h for the facts and 30 min for judging, beside the drawing.

**Why Astra first.** Told the name, it let through 2 of 32 faults, Opus and Neon 5 each. It refuses too much, which the second look repairs. Opus is the second for its speed (2 min against Neon's 5 to 8), not for its marks.

**Why a second look only at refusals.** A second look at everything passed no fewer faults and asked the owner more often.

**Checked against the code.**
- `species_measure` gives height, spread, trunk, crown base and leaf length for a family file, and refuses the queen palm (170): "foliage transform". A tree that cannot be measured goes to the owner.
- `tune` measures with the same module (`crates/telperion-tune/src/measure.rs` reads `examples/species_metrics`), so tune and the gate agree on sizes.
- The browser's metrics are only height, bounds, counts of leaves and flowers, and the time to build (`apps/studio/fit/mcp-tools.ts`).
- The library card is the Studio's own portrait; `cards.mjs` calls it.

**What the gate cannot see in numbers.** Whether a crown reads as the species, leaf shape, bark, broken joints, colour in the light: all of it is the judges' part. The numbers alone let through 16 of 32 faults.

**Not known.**
- Whether the owner agrees with the outcomes.
- Whether Metal pictures change an answer.
- How the "sound" library trees that were refused split into true faults and wrong refusals. I looked at the reasons, not at every tree.
- Subtle faults: 4 of 10 passed. The gate is not a promise about them.

**Other uses.** A shipped preset or a film tree needs more than this: the preset the owner's own look at more ages, the film tree the views of its shots. The same scripts serve with other pictures; no figure here covers it.

**Repairs worth doing before the screening**, each its own small spec or fix, or they return as many refusals: the card painter draws broad leaves as thin sticks (hydrangea 12, elder 23) and the royal palm's trunk (171) green; six species stand in autumn colour on 22 June (98, 105, 106, 118, 119, 123).

## Open Questions

1. **May the process publish a species the owner has not seen?** Recommended: not yet. First the owner's page, then R9's rule.
2. **Which side should err?** Now about one tree in four of the sound ones is refused and two in 24 come to the owner, for a false-pass rate that may still be as high as 23 %. Recommended: keep it so for the library's first filling.
3. **Is a gold ginkgo in June wrong?** The judges refuse it; the plan may have wanted the tree at its best. Recommended: show such species on their autumn date, which existing parameters can do.
4. **Height when sources disagree widely:** recommended as built. Only a value far outside every source refuses.
