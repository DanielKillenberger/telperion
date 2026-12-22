---
id: studio-on-a-phone-shows-the-tree-first
title: Studio on a phone shows the tree first
---

# Studio on a phone shows the tree first

## Goal

On a phone the tree fills the screen, and the controls stay out of its way. Owner, 22 Dec 2026: "just fix the phone UI ... it encroaches on a lot of the screen space and blocks too much of the screen. And also I think the hide UI button isn't clearly available."

## Findings (host, read in the code on 22 Dec 2026, master eb7b487aa)

- At 390 x 844, `apps/studio/grower-dev.css` gives the tree about 274 px of height, a third of the screen: `max(130px, 100% - 307px - 263px)`, with a 215 px top margin. The rest is the header with links and credit, the lighting row, the Orbit / Push branches / Colliders row, and the bottom block with age, five year buttons, three growth buttons, wind, seed, view and reframe.
- With the panel open the tree gets 36 % of the height less 124 px, about 180 px.
- There is no way to hide the controls on a phone. The button at the top right (`GrowerDev.tsx:1158`) reads "Show" and opens the larger panel; closing that brings the bottom block back. The rule that hides the bottom block when the panel is closed applies from 961 px of width only.
- The button's title names the key H, which a phone does not have.
- Not seen running: the chat's browser has no WebGPU. The sizes are computed from the style sheet.

## Design (host)

1. **The tree is the background.** The canvas covers the whole screen, behind the controls, and the tree is framed in the part they leave free.
2. **A slim top bar.** Species and age on the left; one menu button and one hide button on the right. Grove, Landscape, Share, Two Trees, Export and the credit move into the menu.
3. **One small bottom bar.** The age slider with its number, and at most five labelled buttons that each open one sheet: Grow, Light, Wind and push, Seed and view, Edit. The names may change if the grouping reads better.
4. **One sheet at a time**, no taller than its content and at most 45 % of the height, closed by a swipe down, by its button, or by a tap on its button again. The tree stays visible and live while a slider is moved. The full editing panel may be taller, with a clear close button.
5. **Hide is obvious.** The hide button carries an eye icon and the word Hide. Hidden, only the tree and one small labelled Show button remain, in the same corner. Orbit, zoom and pushing keep working. A tap on the tree does not bring the controls back by accident.
6. **While a finger moves the tree**, the controls may fade; they return when it lifts.

## Acceptance Criteria

- **R1** At 390 x 844 and 375 x 812, resting, controls cover at most 25 % of the screen, and the tree's frame gets at least 65 % of the height. Measured before and after.
- **R2** Hide and Show work in one tap each, are labelled in words, are at least 44 px, and sit clear of the notch and the home bar.
- **R3** Every function reachable on a phone today is still reachable, in at most two taps from the resting view, or three inside the editing panel. A list in the evidence shows each one.
- **R4** Text is at least 12 px, controls at least 44 px, nothing overlaps or runs off the side, also at 320 px width, in landscape, and with the keyboard open on the age and seed fields.
- **R5** Showing and hiding does not make the tree jump: it glides to its new frame or stays put.
- **R6** Screen readers get names and states, and focus moves into a sheet and back.
- **R7** Desktop looks and works as before, shown by pictures. The Blend and Two Trees screens get the same treatment on a phone or are shown to be usable as they are.
- **R8** Screenshots of the resting view, each sheet, and hidden, on both phone sizes and one desktop size, looked at by eye. Not only passing checks.

## Boundaries

- The Studio only. Landscape and Grove are looked at, and problems reported, not fixed.
- No new functions, no renderer change beyond framing the tree in the free area.
- Say "parameters", never "dials".

## Decision Context

- Owner, 22 Dec 2026: fix the phone layout now; photo mode waits.
- Builder, 22 Dec 2026: the five buttons are Grow (with the seed), Light, Motion, View (with Colliders) and Edit. On its side a phone opens sheets at the right. The canvas keeps its size and the stage turns and steps back the eye (`packages/render/free-frame.ts`), so nothing is reallocated as a sheet opens. `RESULT.md` in the evidence says why.
- Owner's standing rules: readable at rest on a real phone, native gestures over extra buttons, calm screens.

## Open Questions

- None.
