---
id: the-engine-s-download-is-smaller-again
title: "The engine's download is smaller again"
after: [the-engine-s-download-is-smaller]
---

# The engine's download is smaller again

## Goal

`dist/telperion.wasm` holds 1,995,338 bytes on `45734b5ab`, 4,662 under the owner's ceiling of 2,000,000. Fruit in Unreal, joints, the counting of conifer leaves and prickles come on top. The engine does the same work in at least 60,000 bytes less.

## Acceptance Criteria

- **R1:** `npm run build` writes a `dist/telperion.wasm` of at most 1,935,338 bytes (host, 30 Dec 2026). The ceiling stays.
- **R2:** Every tree is the same to the byte: each shipped preset at two seeds, in all outputs, with motion, baked maps, two fields and three cuts. No entry point, feature or message goes.
- **R3:** Growing is no more than 2 % slower, on one machine by turns, before and after (host, 30 Dec 2026).
- **R4:** Each step is one commit, and its size is written down.

## Boundaries

- No parameter row, wire number or compiler profile changes, and no file moves.
- The flowers' and fruits' files (`foliage/bloom*`) are left alone: #587 rewrites them.

## Decision Context

- **One copy where many were compiled.** The compiler writes a small function out in each caller, a generic one for each type. Where that is cold, or where a call costs next to nothing, one copy stands. The attribute applies on wasm only for all that growing calls often, so the native engines are built as before.

## Evidence

[RESULT.md](../evidence/the-engine-s-download-is-smaller-again/RESULT.md)
