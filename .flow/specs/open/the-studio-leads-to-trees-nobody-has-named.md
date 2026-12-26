---
id: the-studio-leads-to-trees-nobody-has-named
title: The Studio leads to trees nobody has named
after: [the-studio-blends-trees-by-the-core-s-rule]
---

## Goal

A visitor of the Studio reaches trees that are not in any list, sees many of them at once, follows the ones they like and keeps one with its recipe.

Owner, 26 Dec 2026: "what i value most is that we have the continuous tree space to be explored", "we have a couple trees we tested but really we have so much more in that tree space waiting to be discovered", and "we should invite people to add their own findings and species".

What was measured on 26 Dec 2026 (core at 986d916be, points drawn by rules written down first, judged by one pair of eyes):

- Blends of whole species mostly look like their neighbours. New kinds appear when shape, leaves, bark, roots and flowers each come from different species, and more of them when a part is pushed beyond its species.
- Mixed parts inside the known trees, no palm: of 60 points 51 good, 9 with one fault, 0 bad. Pushed beyond: 20, 17 and 23. At half the push 22 of 30 bad points stand, at a quarter 28.
- Rows drawn one by one give no believable tree. Rows of one part must move together.
- Any palm in the shape breaks the tree: 14 of the 21 bad points of the first 80.
- The map today reaches 30 of the 220 sets of three species, never beyond a species, and never leaves from one and shape from another.

## Acceptance Criteria

- **R1** "Somewhere new" shows a sheet of about a dozen small grown trees, each with its parts from its own pair of species. The palm gives no shape. Every one is grown, not drawn from a store of pictures. The first tree of the sheet shows within 2 s on a desktop, the rest follow one by one.
- **R2** Opening one makes it the Studio's tree: close up, by age, by seed, exported and published like any other. Back returns to the same place on the same sheet. On a desktop one can step to the next tree without going back.
- **R3** "More like this" gives a sheet of small steps around the open tree. A part can be held (keep this crown) while the others change. A held part also stays put in "Further out".
- **R4** "Further out" is one control for how far the parts are pushed beyond their species. When a tree fails the check, the Studio walks back towards the known trees until it passes, says so in plain words, and offers to show the failed tree anyway. Bark and leaf colour have their own limit.
- **R5** The check reads the grown tree and its recipe, no picture: refused or under 2 m; over 90 times as tall as thick, or a crown narrower than 22 % of its height; under 900 leaves; palm in the shape; bark or leaves of a colour no bark or leaf has. It lives in one place, shared with the checks an AI client gets, warns and never forbids a visitor's own tree. It is run on 60 new points judged by eye beforehand; at least 54 agree.
- **R6** The open tree says which known species its shape is nearest to, and where its leaves come from. The sheet carries no such labels: a white blossoming tree labelled "near Norway spruce" reads as a mistake. "Not in our library" is said only after comparing with the library. The number of kinds is not advertised as endless.
- **R7** Three seeds of the open tree can be seen side by side.
- **R8** A visitor on a phone (390 x 844) can do all of it with a thumb. Pictures of both sizes are looked at, and the owner sees the screens before the build and the result before the merge.
- **R9** The same steps are open to an AI client through the Studio's tools: a new point, more like this, further out.
- **R10** A find can be kept on the device without being published, and opened again later.

## Boundaries

- Nothing enters the library by itself; publishing stays the visitor's act, and a find is published as what it is, not as a species.
- No learned model and no scoring of beauty.
- No species branch in the generator or the renderer. Which rows form a part is a table.
- A real passage from palm to branching tree is not part of this.

## Decision Context

- A mockup with two layouts was made on 26 Dec 2026 for the owner: (A) the sheet fills the screen, then the open tree does; (B) one tree is always open with the sheet beside it. The maker and the host recommend A. The owner's choice is written here before the build starts.
- Two pull requests: R1, R2, R6, R7 and R10 first, then the rest.
- `anyone-can-say-which-tree-cannot-be-grown-yet` takes the visitor whose tree is not in the space at all.

## Open Questions

- Layout A or B: with the owner.
- Whether published finds stand among the species of the library or on a shelf of their own: with the owner; recommended is a shelf of their own.
- How long a sheet of twelve takes on a phone is unknown. Measured first; it decides whether a phone sheet starts with fewer.
