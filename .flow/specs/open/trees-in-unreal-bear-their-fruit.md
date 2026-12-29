---
id: trees-in-unreal-bear-their-fruit
title: Trees in Unreal bear their fruit
after: [a-palm-flowers-and-fruits-among-its-fronds, fruit-grows-wings-and-flat-pods-and-flowers-fill-with-petals]
---

## Goal

A tree that bears fruit in the browser bears it in Unreal too. Today Unreal draws a tree's flowers and no fruit at all: the C interface hands over the flowers and their opening time, but not how far a fruit has grown or ripened, and the plugin's material shrinks each flower to nothing outside its flowering window (read in the code by the builder of `a-palm-flowers-and-fruits-among-its-fronds`, 29 Dec 2026).

## Acceptance Criteria

- **R1:** A cherry and a coconut palm show their fruit in Unreal in the season they show it in the browser, at the same size and ripeness, checked in the running editor and shown side by side.
- **R2:** On a tree that flowers all year, each cluster flowers in its own month. Today the material limits the opening time to 1, so some would flower in the wrong month.
- **R3:** Wings, pods and full petals drawn in the browser are drawn in Unreal.
- **R4:** A cut and a fallen piece keep their fruit.
- **R5:** A tree without flowers or fruit costs what it costs today, and the frame time of a fruiting one is measured and stated.

## Boundaries

- No new kinds of fruit.
- Light passing through thin fruit is `sunlight-shines-through-thin-fruit-and-wings`.

## Decision Context

- Its own spec so that palms reach the browser without waiting for a rebuilt material (host, 29 Dec 2026).
- It waits for the palm and the fruit work, whose new parts it has to draw.

## Open Questions

- Whether ripeness needs new fields in the C interface or follows from fields already there.
