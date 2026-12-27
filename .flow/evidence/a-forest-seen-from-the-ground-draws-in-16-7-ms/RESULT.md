# R1: what the near shoots can give

**None of the three can carry the ground view to 16.7 ms, alone or together.** With the 552-triangle shoots not drawn at all the picture still takes 25.0 ms.

Master `d21bda460`, 1,000 unique trees, 2560x1440, RTX 3080, slow turn, wind 0.5, 27 Dec 2026 from 11:36, no other job on the card, the desktop's own programs open. Median of 240 pictures a stretch. Every variant ran beside today's program, three times, the order turned about each round. No product code changed; the switches are scratch code (`raw/tools/`, not in git).

| whole picture, ms | ground, median | against today, three pairs |
|---|---|---|
| **today** (21 stretches) | **28.4** (27.7 to 29.3) | |
| shoots in one flat colour | 27.3 | -1.1, -1.1, -0.2 |
| shoots at the next coarser shape, 70 triangles | 26.1 | -2.2, -2.4, -2.8 |
| shoots not drawn | 25.0 | -3.3, -3.5, -3.0 |
| shoots in two rounds | 31.2 | +4.0, +2.7, +2.3 |
| shoots in two rounds, flat | 30.4 | +2.5, +2.2, +1.7 |

Today's lit pass takes 22.0 ms of it, the shadow 2.8, surface and wood 2.1, choosing and recording leaves 1.4. 95 of 100 pictures take at most 29.9 ms.

**How far to trust a difference:** from above no shoot of 552 triangles is drawn, so there the shape variants change nothing, and yet single pairs differ by up to 0.65 ms. A smaller difference proves nothing.

## The three answers

**1. How large the triangles are.** The picture draws 31.1 million leaf triangles; 74 % cover less than a quarter of a pixel and 89 % less than one. The shoots of 552 triangles are 13.4 million of them, all between 25 and 40 m away: 90 % cover less than a quarter of a pixel, and three quarters less than 0.002.

Inferred, not measured: that is far less than a needle covers at this distance. A shape turns into the next coarser one by degrees over a band of distance, and these shoots stand at the far end of theirs. Most of their triangles would then already be folded into the 70-triangle shape and still be placed by the card.

**2. The coarser shape.** It gives about 2.4 ms. The spec names 144 triangles, but the spruce has no such shape: its steps are 6, 70, 552, 1,068 and 2,916. The 144 belongs to another species. So this is the 70-triangle shape, a more generous bound than was asked for. In the ground picture I see no difference; 0.27 % of the pixels differ by more than 8 of 255. In the view 5 m before a crown it is plainly coarser, so it could only serve far off.

**3. Shading what is hidden.** Next to nothing. All shading of these shoots costs 0.2 to 1.1 ms, and shading only what is seen of them costs 0.4 to 1.8 (two rounds against two flat ones). Drawing them in one round stays right: two rounds cost 2.3 to 4.0 ms more.

The shoots drawn at 552 only from twice, or four times, as large on the screen gave the same 2.2 to 2.7 ms as never: in this view none is that near.

## What follows

16.7 ms needs 11.7 ms less. The shoots hold 3.3 at most, all passes but the lit one 6.3. The other 18.6 ms of the lit pass have not been split since #417.

Recommendation, for the host to decide; both are measurements, about 15 minutes of the card together:

- **Leave out triangles that are already folded away.** Draw the coarser shape as soon as a shape is nearly all the way there, for every species. The 64 and 70 triangle shapes show the same pattern (11.2 million triangles, 88 and 51 % under a quarter of a pixel). What it saves is unknown; first count how far over the drawn shapes are.
- **Split the lit pass that is left,** geometry against pixels and near against far trees. Without it nobody can say whether 16.7 ms is in reach.

## The view from above is over its bar again

It takes 17.1 ms (17.0 to 17.4, nine stretches), 95 of 100 at most 17.9, where #417 measured 16.6 to 16.7 on 26 Dec. The cause is not known: master has since taken in new bark, root plates and wind on pieces, and the card was at 72 to 75 °C and 1,905 to 1,935 MHz. R3 needs this as its base, or the cause found first.

Card memory by the program's own count: 2.06 GB on the ground, 2.47 above, against the owner's 1.5. It was 2.27 to 2.42 in the runs before #417 merged.

# Bark and light together

Looked at on `d21bda460`: trunks of birch, beech, spruce and oak from 1.5 m in the wood, the landscape page's four stills and nine pictures of a walk from the creek.

- The bark of #419 and the leaves' light fit together: no wrong light on trunks beside leaves, no missing or flickering leaves in the stills. The landscape check passed: first tree after 1.0 s, all 256 grown, no errors.
- **A fault, not explained:** in the wood, small bright rectangles lie in the soft edges of the shadows on the plain ground (ground view, beech and oak pictures). They are not seen on the landscape page. Whether they are older than #417 was not checked.

# What these pictures cannot show

- The views named 15, 40 and 100 m stand that far from one spruce, but other trees stand nearer in the last two, so they do not show a spruce at that distance. The one at 100 m was still settling: today's picture differs from itself in 5.6 % of its pixels. R4 needs new views.
- All stills are in still air and none walks through the wood.
- The triangle sizes leave out each blade's own curl and turn.
- #372, still open, gives the spruce steps of 32 and 128 triangles and would change answer 2.
