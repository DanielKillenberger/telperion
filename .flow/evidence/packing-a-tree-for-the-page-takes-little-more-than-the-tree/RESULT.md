# Result

R1, R2, R5 and R6 are done. R3 and R4 are open.

`heavy-tree.json` holds the tree's rows. `node worker.mjs <rows.json> [module directory]` runs the page's two steps, a glimpse and then a build of the same tree, on the shipped Wasm in Node. MiB of the worker's Wasm memory:

| | Grown and drawn | After packing | Packet | Rise over packet |
|---|---|---|---|---|
| Browser, 27 Dec 2026 | 811 | 2,084 | 319 | 3.99 |
| Node, before | 811.1 | 2,084.4 | 318.9 | 3.99 |
| Node, after | 811.1 | 811.1 | 318.9 | 0 |

## What held it (R1)

Read from the repository's measuring allocator (`crates/telperion-wasm/src/measured.rs`), built into the renderer for the run only.

At the peak while packing 1,290 MiB were live:

| Part | MiB |
|---|---|
| The tree's bytes, in a buffer that doubled: its size was estimated, 0.8 MiB short | 636 |
| The packet, a full copy of those bytes behind a head | 319 |
| The drawn tree | 335 |

The grown tree is not among them: it is let go once it is drawn. At the peak while growing 740 MiB were live, in the curve's stage: the grown tree 313, the curve's points 266, and the curve's other tables and working arrays 161. The memory stood at 811.

## What changed (R2)

The packet is written into the page's own array in pieces of 1 MiB. Its length is counted first by writing it nowhere. It needs no format change.

## The same bytes (R5)

The packets of the twelve known trees and of this one have the same SHA-256 before and after. The rise fell from 1.5 to 4 times the packet to 0 for each. Growing is untouched. Packing the heavy tree took 0.79 s before and 0.78 s after, one run each.

## In the browser

`node page.mjs <rows.json>` runs a Studio worker and the renderer in Chromium on the card. After the change both the Norway spruce and the heavy tree are grown, packed, taken and drawn without an error. The page's own Wasm memory, which this change leaves alone, goes from 2 to 885 MiB as it takes the heavy tree's packet; the website builder saw 896.

`tests/browser/studio-growth.mjs` could not be used: it waits for a note the Studio no longer shows, and times out. The page itself was opened at `/?age=8&seed=7` and grew its beech.

## The guard (R6)

`packages/render/studio-packet.test.ts` packs a Norway spruce and refuses a rise past a quarter of its packet. On the module before this change it fails: 171 MiB for a packet of 43.
