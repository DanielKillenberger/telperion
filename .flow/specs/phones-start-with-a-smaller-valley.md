---
id: phones-start-with-a-smaller-valley
title: Phones start with a smaller valley
after: [the-website-is-one-product-from-the-first-tree-to-the]
---

## Goal

A phone should be able to enter Landscape without immediately growing
the full desktop forest. A reported crash on an iPhone and high memory
use in a phone-sized browser prompted this change. The crash cause is unknown.

## Acceptance Criteria

- **R1** Start with eight real trees plus gifts and two growth workers on phones.
  Keep larger forests available by choice. Desktop defaults stay the same.
- **R2** Test the start settings. Measure peak page and graphics process
  memory before and after with the same phone viewport. Report whether
  growth finished and which devices were tested.

- **R3** Show the trees from the creek during growth. Tell visitors that
  selecting more trees uses more memory.
- **R4** On phones, release Studio and Landscape workers and renderers when
  cached for history navigation. Recover the view on Back and Forward.

## Boundaries

Keep the same generator, trees, growth,
rendering and controls. Memory across the whole visit and recovery from
device loss are separate work.

## Decision Context

Use the site's compact width with a coarse pointer to cover phones in
both orientations without changing a desktop window resized to that width.
The wind worker is independent of the workers that grow the trees.

## Evidence

[Phone measurements](../evidence/phones-start-with-a-smaller-valley/RESULT.md)

## Friction

Two launches without a hardware adapter cost about a minute. Use the
original measurement browser and check the adapter. A redundant Wasm build
cost another minute. Call the unit runner directly with current bindings.
Missing host libraries cost a minute for local WebKit setup. The media
runtime also lacked an audio sink, so this check used reduced motion.
These were local setup issues.
