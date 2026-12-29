---
id: the-end-of-a-living-limb-grows-on-as-a-shoot
title: The end of a living limb grows on as a shoot
---

## Goal

A limb of ours stops at its own thickness, as a bare peg, with its shoots beside and below it. In a real tree the bud at the end of a living limb grows on: the last wood is a leafy shoot along the limb's own way, thinning from the limb's thickness to a bud. The best lit place of the crown gets its leaf, and nobody who walks up to a tree sees pegs.

The host ordered it on 30 Dec 2026, on the finding below.

## Acceptance Criteria

- **R1:** At a living limb end a shoot goes on within 15° of the limb's way. Over the ends of the Norway spruce, Scots pine, European beech, silver birch and Oregon white oak at twenty years, at least nine in ten do, each species by itself (`crates/telperion-core/tests/limb_ends.rs`); today none does. The tree maker's hinoki, red cedar and sugi are measured the same way. `[inferred: the nine in ten]`
- **R2:** That shoot starts at the limb's own thickness where it leaves and only gets thinner. It stands on the limb's last node, not beside it.
- **R3:** The tree keeps its leaf area. The shoot takes its leaf from what the side shoots of the same internode shared, so a limb's own sum does not move, and the tree's drawn leaf area stays within one part in a hundred.
- **R4:** A dead limb end has none, nor has one that was shed, sawn or broken. An end that hardens into a thorn has the less of it the harder it is, and a full thorn none.
- **R5:** The trunk's top follows the same law. It is measured and reported apart from the limbs.
- **R6:** No new organ, no count and no row, unless the build shows that one is needed; then the host is asked first.
- **R7:** Every shipped preset and every start of the tree maker is shown before and after, whole and from 2 m, and the host judges them. Beside each stand its shoots, leaf triangles and wood triangles before and after.
- **R8:** How much of the conifers' open crowns this explains is measured on the first build that passes R1, before any other crown row is touched: the share of sky seen through the crown, before and after, same seed, all rows alike. A result of "little" is reported as such.
- **R9:** The rules that hold today still do: a build repeats, a saw cut leaves what stands where it stood, twigs join their bearers, the wasm stays under its size.

## Boundaries

How long and thick a shoot comes out is decided by `twigs-differ-in-strength-and-show-their-joints` (#541); this asks its law for one more shoot. No crown row is refitted here. `caulineStemShare` stays as it is. Palms and tree ferns, which bear no side shoots, do not change.

## Decision Context

**What the grower does today.** Every leafy shoot of a limb's last internode is seated beside it, from 0.42 of its length to just short of its end, and leaves at the species' insertion angle (`crates/telperion-core/src/pipeline/grow/twigs.rs`, `Crown::lay`). The internode stops at its own thickness. Measured at ten years, over all living ends:

| | straightest shoot, median | ends some shoot goes on from within 15° |
|---|---|---|
| hinoki (hand fit) | 72° | 10 % |
| red cedar (hand fit) | 92° | 11 % |
| sugi (hand fit) | 63° | 3 % |
| Norway spruce | 74° | 8 % |
| Scots pine | 42° | 3 % |
| European beech | 39° | 8 % |
| silver birch | 35° | 0 % |
| Oregon white oak | 60° | 0 % |

**The cause is the terminal bud**, which the grower already keeps alive or dead for each limb. So this needs no new organ. An existing one was left out.

**The leaf.** Each length of shoot bears by its weight, and a limb's leaf is shared over the sum of them. One more shoot therefore takes from its neighbours on that internode and adds nothing.

**The bare end is not a wrong angle.** Turning the side shoots until they hide the peg was refused by the host: a species' insertion stays at a cited or observed value.

**Order.** It is built on the head of #541 once that has its cypress and birch cured. Until then the branch holds this spec and the failing test.

**Not known yet:** how far a drooping shoot bends off the limb's way in its first internode; the cost on old trees; what it does to flowers and fruit that stand on shoot tips.
