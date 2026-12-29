---
id: our-trees-do-not-overflow-unreal-s-shadow-queue
title: "Our trees do not overflow Unreal's shadow queue"
---

## Goal

A level with a handful of our trees starts without Unreal's warning `[VSM] Non-Nanite Marking Job Queue overflow`.

Who asked: the host, 29 Dec 2026. The warning appeared once in the editor and once in a packaged game with nine trees during the plugin's trial for 0.7.0.

## Background

What overflows, how often and what it costs is not known. An overflow may mean missing or late shadows, which nobody has looked for yet.

## Acceptance Criteria

- **R1** The cause is named from a run: the same level with one tree, then with more, and with plugin 0.6.2.
- **R2** Whether shadows are wrong or late when it happens is shown in pictures.
- **R3** The nine trees start without the warning, and shadow time per frame does not rise, both measured.

## Boundaries

- Raising Unreal's own limit in the user's project is not a cure; it may be named in the guide.
