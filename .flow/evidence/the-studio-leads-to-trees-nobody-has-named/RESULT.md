# The explorer's first pull request: what was measured

27 Dec 2026, on a Ryzen 9 5950X and an RTX 3080, in headless Chromium, against the built site with a local library. No real phone was used.

## A grown sheet (R2, R15)

| | Desktop, 20 sheets | Phone size, 4 sheets |
|---|---|---|
| Opening sheet of 24 on screen | 0.4 s | 0.7 s |
| Twelve grown trees, all there | 11.3 s in the middle, 7.2 to 16.6 | 22 to 29 s |
| One tree after the last | 0.7 s in the middle, 3.6 at most | 2.0 s in the middle, 7.1 at most |
| Longest stretch the page did not answer | 0.29 s | 1.44 s |

"Twelve others" was pressed the moment a sheet was full, so this is the worst case: a visitor who looks for ten seconds finds the next sheet partly or wholly grown. The phone is a 390 x 844 window with two workers and the page's own thread slowed four times. The slowing may not reach the workers, and the graphics card is a desktop's, so a real phone will be slower than this. A phone keeps twelve trees a sheet: they appear one by one and the 24 ready ones come first.

## Memory (R15)

The page's own memory (PSS) while the next sheet was growing, in MB:

| After sheet | 3 | 5 | 10 | 15 | 20 |
|---|---|---|---|---|---|
| Before the fix | 2,416 | 2,796 | 3,122 | 3,269 | 3,372 |
| As built | 1,264 | 1,382 | 1,763 | 1,256 | 1,369 |

It climbed because a Wasm module keeps the memory of the largest tree it ever built. Each worker now builds one tree and is replaced. The figure moves with the trees being grown at that moment, by some 500 MB; 20 sheets are within that of 3.

## What is no tree (R7)

`apps/studio/explore/stands.ts` holds the one rule: refused, a number that breaks, a stub (under 2 m, and narrower than 0.75 of its height), a bare pole (a crown narrower than 0.07 of the height), or no crown at all. Its bounds were set on 197 points judged by eye, all of which agree.

On 60 new points 58 agree. Both disagreements let something through that the eye called broken: a bare whip 21 m tall, and a tuft 0.6 m high and 3.2 m wide. No tree that stands is refused. The judgements are in `apps/studio/explore/stands-by-eye.json`, and a test compares the rule with them. They are one pair of eyes, the builder's.

Which trees lead a sheet is a second rule (`looks.ts`): it chooses by looks and by difference, and never forbids. Whether a tree is in flower is worked out from its rows, which agreed with 93 % of 2,898 grown trees.

## Walked in a browser

- `tests/browser/explore.mjs`, computer and phone: the sheet keeps its place, a find taken to the Studio and back is still a find, claiming, the card, the link, "found by" for the next visitor, and the shelf of finds.
- `tests/browser/first-visit.mjs`: the sheet turned once, an open find and a known tree, beside the pages it had.
- `tests/browser/studio-phone.mjs`, `studio-address.mjs`, `public-library.mjs`: the Studio under the new bar.
- Pictures of the sheet, an open tree, the claim, the card, the kept trees and the landing page were looked at at 1280 x 900, 390 x 844 and, but for the landing page, 375 x 812.

## Going on from a tree (R3, R5, R6, R9, R14)

Walked on 27 Dec 2026 against a local library, `tests/browser/explore-further.mjs`, at 1280 x 900, 390 x 844 and 375 x 812; every picture was looked at.

- The four moods, small steps with the bark kept, three steps further out and back to the start, twelve ages and siblings, and a known beech gone on from.
- While a sheet grew, the page stood still for 17 to 50 ms at most in eleven of twelve runs, and for 217 ms in one, on a desktop.
- An AI client found a small tree, took a step with the crown kept, two steps further out with the bark kept, and got as far as the filled-in form; the visitor sends it. Two calls answered "running" after 12 s and the third had the tree.
- Under the Studio, `studio-phone.mjs` passed at 390, 375, 844 x 390, 667 x 375 and 320 x 480. At 320 x 568 it passed before the last change of the button's label and width.
- Not measured: a real phone, a real Safari, and the first visit to a sheet of small steps by its link.

## Names and finders' names

What the library has today: a human check, a limit on how many trees one visitor can publish, a limit on length, and deletion by the owner. Proposed as the smallest thing missing, and not built: refuse links and invisible characters in a name, and a "Report this name" link on a claimed tree.
