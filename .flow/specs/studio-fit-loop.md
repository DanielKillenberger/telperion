---
id: studio-fit-loop
title: Fit a tree in Studio with a subscription or browser sign-in
---

## Goal

Feed notes, research links and reference photos to a vision model in Studio,
watch it change the tree, correct it by hand and export the chosen step.

## Acceptance Criteria

- **R1** Amend targets, reference notes and images and sourced rows after init.
  Record amendments. Keep self-contained wire family.json beside each point.
  Export family, seed, age, metrics, provenance with row citations and schema_revision.
- **R2** Share get_dials, apply_patch, capture_view and revert_to_step across
  providers and tune. Use live catalogue rows, values, bounds, units and dormancy.
  Refuse bad or unsourced changes by name. Show manual and model changes in one
  branching history with one-click revert. Capture the live canvas or tune sheet.
- **R3** Pair one local session to dev or an explicitly allowed public origin
  with a random pairing code. Bind only 127.0.0.1. Provide Vite middleware,
  standalone command and skill for signed-in coding agents. Show shell changes
  within a second, write Studio edits to tune and store research under refs.
  Keep server code and secrets out of dist-site.
- **R4** Offer direct OpenRouter OAuth PKCE with state validation and a
  provider registry. Explain subscription versus OpenRouter billing. Keep
  OpenAI, Anthropic, Gemini and OpenRouter keys secondary, collapsed and
  browser-only. Send credentials only to the selected provider.
- **R5** Fit works at 1280×900 and 390×844 with drop-in images, chat,
  clickable diffs, refusals, timeline and library payload preview.
- **R6** Rust and Vitest coverage, live proof, independent review through SHIP,
  guards, npm test, tune tests and full gate. Report GPU contention separately.

## Boundaries

No publication service, consumer credential extraction, server model keys,
package version changes, changelog edits or merge. Stack on PR #194.

## Decision Context

No library schema or Fit spec was present at dispatch. The supplied fields
define revision 1. The tune brief fixes age and seeds for cross-step comparisons.
Studio uses the render stage for browser builds. Local agents own their CLI
sign-in and can inspect the sheet directly.

Integration with the Public Tree Library (#198) and the Explore tab (#196),
13 Dec 2026: Fit owns the editor's params, and Explore previews the tree
space over them. Library's Publish sends the row citations Fit holds for the
current step, `provenance.rows`, as the tree's `provenance.citations`
(`tests/public-library.test.ts` holds that the schema accepts them).

### Acceptance examples agreed with the host

1. With only a signed-in coding agent, send a prompt and photo from Fit to
   refs, read them in the agent, inspect a sheet, patch, see the result in
   Studio and return feedback through the ledger. Repeat with a correction.
   Test this without provider credentials. Browser turns use the same four
   operations via JSON. For blocked research links ask for pasted text.
2. After a brief amendment, judge even an older step against current targets
   on read. Historical files retain the original judgment. Export the first
   seed embedded in family, its individual metrics and the row citations
   inherited along the selected branch, preserving a patch's original source.
   Keep the aggregate judgment separate. Include core_version and provenance.rows.
3. An edit based on an older step branches explicitly or receives stale-step.
   Capture immediately after a slow edit must await the matching rendered tree
   or report pending or refused. Never send the prior tree as the new one.

## Digest

No inferred requirements. One drawer supports both the browser and local loop.

| In | Out |
|---|---|
| R1–2 session, tools and timeline | changing the generator |
| R3–4 pairing and browser sign-in | hosting credentials |
| R5–6 UI, export and checks | publishing or merging |

No open product questions.

## Friction

- The cockpit browser lacked a WebGPU adapter. About a minute went to
  trying the fallback. The host browser needs a hardware adapter, a local
  setup issue outside the repository.
- Parallel picture tests lost the GPU during a browser probe. The first
  picture run cost 19 seconds. Serial tests passed alongside training.
  Keep device checks sequential on this workstation.
- Editing the CI key inputs during npm test invalidated the gate fixtures.
  The 56-second run was repeated successfully with stable inputs. Finish
  those edits before launching the suite.
