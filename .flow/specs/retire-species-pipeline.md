---
id: retire-species-pipeline
title: Retire the species onboarding pipeline
---

## Goal

Remove the old species runner and its records so that contributors can build and test the shipped generator without maintaining that workflow.

## Acceptance Criteria

- **R1** Remove the Jev crate, suite, receipts, release dependency and onboarding commands. Keep CI and local checks for core, render, Wasm, Node and the package.
- **R2** Move all six pins byte for byte into core tests. Preserve the capability vocabulary checks and studio look tests after deleting the packets and runner.
- **R3** Delete the catalogue, obsolete tools and instructions, retire the one-spec rule and archive fn-56 as superseded. Search live files for stale references.
- **R4** Preserve all eight preset tables, identity digests, generator, renderer, package exports, compiled artifacts and budgets. Run both guards, formatting, npm tests, artifact budgets and the full gate. Report GPU contention without disturbing training.

## Boundaries

No replacement workflow, species, release, version bump, changelog or merge. Leave capability and geometry benchmark implementations intact.

## Decision Context

The operator requested removal after the 13 December audit. On 3cc8b1823 the 118 catalogue files include six pins. Core tests also read required capabilities from species packets. Studio tests call the retiring binary. Keep the names and a captured runner output as independent test inputs. Removing npm commands necessarily changes package metadata. The distribution files remain the comparison target.

The host confirmed that package.json and README.md may differ in the tarball. Compare every other member by SHA-256. The studio continues to open existing looks, without suggesting the removed commands. The fn-58 experiment keeps its results and points to the last revision with its scripts.

## Friction

- The baseline build waited about a minute for the shared queue. Stagger concurrent local builds.
- Browser WebGPU was unavailable. Checking the served component and standalone runner cost another minute. Use a machine with an available hardware adapter.
- Training held 8,342 MiB during the four-minute test run. Schedule hardware verification on a free card.
- The read-only reviewers could not acquire the queue lock. Each lost one command and read the prepared diff and files directly. Provide file-only review briefs in that sandbox.

These are local scheduling or sandbox constraints. No repository change is needed.

## Digest

No inferred requirements or open questions. Retire onboarding and preserve product behaviour. R1 covers build wiring, R2 fixtures, R3 retirement and R4 verification.
