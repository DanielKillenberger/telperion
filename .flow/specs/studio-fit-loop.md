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

## Digest

No inferred requirements. One drawer supports both the browser and local loop.

| In | Out |
|---|---|
| R1–2 session, tools and timeline | changing the generator |
| R3–4 pairing and browser sign-in | hosting credentials |
| R5–6 UI, export and checks | publishing or merging |

No open product questions.
