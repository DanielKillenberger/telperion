---
id: fruit-moves-to-its-place-and-never-hops
title: Fruit moves to its place and never hops
after: [a-flower-stalk-forks-into-smaller-stalks, a-palm-flowers-and-fruits-among-its-fronds]
---

## Goal

As fruit grows heavier its stalk sinks, a little each day. In some clusters single fruits jump: from one quarter of an hour to the next they stand elsewhere. Whoever plays a year sees it as a twitch. A fruit shall go to its place by degree.

## Acceptance Criteria

- **R1:** On 300 dates of a year, no grown fruit moves more than 1 mm in 15 minutes, on a hawthorn, a forked cherry, a coconut and a fan palm. The test is written and fails today: `.flow/evidence/fruit-moves-to-its-place-and-never-hops/hop_tests.rs`. It goes to `crates/telperion-core/src/pipeline/foliage/bloom/`, with `#[cfg(test)] mod hop_tests;` in `bloom.rs`, and takes 3 s.
- **R2:** Open flowers still make room for each other, heavy fruits still lie beside each other and forked stalks still join as they do: the present tests of `umbel_tests.rs`, `fork_tests.rs` and `tests.rs` pass unloosened, and a hawthorn, a forked cherry, a coconut and a fan palm in flower and in full fruit are shown before and after.
- **R3:** Placing the flowers of a cherry of 40 years takes no longer than before by more than measuring error.

## Boundaries

- The core's placement only (`bloom.rs`, `fork.rs`, `umbel.rs`). No renderer changes.
- How far a stalk sinks under its fruit stays as it is.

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
- **A way, not tried:** choose the bearers once, from the cluster as it stands without fruit, and let only their places move. For the room no way is proposed. What it needs is a rule whose result depends on the sizes by degree.
- Unreal will place fruit for two dates six days apart and move it between them, so it glides over these hops (`trees-in-unreal-bear-their-fruit`). It does not wait for this spec.

## Open Questions

- Whether the hop is visible in the browser when a year is played was not looked at. It places its fruit by the same code.
