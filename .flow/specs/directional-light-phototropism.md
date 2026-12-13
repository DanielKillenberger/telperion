---
id: directional-light-phototropism
title: Lean a side-lit stem toward the open side of the sky
---

## Goal

A tree lit from one side leans toward the light from its first year. The
owner grew a stock European beech (seed 1001) in an alcove on fn-16's solid
obstacles on 2026-12-13: a back wall at x = -1.5 m, a roof 4.5 to 5.5 m up
reaching x = +1.5 m, open sky to +X. The stem stood straight to age 5
(crown centre x 0.000 to -0.001 m through age 3).

A shoot steers by the light gradient, a difference of the swept irradiance
over +/-0.5 m. A blocker metres away shuts the same sky rays at all three
probes, so the gradient is flat while every ray that arrives comes from one
side. A spheroid neighbour has its own horizontal push (`ExternalCanopy::gap`);
a solid has none, and that push is scaled by branching, so a palm ignored
even a neighbour.

## Acceptance Criteria

- **R1 signal.** `LightField::side_light(p)` casts the sweep's sky rays from
  `p` through everything that stands outside the tree and returns the light
  one side lacks against the other, as a share of what one open half of the
  sky sends sideways. Under an opaque slab that leaves only the three rays
  leaning to +X, where the irradiance is 0.3328 and its gradient is under
  1e-12 per metre, it is `[1, 0]` within 1e-9, and `[-1, 0]` mirrored.
- **R2 open sky.** The signal is exactly `[0, 0]` with no neighbour, and
  with a neighbour no sky ray crosses. Every artifact the build makes for
  the eight shipped presets is byte-identical to master's. `[inferred]` Byte
  identity is this spec's reading of "no regression on open-sky trees".
- **R3 lean.** Under that slab the stems of a European beech and a date palm
  (seed 1001) stand toward the open side at ages 3, 4 and 5 by at least
  0.03, 0.05, 0.08 m (beech) and 0.003, 0.01, 0.015 m (palm), against the
  open-sky stem, against the same shade with `phototropism` 0, and with the
  slab mirrored.
- **R4 dormant.** The signal joins the sum the gradient is in, weighted by
  the share of the shoot's light seeking that `phototropism` adds, and no
  parameter is added. With `phototropism` 0 every shoot, stem or branch,
  turns to exactly the sum master gave it.
- **R5 repeatable.** Two side-lit runs give the same segments bit for bit.
- **R6 cost.** No byte per light node and no field on `LightField`. Growth
  alone costs the same; the cost beside eight neighbours is measured.
- **R7 fn-16.** Merged with fn-16 in either order, the law is not edited:
  the merge adds no conflict of its own, solids are cast on the same rays,
  and the owner's alcove leans.

## Boundaries

No preset value and no parameter changes. `ExternalCanopy::gap` stays. The
tree's own leaves give no side signal: the gradient reads them. The signal
has no vertical part. Twig orientation still reads the gradient alone. No
change to fn-16's solids. No version or changelog change.

## Decision Context

**Order with fn-16.** This follows `fn-16-environment-and-damage-response`
in intent: the owner saw the fault on fn-16's solids. It carries no `after`
line, because fn-16 is an open pull request (#195) and the law is built on
master so either can merge first. Measured on a local merge of this
branch into fn-16 at f9d370b14: the only conflict is the one fn-16 already
has with master (`sinks.rs`, the wake rule), and with that one resolved the
merge builds and the alcove leans, with no other edit. fn-16 then landed
first (#195, 13 Dec 2026); master merged into this branch with no conflict,
and the alcove is now a test here on fn-16's solids (RESULT.md, "After
fn-16 landed").

**One cast.** A point beyond the lattice already had its light cast on the
nine sky rays through what stands outside the tree, inside `sample_field`.
That cast is now `sky_beyond`, and it returns the light and what one side
lacks against the other; `side_light` reads the second. fn-16 adds its
solids to that loop and to its open-sky test, so the merge casts them for
the side signal too. The lines fn-16 changes stand where they stood:
`sample_field` was split around them, and nothing in them moved, which is
what keeps the textual merge clean. The first build cast the rays in a loop
of its own and named every field of `LightField`, so that the merged build
stopped until solids were added by hand; the review held that against the
owner's "merges cleanly in either order" (round 1 and 2, S2), and it was
right. All nine rays are cast now, where the first build skipped the
zenith, which adds nothing to either side.

**Arithmetic.** The sweep's nine rays carry shares 0.0852 (zenith), 0.1246
(each of four at 60 degrees) and 0.1041 (each of four at 30 degrees). One
open half of the sky sends 0.5 x 0.1246 + 2 x 0.6124 x 0.1041 = 0.1898
sideways. The alcove and the test slab shut six rays and leave the three
that lean to +X: irradiance 0.3328, side light 0.1898 / 0.1898 = 1. The
signal is the sum over rays of share x (transmission - 1) x horizontal
direction, so an unblocked ray adds exactly zero.

**Combination.** `grad_light` gains `share x side / (2 * CELL)`: the flank
contrast read over the span the gradient's own difference is taken across.
No constant is added. The existing `g / (g + 0.15)` then bounds the turn at
0.87 of the shoot's light seeking for a fully one-sided sky. Measured with
the gap law off, multiplying the signal by 1, 2 and 5 moved the beech stem
0.197, 0.208 and 0.215 m at age 5: the response is saturated at 1.

`share` is what `phototropism` adds to a shoot's light seeking, over all of
it. A stem seeks light by `phototropism` alone, so its share is 1. A branch
seeks by `phototropism + (0.24 + 0.4 x phototropism) x branch_activity`,
of which 0.24 x `branch_activity` stays at `phototropism` 0; its share is
the rest over the whole, 0.64 for the beech and 0 at `phototropism` 0. The
first build left the share out, so a branch at `phototropism` 0 still
turned to the signal (review round 1, S1).

**Rejected: storing a direction per light node.** Two `f32` are 8 bytes a
node, three 12, two `i8` 2. The largest lattices measured are 100,204 nodes
(Telperion, age 82) and 185,976 (oak, age 200): 1.5 MB at 8 bytes. Memory did
not decide it. A stem's tip stands above the lattice, whose top is the
highest shoot's midpoint, so the per-point cast is needed anyway; and a
stored sum over total transmission would add the crown's own shade and move
every open-sky tree. That variant was not built; its open-sky shift is
inferred, not measured.

**Rejected: replacing `gap`.** Measured. With `gap` removed and the signal
alone, a sapling beside an adult shifts as before (-0.214, -0.279, -0.215 m
against -0.218, -0.278, -0.216 m), but two peers 2 m apart separate less
(0.177, 0.186, 0.219 m against 0.232, 0.259, 0.255 m) and
`competition_peers_branch_apart_in_five_year_waves` fails (-0.041 m, needs
under -0.05). A peer of the same height crosses few of the nine rays. Both
laws now add inside the same bounded response.

**Limits.** Nine rays make the signal change in steps as a tip rises past a
blocker's edge. The cast ignores the tree's own leaves, so a shoot low in
its crown reads a neighbour it could not see. A tree with neighbours now
grows differently: the sapling beside an adult shifts -0.248, -0.330,
-0.267 m. No landscape capture was taken.

**Recommendation, not owner-approved scope.** `gap` and the signal overlap
for a neighbour overhead. Retiring `gap` needs a decision on how same-height
peers should avoid each other.

Evidence: `.flow/evidence/directional-light-phototropism/RESULT.md`.
