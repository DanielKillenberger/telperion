---
id: fn-16-environment-and-damage-response
title: Environment and damage response
after: fn-11-growth-over-time
---

# Environment and damage response

## Conversation Evidence

> user: "those specs are excellent can you $flow-next-capture them?"

This approves the preceding seven-item roadmap, including this outcome. [paraphrase]

## Goal & Context

Make light, competition, pruning and breakage influence a tree's subsequent growth rather than merely altering its current appearance. [paraphrase]

## Architecture & Data Models

Keep one lean, engine-independent core with small boundaries between botanical state and requested representations. [strategy:The core and integration]

## Acceptance Criteria

- **R1:** Defined light and competition conditions change subsequent growth in observable, species-plausible ways; no error surface beyond R3. [paraphrase]
- **R2:** Pruning and breakage alter structure and future development while preserving the surviving specimen; no error surface beyond R3. [paraphrase]
- **R3:** Compare controlled scenarios with identical starting specimens and documented event histories. Repeated or invalid damage, empty surviving structures and resource limits have explicit behavior; report fidelity and runtime limits. [inferred]

## Boundaries

A full ecosystem, climate model, root/soil simulation and every disease are outside this initial response model. [inferred]

## Decision Context

Depends on growth over time, whose first implementation (fn-11) fn-181 removed on 2026-10-02; it now waits for the growth rewrite's own spec. Wind animation and legendary templates are not prerequisites for applying explicit damage events. [paraphrase]

## Requirement coverage

| Requirement | Task |
|---|---|
| R1–R3 | TBD during planning |
