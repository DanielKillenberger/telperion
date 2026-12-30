---
id: fruit-moves-to-its-place-and-never-hops
title: Fruit moves to its place and never hops
after: [a-flower-stalk-forks-into-smaller-stalks, a-palm-flowers-and-fruits-among-its-fronds]
---

## Goal

As fruit grows heavier its stalk sinks, a little each day. In some clusters single fruits jump: from one quarter of an hour to the next they stand elsewhere. Whoever plays a year sees it as a twitch. A fruit shall go to its place by degree.

## Acceptance Criteria

- **R1:** On 300 dates of a year, no grown fruit moves more than 1 mm in 15 minutes, on a hawthorn, a forked cherry, a coconut, a fan palm and a heavy cluster at the end of an upright shoot. The test is `a_fruit_never_hops` in `crates/telperion-core/src/pipeline/foliage/bloom/hop_tests.rs`.
- **R2:** Open flowers still make room for each other, heavy fruits still lie beside each other and forked stalks still join as they do: the present tests of `umbel_tests.rs`, `fork_tests.rs` and `tests.rs` pass unloosened, and a hawthorn, a forked cherry, a coconut and a fan palm in flower and in full fruit are shown before and after.
- **R3:** Placing the flowers of a cherry of 40 years takes no longer than before by more than measuring error.

## Boundaries

- The core's placement only (`bloom.rs`, `fork.rs`, `umbel.rs`). No renderer changes.
- How far a stalk sinks under its fruit stays as it is. (Kept but for heavy fruits on an unforked axis: see "What a pressed stalk does".)

## Decision Context

- **What was measured** (30 Dec 2026, master c1a0e5278):

  | Cluster | Fruits over 1 mm in 15 minutes | Farthest |
  | --- | --- | --- |
  | Hawthorn | 0.06 % | 12 mm |
  | Forked cherry | 0.01 % | 18 mm |
  | Coconut | 0.19 % | 13 mm |
  | Fan palm, forked | 0.24 % | 165 mm |

  Those shares are of single quarters of an hour, of which a season has thousands. The Yoshino cherry, the Sargent cherry and the date palm do not hop: 0.5 mm at most. The fruit rows of the cherries and the hawthorn are the test's own, for no such tree in the repository bears fruit yet; the palms' come from the palm spec's evidence.
- **There are two causes.** Each was switched off alone, and its clusters then moved 0.5 mm at most:
  - **Which stalk bears which is chosen anew each day** (`fork::bearers`; forked cherry and fan palm). The choice reads the stalks' directions, and these turn with the fruit: the axis sinks, and a crowded cluster fans out as its fruit swells (`fan` in `sets_out`). When another bearer comes nearer, the stalk stands on that one at once. Without the fan alone, the fan palm's farthest hop falls from 156 to 3 mm and the forked cherry's is gone.
  - **Room is made from the beginning each day** (`umbel::settle`; the petals' room on the hawthorn, the fruits' room on the coconut). Flowers are pushed apart pair by pair in a fixed order, so a hair's difference at the start can end elsewhere.
- **Ruled out.** The least overlap that `settle` lets be (`CLOSE`) and its limit of rounds (`ROUNDS`): with both practically lifted the coconut hops as before and the hawthorn still by 8 mm.
- **Forks and flowers' room are laid down once** (host, 30 Dec 2026). Who bears whom, where, and on how long a stalk is read from the cluster in open flower. Open flowers make room for each other in that state once, since their size does not depend on the date (build; the host took it over the design below). Fruit then only turns the stalks.
- **A heavy fruit takes one way for its whole growth** (build's proposal, host's yes). Its stalk is settled once, against every other at twelve sizes from a twelfth to full, and has turned there by the first of them.
- **Tried for the coconut and left.** "Over 5 %" is the share of pairs that reach into each other by more than a twentieth of their radii.

  | Way | Farthest hop | Over 5 % | Deepest |
  | --- | --- | --- | --- |
  | Master: settled anew each day | 13.4 mm | 0.89 % | 0.14 |
  | Up a fixed ladder of sizes, 8 rungs of 4 rounds | 2.3 mm | 2.3 % | 0.31 |
  | The same, 16 rungs of 4 rounds | 2.6 mm | 1.3 % | 0.17 |
  | Settled once at full size, turned there with its size | 1.0 mm | 1.35 % | 0.85 |
  | One lean on top of its sinking, clear at ten sizes | 0.3 mm | 0.33 % | 0.46 |
  | One way, clear at four sizes | 0.3 mm | 0.42 % | 0.45 |
  | **One way, clear at twelve sizes** | **0.3 mm** | **0.31 %** | **0.08** |

  Sixty-four rungs hopped 11.6 mm: a finer ladder does not converge. Fruits clear of each other when full can pass through each other at half size, because a fruit's middle moves out along its stalk as it swells. Ten to twenty sizes all pass; twelve is one of them.
- **What a pressed stalk does.** It hangs from the start as it will when its fruit is full. The median coconut stalk hangs 43 degrees below level while the fruit is between a fiftieth and a tenth grown (master: 9), and 57 from a quarter on (master: 83 at half size, 60 at full).
- Unreal will place fruit for two dates six days apart and move it between them, so it glides over these hops (`trees-in-unreal-bear-their-fruit`). It does not wait for this spec.

## Result

Built 30 Dec 2026, on 57e3aea4b.

- **R1**, farthest move in 15 minutes: hawthorn 12 mm before and under 0.05 mm now, forked cherry 18 and under 0.05, coconut 13.4 and 0.3, fan palm 165 and 0.5. A cluster at a shoot's end still hopped by 4.2 mm in the first build, because its flowers made room beside the axis as the fruit had bent it; they now do beside the shoot as it grew, and the move is under 0.05 mm (review of #586).
- **R2**: no present test was changed. A new one, `a_fruit_swells_beside_the_others`, holds the fruits of the hawthorn and the coconut to master's overlap on 300 dates. `hawthorn.jpg`, `cherry.jpg`, `coconut.jpg` and `fanpalm.jpg` in `.flow/evidence/fruit-moves-to-its-place-and-never-hops/` show master left and this right, in flower above and in fruit below. The flowers stand where they stood.
- **R3**, a cherry of 40 years in flower: 57 ms, before 61. A cluster's florets are now drawn from their keys once.

  | 1,000 clusters | Before | Now |
  | --- | --- | --- |
  | Forked cherry in fruit | 33.7 ms | 29.7 ms |
  | Hawthorn in fruit | 66.2 ms | 79.3 ms |
  | Coconut in fruit, its 16 clusters | 0.09 ms | 0.34 ms |
  | Date palm of the palm spec, 3 clusters of 500 dates, ripe | 13.6 ms | 21.5 ms |
  | The same, dates half grown | 1.0 ms | 21.5 ms |

  That date palm hopped too, by 20 mm on master and by 0.4 mm now. The one measured above for this spec did not.
- Shipped trees: 11 starts and 9 presets at up to 20 years, on 8 dates each, are placed bit for bit as before.

## Weak spots

- Where a cluster's fruits crowd on one point, past 64 pairs for each fruit, the pairs are not kept in memory but asked again in every round (review of #586). The fruits stand the same, bit for bit; with no list at all the date palm of the palm spec takes about nine times as long. It lists 13 pairs for each fruit.
- Two fruits of one cluster that grow at different times are asked only at equal shares of their growth.
- Fruit of a forked cluster is still not kept clear of its neighbours, as before.
- The twelve sizes were chosen on one coconut's 12 clusters and one hawthorn's 20.

## Open Questions

- Whether the hop is visible in the browser when a year is played was not looked at. It places its fruit by the same code.
