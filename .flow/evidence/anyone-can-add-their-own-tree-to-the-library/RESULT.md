# Anyone can add their own tree to the library: result

23 Dec 2026. How it was before is in [WALK.md](WALK.md). Local stack, headless Chromium with WebGPU, Cloudflare's test key for the human check. Nothing was sent to the live library.

## The way now

[Computer](after-computer.jpg), [phone](after-phone.jpg), [the library at 1920](library-1920.jpg), [its end](library-1920-end.jpg) and [the library at 3840](library-3840.jpg), where 140 trees stand in one view.

| | Before | Now |
|---|---|---|
| Steps from a changed tree to the form | 3 on a computer, 4 on a phone, past 11 species | 1 |
| Fields asked | 7 | 2 empty, 1 with a default; 4 folded and filled in |
| After a lost connection | Closing was the only way on, and it lost everything | Add again; closing keeps what was typed |
| After adding | An address in a box | The library, the tree first and marked, Copy link |
| Second tree | Name and licence again | Remembered |

`tests/browser/public-library.mjs` walks this on a computer and a phone and, with a relay, from an AI client, and passes. It covers an empty name, no maker, a wrong source, a lost connection, the hourly limit, a failed check, a tree too large, a silent library, the link opened on another screen, and the empty and the unreachable library.

## What is not offered

An untouched built-in or library tree, a blend that is all one tree, a blend still loading, and a tree that is pruned, grew around obstacles or is shown at an earlier year. The form says which, and one button leads on. An AI client is refused an untouched tree in the same words. What `get_publish_payload` shows is what the library then holds; the walk compares the two.

## Checks

`gate.py --full` on 1de8d6497: 1,520 of 1,525 Rust tests pass and all 778 node tests do; the package check and the core without geometry pass. Five GPU tests of `telperion-render` fail on this desk: `bark_resolution`, `lobe_shade`, `petal_white`, `prefix_lod` and `thinning`, one test each. `crates/` and `src/` are byte for byte those of master at e18faa257, whose CI run is green, so this change cannot have caused them.

## 211 trees in the library

The 200 film species and the 11 built-in ones.

| Width | Columns | Open until every picture in view stands | 95% of frames while scrolling within |
|---:|---:|---:|---:|
| 3840 | 20 | 1.06 s | 17.4 ms |
| 1920 | 9 | 0.44 s | 17.2 ms |
| 1280 | 6 | 0.36 s | 17.1 ms |
| 390 | 2 | 0.32 s | 17.2 ms |

## The picture

A visitor's tree is drawn by the painter the built-in cards use, in a worker, while the person types: 0.5 s for the beech and the oak, 1.2 s for the spruce, on the desk. Not measured on a real phone.

## Older trees (R10)

The core before #307 (built at 88112df68^) against this one, families stored under revision 50684d316464c391:

| Tree | Florets before #307 | Now, as stored | Now, opened through `library/hydrate.ts` |
|---|---:|---:|---:|
| Rosemary | 8,584 | 0 | 8,584 |
| Yoshino cherry | 133,944 | 0 | 133,944 |
| Telperion | 9,792 | 0 | 9,792 |

Leaves and wood nodes are equal in all three columns, for these and for Norway spruce. Studio itself refused all four with "Missing /material/innerBarkRed". The 200 film species are older families too; all 200 open and pass the library's checks. Shading and leaf curl did change in #307 and are not brought back.

Readers that complete an older family: the Studio link and MCP `select_preset`, the map and blends, library portraits, planted gifts in Studio and in the valley, gift drafts, and `scripts/library-check.mjs`. Export takes the tree already open in Studio.
