---
id: the-studio-lets-you-play-the-wind-and-catch-a-gust
title: The Studio lets you play the wind and catch a gust
---

## Goal

In the Studio a person sets the wind by hand and lets a gust go through the tree when they want it, so that wind can be shown on purpose and filmed. Owner, 28 Dec 2026: before the video.

## Acceptance Criteria

- **R1** A control sets the wind from still to strong; the tree follows without a jump.
- **R2** A button sends one gust through the crown: it rises, passes and dies away.
- **R3** A short timeline shows the wind of the last and the coming seconds, and dragging on it draws the wind that will blow. The same drawn wind blows with the same strength each time.
- **R4** It works on a desktop (1280x900) and on a phone (390x844), readable without zooming, and hides with the rest of the panel for a clean picture.
- **R5** Live check in the browser; screenshots of both sizes.

## Boundaries

- The wind's law in the engine stays as it is; this only sets its input.
- No sound.

## Decision Context

- The Studio's look follows its present design; calm, no extra ornament.
- Host, 29 Dec 2026. Exact repeat of the sway was dropped because nobody needs it and it costs a renderer entry. The same strength curve repeats while the crown keeps moving naturally.
- [The existing inputs](../../evidence/the-studio-lets-you-play-the-wind-and-catch-a-gust/RESULT.md) take a changing wind strength and a gust. The renderer keeps its own clock.
- Host, 29 Dec 2026. Give the moving tree the full space above Wind. Group the desktop controls in two rows, highlight Send gust, show a drawing hint and offer Hide controls on desktop as on phone. [Studio checks](../../evidence/the-studio-lets-you-play-the-wind-and-catch-a-gust/RESULT.md) cover both layouts.
