---
id: a-sawn-limb-s-foot-is-cut-and-closed-as-a-solid
title: "A sawn limb's foot is cut and closed as a solid"
after: [a-shoot-that-starts-under-the-saw-is-sawn-there]
---

# A sawn limb's foot is cut and closed as a solid

## Goal

A limb is drawn from some way inside the wood that bears it. Where a cut goes close under it, the limb falls whole, and its foot sticks out of the fallen piece's face as a round knob covered in bark. The same can stand on the stump's side.

After this, what of a limb's foot lies across a cut is cut away with it, and the wood that shows is closed.

## What is known

All measured in the core on 28 Dec 2026. "Knob" is how far a limb the cut leaves whole stands across the plane, within 0.9 of the radius of the limb that bore it.

**Without any mend:**

- The birch of the Unreal check (seed 7, 20 years): 42 mm at 1.3 m, 36 mm at half its height. The picture of the piece's face shows it.
- 72 level cuts through 24 birches of 20 years, at 1.3, 2.0 and 3.46 m: a knob of more than 0.3 mm in 35 of them, the worst 45 mm.
- 27 level cuts through Oregon oaks of 40 and 60 years and a Scots pine of 40, with 27,320 limbs beside a cut end: 67 limbs stand more than 5 mm out, the worst 15.5 cm.

**Two causes, found on 30 Dec 2026.** The numbers above count both together and were not taken apart.

- A limb whose own middle starts under the plane, because its bearer leans, fell whole all the same: the cut compared only lengths along the bearer. On an oak of 25 years such a shoot, 1.6 cm thick, stood 3.6 cm out. `a-shoot-that-starts-under-the-saw-is-sawn-there` saws it at the plane, with no clip.
- A limb whose middle starts over the plane reaches under it with its own thickness. That is what is left for this spec. The numbers above are to be measured again before work starts.

**A clip was built and given up.** It is commit d1fd72fe2, on a local branch only. Triangles of a foot were sorted by whether they lay in the bearer's wood across the face, and those the border went through were divided. No vertex moved, and nothing new was made but the parts of divided triangles.

| On the oaks and the pine | knobs over 5 mm | worst | open slits over 2 mm |
|---|---|---|---|
| no mend | 67 | 15.5 cm | 0 |
| every foot clipped, the holes closed with bark | 22 | 2.9 cm | 25 |
| every foot clipped | 21 | 2.9 cm | 29 |
| clipped only where the face hides the edge | 31 | 12.3 cm | 2 |

Each edge case it closed made another:

- **A foot that comes out beside its bearer**, a little under the plane, has no face over its cut edge. Clipped, it is an open tube: up to 17 cm of edge. A fan of bark over the hole closed only 4 of 29.
- **A drooping limb (review finding S10)** can go through the bearer's wood between two of its rings while every corner of the triangle is clear. A clip along both long sides was built. It changed nothing on the 72 birch cuts and was not tried by itself on thick wood.
- **A limb that begins over the plane and droops through it** was not looked at past its first clear ring.
- **A young limb's rings** stand up to 16 cm apart, so where a side crosses the face has to be searched for, not mixed from its ends.
- **The face is not its rim.** Where the bark tore back 6 mm, a foot measured against the rim could stand 3 mm out of the wood.
- **In the browser** a chunk with nothing that stays is moved as it is (`crates/telperion-wasm/src/cut.rs`), so what was clipped came back. Any reader of `PartedChunk` that has this short cut needs to know that something was taken off.

It cost about 3 to 6 ms on a cut of 165 ends on the oak of 60 years.

## Decision Context

- Host, 28 Dec 2026: the mend leaves "A cut limb keeps its width", because the gap is older and the clip made a new edge case for each it closed. The clean cure is to cut the foot and close it as a solid. The work starts from what was learnt, not from the clip.

## Acceptance Criteria

- **R1** A tree never cut is identical to the bit.
- **R2** In the cuts above no limb stands more than 1 mm out of its bearer's face, on the piece's side and on the stump's.
- **R3** None of these limbs shows an open edge longer than 2 mm within 5 cm of the cut.
- **R4** What a foot's cut lays bare looks like sawn wood, not bark.
- **R5** The browser and the C library draw the same, live as well.
- **R6** The test birch of the Unreal check shows no knob in the piece's face.

## Boundaries

- No row, no species branch.
- The width and place of cut ends are the earlier change's.

## Open questions

- Whether the parted mesh may hold points of its own. Today a divided triangle only names places on the old ones' sides, and every reader relies on it.
- What it may cost. Not set.
