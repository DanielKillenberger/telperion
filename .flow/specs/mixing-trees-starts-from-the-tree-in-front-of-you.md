---
id: mixing-trees-starts-from-the-tree-in-front-of-you
title: Mixing trees starts from the tree in front of you
---

# Mixing trees starts from the tree in front of you

## Goal

Mixing trees is the plainest way to feel that the tree space is continuous, and today it is hidden and arbitrary. It is reached through a menu entry "Blend trees", always opens with Oregon white oak and Norway spruce whatever tree the person was looking at, and offers two plain drop-down lists of names, letters A and B, and a table of parameters.

Owner, 28 Dec 2026: "blending trees needs to be more accessible and not just pick random two trees to blend between. also there's a bug in the UI in that section". The bug: the badge "A 50% B 50%" lies on top of the Light, Wind and View buttons.

After this, a person looking at any tree can say "mix this with another", choose the other by its picture, and slide between them while seeing what lies on the way.

## Acceptance Criteria

- **R1** The shares no longer cover the bar's buttons, at 1280x900, 1920x1080, 3440x1440, 390x844 and 375x812, with two and with three trees. A browser check fails on today's page and passes after.
- **R2** The first tree is the one the person has open, with its own age, seed and changes, whether it is a known species, a found tree, a Library tree or one they shaped themselves. Nothing is mixed until they choose the second tree. No fixed pair is ever chosen for them. An address that names a mix still opens it as it was.
- **R3** The second tree is chosen by picture, with search by name. Trees worth trying stand first, chosen by a stated rule from the tree in hand (near relatives in the space and strong contrasts, both named as such in plain words), then the known species. The pictures are the ones the page already has; no tree is grown just to fill the chooser.
- **R4** Mixing is one visible action where a tree is shown: in the Studio beside the tree, and in Explore, where two trees can also be picked together. It is not only a menu entry.
- **R5** While mixing, both trees are seen by picture and name at the two ends, with a few steps between them that can be tapped. The slider keeps following the finger. If pictures of the steps would cost more than the page can spare on a phone, say so with the measurement and show the steps without pictures.
- **R6** The words are a person's: names and shares, no letters A and B, no "2-tree line", "triangle" or "tree-space blend". A third tree is added from inside a mix. The table of differing parameters stays, closed, for those who want it.
- **R7** "Keep this tree" makes the mix an ordinary tree in the Studio that says what it was mixed from, and leaving a mix returns to the tree the person came from, unchanged. Back and forward work.
- **R8** Screens at desktop and phone size are looked at at full size by the builder and by the host against the owner's design rules (readable at rest, touch targets of 44 px, no layout jumps), with keyboard and screen reader names in place.

## Boundaries

- The core's blending rule does not change, and no parameter is added.
- The site's design (colours, type, cards, bar) stays that of the overhaul of 27 Dec 2026.
- The space map keeps working; whether it moves into Explore is the builder's proposal to make, not to build unasked.
- Memory on a phone does not grow against master for the same visit.

## Decision Context

- The badge comes from `Weights` in `apps/studio/Explorer.tsx`, put into the bar by `GrowerDev.tsx` while `explorer.css` still places it as a floating pill (read on master dfa432a4d). The mend of the overlap alone may land earlier with the page's other repairs.
- `fallback` in `apps/studio/Explorer.tsx` holds the three fixed trees.
- Built by gpt-6.3-astra: the owner chose it for the overhaul of the website (27 Dec 2026).

- On 28 Dec 2026 the owner saw the desktop and phone proposals and said "you can ship the new mixing looks good!" See the [desktop](../evidence/mixing-trees-starts-from-the-tree-in-front-of-you/desktop.jpg) and [phone](../evidence/mixing-trees-starts-from-the-tree-in-front-of-you/phone.jpg) sheets.
- The host approved Mix beside More like this and the two-card choice in Explore. A chooser shows three known species nearest and three farthest by straight-line distance on the map’s crown habit and apical control axes. Catalogue order breaks ties. Other species, kept trees and the Library follow. Choosing uses the pictures already available.
- The first tree supplies the seed for the whole mix. The steps are one quarter, one half and three quarters of the way to the second tree. With a third tree, moving one share preserves the ratio of the others and divides the remainder evenly when both were zero. The obsolete triangular control and the two tests of its coordinate projection retire together. The new checks cover the share rule including its endpoints. The map stays in Studio under Compare in detail.
- The original address for equal parts oak and spruce was just `/blend`. Keep those addresses readable. Entering from a tree now always asks whom to mix it with. A visit occupies one history entry as the shares change. Keep this tree opens the ordinary editor, with Shape closed on a phone, and retains the names and shares.
- The host clarified the memory boundary on 28 Dec 2026 for the cost of the step pictures. The same phone visit with them must add at most 50 MiB and stay below 750 MiB. Draw the pictures in series after the main tree stands. The [measurements](../evidence/mixing-trees-starts-from-the-tree-in-front-of-you/RESULT.md) include the two agreed pairs, the method and its limits.
- On 28 Dec 2026 the host chose named steps for a pair too large for a second grower on a phone. The first settled mix supplies the measured foliage count. At 250,000 instances and above, the steps read “More oak”, “Half and half” and “More spruce” in the measured example. After reading back the stage added 45 MiB on that visit, the host decided on names alone. The stage itself can pass 750 MiB even with no pictures. This is outside the cost of adding previews. The threshold separates the two measurements and never limits growth. The desktop always draws the three steps.
- In review the host asked for a larger three-tree view on desktop and for the step pictures to match the portraits. Use the width above the controls for a spreading crown. Turn the small portraits to the same side and show fine leaves in the clearing’s warmer, lower light.

- On 28 Dec 2026 the host asked the render check to wait until the current tree is drawn. A submitted oak still showed the previous beech in the check. Keep the distinct-picture assertion and prove it catches a repeated tree.

## Open Questions

None for the owner. The host judges the look; the owner can veto.
