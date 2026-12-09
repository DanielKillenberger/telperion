---
id: fn-17-first-external-engine-integration
title: First external engine integration
after: fn-22-hero-tree-through-a-rust-wgpu-renderer
---

# First external engine integration

## Conversation Evidence

> user: "those specs are excellent can you $flow-next-capture them?"

This approves the preceding seven-item roadmap, including this outcome. [paraphrase]

## Goal & Context

Prove the generator in one actual external engine or block-world consumer, using the output representations that consumer needs. [paraphrase]

## Architecture & Data Models

Keep one lean, engine-independent core with small boundaries between botanical state and requested representations. [strategy:The core and integration]

## Acceptance Criteria

- **R1:** Select and document one concrete integration target and demonstrate reproducible tree generation in its running environment; unsupported capabilities are stated explicitly. [paraphrase]
- **R2:** The consumer requests appropriate structure, meshes, foliage or fields without constructing unused representations. If a block-world target is chosen, demonstrate field-to-block consumption without a wood surface mesh; no error surface beyond R3. [strategy:The core and integration]
- **R3:** Demonstrate ownership, updates and disposal, with explicit handling of generation failures, invalid requests and resource limits. Measure complete integration latency and memory on a reproducible scene. [inferred]

## Boundaries

One concrete integration first; a universal adapter framework and simultaneous support for multiple engines are outside this pass. [inferred]

## Decision Context

Target selection is the first bounded investigation. This uses the shared core and does not inherently depend on legendary trees, materials or GPU acceleration. Coordinate required growth/detail support with the chosen consumer. [inferred]

## Requirement coverage

| Requirement | Task |
|---|---|
| R1–R3 | TBD during planning |
