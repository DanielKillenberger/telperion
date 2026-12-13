---
id: public-tree-library
title: Public Tree Preset Library
after: [studio-tree-previews]
---

## Goal

Publish a Studio specimen immediately and open it in the same grower by URL, without rebuilding Wasm or waiting for approval.

## Acceptance Criteria

- R1. Generate a deterministic catalogue revision. Check exported or fetched entries against current Wasm and report stale entries with the exact refusal.
- R2. Seed eight frozen official families. Browse lightweight published cards by text, tag, tier and cursor. Fetch full data and immutable WebP separately.
- R3. POST accepts one self-contained family with matching seed, age, versions, provenance, metrics and one Studio thumbnail. Refuse unknown, retired or invalid rows by name, cap JSON at 32 KiB and WebP at 60 KiB and 512 pixels per side. Keep references as URLs and attribution.
- R4. Require Turnstile except explicitly local localhost development without a secret. Salt and hash IPs. Enforce five publishes per rolling hour and twenty per day (429 with retry delay), 10,000 community trees and 1 GiB configurable defaults (503). Protect community deletion by Access and admin token.
- R5. Desktop and phone Studio browse, load and publish in place with a copyable link, named refusals and static built-in fallback. Test handlers, UI and bundle isolation, document deployment and verify with repository gates and independent review.

## Boundaries

No release, production deployment, photo store, approval queue, generator changes or interruption of unrelated GPU work.

## Decision Context

The owner chose instant publication, bounded storage and runtime data on 13 Dec 2026 and assigned Astra to build. origin/master generates the browser table through parameter_reference.rs. Eight serialized presets measure 6,743–7,446 bytes. Deprecated rows still occur in these families. Retired rows are absent from the catalogue.
[inferred] Reserve space and a rate slot in one D1 transaction before writing R2. A private reservation counts against capacity even during a storage failure. Access guards the admin path at the edge and the function checks a separate bearer secret.

The host confirmed on 13 Dec 2026 that the photo restriction excludes separate photo uploads and hosting fields. Studio captures one thumbnail. Treat that image as untrusted. The server checks the WebP envelope, size and dimensions but cannot attest to its subject. The owner’s free-tier design excludes regenerating trees on the server. Serve the single image with nosniff and sandbox CSP, limit intake and allow removal through the Access-protected admin route. Immutable copies may persist in caches.

## Friction

13 Dec 2026. Neither MergeFoundry nor headless Vulkan could access an adapter while unrelated ML used 8,342 MiB. Isolating the controls with renderer startup held pending cost about two minutes. Recheck GPU rendering when memory is free. This is local to the machine and requires no product change.

## Digest

[inferred] Count in-flight writes. Publish one recipe and portrait, browse or load by id, and reject invalid or over-budget writes. Deployment stays with the operator. No open product questions. [Verification](../evidence/public-tree-library/RESULT.md)
