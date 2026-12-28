## 2026-12-28: waits for the graphics card

Each round of bark pictures takes some 40 s to draw and waited up to 5 minutes for the card's lock, behind other builders' drawing tests. Eight rounds cost about 20 minutes of waiting. A shorter hold for the drawing tests (one part at a time, the lock given back between parts) would have removed most of it.

## 2026-12-28: a test of the flat map does not see the stem

The first measure of level bands read the unrolled map only. Two causes sat in how the map is laid on the stem (a squeeze that grew with the map's height, and noise cells that stand level), and showed first in a picture of a whole trunk. A test over the stem's own coordinates now holds the first one.

## 28 Dec 2026: waits for the card, and a permission channel that closed

Stills of two trees (8 s of processor time) took 4 min 37 s, and the next three trees passed the 10-minute limit of a foreground command while they waited for the card's lock. During that wait every call that needs a permission began to fail with "Stream closed", and picture work stopped until the next turn. What would have removed it: card work always started in the background, and a permission request that is answered or refused instead of dropped (a local setup problem).

## 28 Dec 2026: old names in test fixtures hid behind a narrow test list

Renaming `exfoliation` left 18 fixture trees with the old name, in the core's root tests and the renderer's far cover. The strict reader refused them, but my list of narrow tests ran neither suite, so three reviewers and a red GitHub run found it: one review round. A search for the old name in quotes over `*.json` after a rename finds them in a second.

## 28 Dec 2026: the drawing gate ran last and found a fault of the first day

The map's seam came in with the first change to the bake and stood through three review rounds, the pictures and the timings. The test that sees it runs in half a second, but only on a card, so GitHub skips it and I met it in the gate at the very end. Cost: one more review round, 34 stills drawn again, about 30 minutes. What would have removed it: running the drawing tests of `material_atlas::bark` as the narrow test after every edit of `bark_bake.wgsl`. They take 15 s.

## 28 Dec 2026: a renamed row and readings shipped on master meanwhile

GitHub was green, then red with no change of ours near it: master had begun to ship the tree maker's readings, and each names every row of its tree, `exfoliation` among them. Git saw no conflict. It cost a join, a stopped drawing gate and about 20 minutes. The 19 readings were taken again with this engine (9 minutes, then a wait for the card for their picture). Proposal, not built here: a reading could pass its row names through the renaming that saved trees already get, or leave out material rows, which nothing in it measures; the next rename would then not break it.
