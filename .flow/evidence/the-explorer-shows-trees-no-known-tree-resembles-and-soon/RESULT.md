# The explorer shows trees no known tree resembles, and soon: what was measured

27 Dec 2026, on a Ryzen 9 5950X (32 threads, four of them used by the native runs) and an RTX 3080.

## Likeness (R1)

One number per tree, read from its structure as it has grown: 39 measures in five aspects that count alike (size, how it forks, how thick and long its limbs are, how they lean, where its leaves are). Each measure counts against how far seeds of one known kind spread in it. The number is the distance to the nearest known tree, among each of them at six seeds and at half and twice its age (120 years at most). **1 is how far two seeds of one known tree typically stand apart.** Leaf shape and colour count for nothing, so a known crown in other colours reads as that crown (`apps/studio/explore/likeness.ts`, `crates/telperion-core/examples/species_metrics/crown.rs`).

Checked by eye on 49 pairs of plainly drawn trees, judged before their numbers were shown: the ranks agree by 0.90, and by 0.79 on the 33 pairs without a palm. Every pair called the same kind lies at 1.19 or less, every pair called nothing alike at 2.54 or more. One pair of eyes judged, the builder's.

A cheaper number from what the sheet already knew (height, width, leaf area and four more) was tried for the choice on the sheet and dropped: its ranks agree with the full one by only 0.44.

## The ways compared (R2)

120 numbers each, the same for every way, grown natively.

| Way | Grow | Stand | Under 2 m | Distance, middle | Under 1.5 | Seconds a tree |
|---|---|---|---|---|---|---|
| Today: between two known trees | 100 % | 100 % | 0 % | 1.05 | 90 % | 0.58 |
| Several known trees at once, and beyond them | 97 % | 95 % | 1 % | 1.40 | 60 % | 0.53 |
| The same, with the habit in seven groups of causes | 98 % | 97 % | 0 % | 1.47 | 53 % | 0.68 |
| Every row of the structure by itself | 100 % | 8 % | 81 % | 3.00 | 0 % | 0.18 |
| Causes, what belongs together drawn together | 100 % | 99 % | 2 % | 2.04 | 12 % | 1.96 |
| **The same, with leaves, bark and flowers of its own** | **100 %** | **99 %** | **2 %** | **2.02** | **8 %** | **1.92** |

The last was chosen (host, 27 Dec 2026). 400 of the explorer's trees were compared with the measured ones and are the same, row for row.

**What must be drawn together**, which was the open question: weight, stiffness and strength of the wood; how long a leaf lives with what it costs, weighs and earns; the longest shoot with the height; paired leaves with paired branches; stored water with few stout shoots and a younger age. Everything else in the structure stands by itself. Drawn all by itself, nine trees in ten do not stand.

The seven refusals among 240 trees made from several known ones all name the length of the leaf's stalk.

## Ten sheets as today, ten new (R3)

Drawn by the explorer itself on the card, each sheet asked for the moment the last was full, none picked.

| | Distance, middle tree | Under 1.5 |
|---|---|---|
| Today | 1.27 | 90 of 120 |
| New, ten sheets | 2.25 | 2 of 120 |
| New, ten more | 2.28 | 2 of 120 |
| New, all twenty | 2.27 | 4 of 240 |

The two are 1.31 and 1.4. By eye one or two of twelve are thin or nearly bare; before the sheet weighed how full a tree looks, about 35 of 120 were (host). Why crowns were bare: needles were drawn a fraction of a millimetre wide, and a leaf of many leaflets was given the size of a single small one. Both follow plants now. The sheet weighs the share of its picture a tree's leaves fill, read from where they stand, and forbids nothing.

**Read as a known kind, sheet by sheet.** Ten more sheets (the second row of numbers, `ten-new-sheets.jpg`, one sheet a row) looked at tile by tile, colour set aside, strictly: a tree counts when a passer-by could name it. One pair of eyes, the builder's.

| Sheet | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| Of twelve | 1 | 1 | 0 | 2 | 2 | 0 | 1 | 2 | 2 | 1 |

Twelve of 120: umbrella thorns (sheets 2, 4 twice), cedars (7, 9), a flat-tiered crown of the tropics (1), a flowering cherry and a beech (5), an oak in autumn and a blue cedar (8), a birch (9), a blue spruce (10). **At most one of twelve holds on six sheets of ten, not on four.** Their numbers lie mostly between 1.6 and 3: the likeness measures structure, and a passer-by goes by outline. The host saw the miss and kept the choice of trees (27 Dec 2026); `a-very-large-tree-does-not-stop-the-studio` takes up a measure of the outline.

Colours come from pigments (`apps/studio/explore/pigments.ts`), drawn over their width; two trees in a hundred have a colour no pigment gives.

## Where the seconds went, and what is left (R4)

Of the twelve trees' time, growing was by far the most: each tree was grown twice, once to be measured and once to be drawn, and one slow tree held a hand for up to 25 s. Now a tree is grown once, a slow one is let go after 2 s and stands on a later sheet (about 14 of 100 are let go), the next worker starts while a picture is made, and a hand does not wait for the picture.

The same machine, shared, at a load of 20 to 25 threads. Every sheet asked for at once:

| | First tree, middle | Twelve, middle | Longest still |
|---|---|---|---|
| Today, computer, 10 sheets | 0.8 s | 15.1 s | 0.5 s |
| New, computer, 10 sheets | 0.3 s (longest 6.3) | 6.6 s (3.1 to 11.1) | 1.3 s |
| New, computer, 10 more, at a load of about 40 | 0.1 s (longest 1.1) | 4.6 s (3.3 to 9.3) | 2.0 s |
| Today, phone size, page slowed 4 times | 1.9 s | 34.2 s | 1.6 s |
| New, phone size, 4 sheets | 2.2 s (longest 2.5) | 16.5 s | 1.6 s |

**Met:** the first tree. **Not met:** twelve within 4 s in the middle, and the page never still for longer than 0.3 s. Played through on the measured times of 116 trees without other load, twelve take about 3.5 s; no quiet run has shown it. The page stands still while a very large tree is handed to the renderer, about 9 ms a megabyte; one tree in seven is over 35 MB. `a-very-large-tree-does-not-stop-the-studio` takes that up.

**Memory does not go on growing.** Fifteen sheets in one visit, garbage collected before each reading, in MB:

| After sheet | 1 | 5 | 10 | 15 |
|---|---|---|---|---|
| Script | 6 | 6 | 7 | 7 |
| Renderer module | 179 | 271 | 586 | 586 |
| The page's process, module included | 366 | 498 | 1,244 | 997 |
| All processes | 911 | 1,106 | 1,869 | 1,630 |
| On the card | 319 | 624 | 486 | 559 |

The module grows to its largest tree so far (206 MB as a packet) and stays there; WebAssembly gives no memory back. At the readings after 10 and 15 sheets two workers were still growing trees, so those are too high by their share. The sheet itself keeps nothing: its own code with stand-in workers holds no old tree after 15 sheets and 184 trees. Two earlier runs of ten sheets without collecting read 1.15, 1.80, 1.64 GB and 0.98, 1.51, 2.07 GB after 1, 5 and 10; the explorer before took 1.26 to 1.76. At phone size 0.94 to 1.27 GB.

**The device was lost once**, after the tenth sheet of that run, with other jobs drawing on the same card: about 18 of 203 trees were not drawn. The kernel names the card's mapping window (256 MiB for all processes together; AGENTS.md met it on 26 Dec) as full, from 15:22:52 on every few seconds, and still after this run had ended, as it had at 15:12 with nothing of this run drawing. None came in the eight minutes of the live checks. How much of the window this page takes was not measured.

## Old addresses, moods and steps (R5, R6)

An old key goes through the old sampler and gives the same tree, parameter for parameter; new trees have keys of their own (`causes.test.ts`, `space.test.ts`). Nothing that stores a claimed tree changed. Moods, "More like this" and "Further out" start from the new trees (`moods.test.ts`, `steps.test.ts`). Live in a browser on the real card, 27 Dec 2026, on `c6d951af2`, all passed: `explore.mjs` (computer and phone), `explore-further.mjs` (computer, phone, narrow; the page stood still for 217 ms at most while its sheets grew) and `first-visit.mjs` (six pages).

## Ten sheets beside ten (R7)

The host looked at the page with ten sheets each way and at the 24 trees for the opening sheet, and accepted both in the owner's place (27 Dec 2026).
