# Result

All six criteria are met. The worker's packing (R2) came first, in #467; the page's taking of the packet (R4) after it.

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

The grown tree is not among them: it is let go once it is drawn.

## What the tree itself needs (R3)

811 MiB of memory, of which 740 are live at the peak, just before the curve is traced:

| Part | MiB | Read later by |
|---|---|---|
| Nodes of the grown tree | 228 | curve, leaves |
| Frames of the nodes | 57 | curve, clusters of leaves |
| Grown length of each node | 19 | nothing, on a tree whose leaves are carried in sprays |
| Keys of the nodes | 10 | curve, leaves |
| The curve's points | 266 | drawn |
| The curve's clusters | 54 | drawn |
| The curve's other tables and working arrays | 106 | curve |

Nothing here was worth freeing (host, 27 Dec 2026):

- **The grown lengths** (19 MiB, 2.6 %) are a public part of the tree a build hands back, and the digest examples read them. Emptied, `grown_length` would answer with the chord without a word. Freed for the page alone, they would need a new build flag.
- **71 MiB lie between live blocks.** Reserving the node arrays at their final size brought 811 down to 794. Growth does not know that size beforehand.

## What changed (R2)

The packet is written into the page's own array in pieces of 1 MiB. Its length is counted first by writing it nowhere. It needs no format change.

## The same bytes (R5)

The packets of the twelve known trees and of this one have the same SHA-256 before and after. The rise fell from 1.5 to 4 times the packet to 0 for each. Growing is untouched. Packing the heavy tree took 0.79 s before and 0.78 s after, one run each.

The second change writes no packet and touches nothing that grows a tree, so no tree takes more instructions to build. The heavy tree's packet has the same SHA-256 again.

## The page (R4)

`node page.mjs <rows.json> [picture.png]` runs a Studio worker and the renderer in Chromium on the card and draws the tree. Two runs each; memory was the same in both:

| | Heavy tree before | after | Norway spruce before | after |
|---|---|---|---|---|
| Packet, MiB | 319 | 319 | 38 | 38 |
| Page's Wasm memory, from 2 MiB | 885 | 478 | 114 | 68 |
| Longest gap between frames, ms | 1,667 and 1,633 | 1,533 and 1,750 | 183 and 333 | 183 and 217 |

The pictures are the same to the byte. Both trees stop the page for the time they are taken in, as before and for no measurably different time; every other gap is 33 ms or less.

What was live at the heavy tree's peak, in MiB:

| Part | Before | After |
|---|---|---|
| The packet, copied into the page's Wasm | 319 | 0 |
| The tree read from it: points 266, clusters 54, the rest 19 | 339 | 339 |
| Its points packed for the card | 89 | 1 at a time |
| Its clusters packed for the card, twice for a moment | 52 | 52 |
| The wind's tables, which stay | 73 | 73 |

The page now reads the packet from the browser's own array, 1 MiB at a time, and hands the points to the card in pieces. The tree read from it is the one copy, and it is let go once it is on the card.

The first version of `page.mjs`, in #467, never asked for a frame. Its claim that both trees were drawn there was not shown; the runs above show it, for #467's module too.

`tests/browser/studio-growth.mjs` could not be used: it waits for a note the Studio no longer shows, and times out.

## The guard (R6)

`packages/render/studio-packet.test.ts` packs a Norway spruce and refuses a rise past a quarter of its packet. On the module before this change it fails: 171 MiB for a packet of 43.

For the page, `a_packet_read_by_the_piece_is_never_here_in_whole` (`wire/reader.rs`) holds that no more than a piece is ever in hand, and `a_packet_outside_this_memory_reads_the_same_by_the_piece` (`studio_wire.rs`) that a tree reads the same that way. No test measures the page's memory: that needs a card, and `page.mjs` does it.
