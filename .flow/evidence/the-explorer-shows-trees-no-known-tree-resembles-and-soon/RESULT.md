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
| New | 2.25 | 2 of 120 |

The two are 1.31 and 1.4. By eye one or two of twelve are thin or nearly bare; before the sheet weighed how full a tree looks, about 35 of 120 were (host). Why crowns were bare: needles were drawn a fraction of a millimetre wide, and a leaf of many leaflets was given the size of a single small one. Both follow plants now. The sheet weighs the share of its picture a tree's leaves fill, read from where they stand, and forbids nothing.

Colours come from pigments (`apps/studio/explore/pigments.ts`), drawn over their width; two trees in a hundred have a colour no pigment gives.

## Where the seconds went, and what is left (R4)

Of the twelve trees' time, growing was by far the most: each tree was grown twice, once to be measured and once to be drawn, and one slow tree held a hand for up to 25 s. Now a tree is grown once, a slow one is let go after 2 s and stands on a later sheet (about 14 of 100 are let go), the next worker starts while a picture is made, and a hand does not wait for the picture.

The same machine, shared, at a load of 20 to 25 threads. Every sheet asked for at once:

| | First tree, middle | Twelve, middle | Longest still |
|---|---|---|---|
| Today, computer, 10 sheets | 0.8 s | 15.1 s | 0.5 s |
| New, computer, 10 sheets | 0.3 s (longest 6.3) | 6.6 s (3.1 to 11.1) | 1.3 s |
| Today, phone size, page slowed 4 times | 1.9 s | 34.2 s | 1.6 s |
| New, phone size, 4 sheets | 2.2 s (longest 2.5) | 16.5 s | 1.6 s |

**Met:** the first tree. **Not met:** twelve within 4 s in the middle, and the page never still for longer than 0.3 s. Played through on the measured times of 116 trees without other load, twelve take about 3.5 s; no quiet run has shown it. The page stands still while a very large tree is handed to the renderer, about 9 ms a megabyte; one tree in seven is over 35 MB. `a-very-large-tree-does-not-stop-the-studio` takes that up.

Memory over ten sheets stays level: on the card 337 MB after the first, 333 after the fifth, 468 after the tenth; all processes together 1.15, 1.80 and 1.64 GB (between 1.12 and 2.46, by which trees grow just then), where the explorer before took 1.26 to 1.76. At phone size 0.94 to 1.27 GB.
