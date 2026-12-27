---
id: the-studio-leads-to-trees-nobody-has-named
title: The Studio leads to trees nobody has named
after: [the-studio-blends-trees-by-the-core-s-rule]
---

## Goal

The Studio opens on trees nobody has named. A visitor sees many at once, goes on from one they like in any direction, as far as they want, and claims what they find: they give it a name and put it into the library under their own.

Owner, 26 Dec 2026: "what i value most is that we have the continuous tree space to be explored", "we should invite people to add their own findings and species", "really cool suggestions", and "yes i do want to make it clear that you can explore anywhere". On odd trees: having ugly trees in there is totally fine. On 27 Dec 2026 the owner accepted the screens of the mockup and added: "Make sure that for the exploration that people can claim their tree, name it, and put it into the library. That should be also on the webpage."

What was measured on 26 Dec 2026 (points drawn by rules written down first, judged by one pair of eyes):

- Blends of whole species mostly look like their neighbours. New kinds appear when shape, leaves, bark, roots and flowers each come from different species, and more of them when a part is pushed beyond its species.
- Mixed parts inside the known trees, no palm: of 60 points 51 good, 9 with one fault, 0 broken. Pushed beyond: 20, 17 and 23. At half the push 22 of 30 broken points stand, at a quarter 28.
- Rows drawn one by one give no believable tree. Rows of one part must move together.
- A palm mixed into another tree's shape breaks it: 14 of the 21 broken points of the first 80.
- Sheets chosen for looks: 34 of 72 trees striking, against 35 of 120 without choosing. The rule's own test gave 15 of 36 against 14 of 36: it removes dull trees more than it finds striking ones.
- Twelve trees ready in 18 s, each 4 to 7 s of work, with 8 workers.

## Acceptance Criteria

- **R1** The Studio opens on the sheet (layout A: the sheet fills the screen, then the open tree does). A switch "Explore | Known trees" is always visible and keeps its place. A link to a named tree still opens that tree.
- **R2** The first sheet is there at once: 24 hand-picked finds, as pictures of the version that ships, made again by a command whenever the generator changes, with a test that they are current. While they are looked at, the next sheet is grown on the visitor's machine. "Twelve others" never runs out and never repeats a tree within a visit. How long a grown sheet takes is measured on a desktop and on a phone, and trees appear one by one.
- **R3** Four moods narrow the sheet: In blossom, Umbrellas, Red and gold, Small trees. A mood is a rule over rows and the grown tree, in a table.
- **R4** Opening a tree makes it the Studio's tree: close up, by age, by seed, exported and published like any other. Back returns to the same place on the same sheet. On a desktop one can step to the next tree without going back.
- **R5** "More like this" gives a sheet of small steps around the open tree. Crown, leaves, bark and flowers can each be kept while the rest changes. What is kept also stays in "Further out".
- **R6** "Further out" goes on from the open tree in a direction, again and again, beyond the known species. It ends only where nothing can be grown, or where what grows is no tree. A step that ends there is walked back to the last one that stands, says so in plain words, and another direction is offered. Odd and ugly trees are kept and never warned about.
- **R7** One place decides "cannot be grown, or is no tree", from the grown tree and its recipe, no picture: refused, a number that breaks, a bare pole or stub. Its bounds are set on points judged by eye beforehand and tested on 60 new ones; at least 54 agree, and every disagreement on a tree that stands is named. Being odd, thin, sparse or strangely coloured is never a reason. A second rule, separate from it, chooses which trees a sheet leads with, by looks and difference from each other. It chooses, it never forbids. Both are shared with the AI client's tools.
- **R8** The open tree says which known species its shape is nearest to and where its leaves come from. The sheet carries no such labels. "Not in our library" is said only after comparing with the library. No count of kinds is shown.
- **R9** Several ages and several siblings of the open tree can be seen side by side, for any tree.
- **R10 Claim it.** On every open tree one clear action, "Claim this tree": the visitor names it, says who found it, and it stands in the library, through the way of publishing the library already has. A few taps, no menu of parameters. Its card shows the name, the finder, the day, and that it is a find and not a species. Its recipe grows the same tree again. A tree somebody has already claimed says so and by whom, and offers to go on from it; what counts as the same tree is written down. The visitor gets a link to their tree to share.
- **R11** A find can also be kept on the device without being published, and opened again later.
- **R12** The landing page says and shows it: explore anywhere, find a tree nobody has named, claim it, name it, put it into the library. It leads into the explorer, and shows real finds once there are some. The README says the same.
- **R13** A visitor on a phone (390 x 844 and 375 x 812) can do all of it with a thumb. Pictures of both sizes and of 1280 x 900 are looked at, and the owner sees the result before the merge.
- **R14** The same steps are open to an AI client through the Studio's tools: a new point, more like this, further out, keep a part, claim.
- **R15** Growing never blocks the page. A sheet that is left stops its growing, and memory after 20 sheets is no higher than after 3, within the measured noise.

## Boundaries

- Nothing enters the library by itself; claiming is the visitor's act.
- Finds have a shelf of their own beside the species, so that a search for a real species does not end at an invented one.
- Only the owner deletes library trees.
- No learned model.
- No species branch in the generator or the renderer. Which rows form a part is a table.
- No generator parameter is narrowed to avoid odd trees (owner, 26 Dec 2026).
- A real passage from palm to branching tree is not part of this. Until it exists, a palm goes on only among palms.
- The words never say "first", nor how many kinds there are, and claiming never sounds like a legal right.

## Decision Context

- 26 Dec 2026, owner: layout A, the sheet, then the tree.
- 27 Dec 2026, owner: build the explorer as shown in the mockup, and claiming a tree is part of it, on the web page too.
- 26 Dec 2026, replaced: an earlier version of this spec failed trees for being thin, narrow, sparse or oddly coloured. The owner found that harsh; only a broken tree counts as one.
- Two pull requests: R1, R2, R4, R7, R8, R10, R11, R12, R13 and R15 first; then the rest. The first shows only controls that work.
- 27 Dec 2026, builder: a phone starts with twelve like a desktop. At phone size a grown sheet took 22 to 29 s, one tree about every 2 s, after 24 that are there at once; a real phone is still to be timed. Numbers: `.flow/evidence/the-studio-leads-to-trees-nobody-has-named/RESULT.md`.
- 27 Dec 2026, builder: two trees are the same tree when all their rows and their seed agree, whatever their age (`library/claim.ts`).
- 27 Dec 2026, builder, second pull request:
  - A step moves whole parts of a tree by a share of what lies between two known trees, from wherever the tree stands. So it leaves the known trees behind, and never draws a row by itself. A small step is 12 to 35 % of that, one step further out 30 %, walked back a quarter at a time where it ends in no tree. It ends only where nothing can be grown or no tree stands; how long a tree takes to grow is never an end. Sizes move by ratio, so none passes through zero.
  - Only one palm is known. It goes on by the differences between other trees, in the rows that do not make it a palm; those never move. In 14 small steps and 5 directions of up to 4 steps all of them stood.
  - What is kept: the foot of a tree stays with its crown.
  - An address holds the way to a tree, not its rows: where it began and every step (`apps/studio/explore/address.ts`). A link made before the known trees changed says so.
  - "Ages and siblings" replaces the button "Another seed": it shows six ages of the tree and six more of its kind at once, instead of one other seed.
  - The moods are two rules each, over the rows and over the grown tree (`apps/studio/explore/moods.ts`). Of 149 grown points 11 are umbrellas, 12 in blossom, 19 red and gold, 25 under 8 m, so the rarest sheets fill slowest.
  - An AI client's claim opens the library's form with the human check; it never claims by itself.
- `anyone-can-say-which-tree-cannot-be-grown-yet` takes the visitor whose tree is not in the space at all.

## Open Questions

- How long a grown sheet takes on a real phone; it was timed at phone size on a computer only.
- Whether a claimed tree gets a way to report its name is the owner's call. Links and unseen characters in names are refused since `a-name-in-the-library-is-plain-text-and-safari-can-give-one`.
