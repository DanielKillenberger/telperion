# The cause (R1), measured 25 Dec 2026 on dafe956d1

The valley was grown natively as the page grows it: `landscape_specs`, eight neighbours within 25 m, every tree a year at a time under last year's crowns. Trunk: root to highest node in 0.4 m pieces, below the top metre. Turn: between two pieces. Sweep: largest distance from the chord of any 4 m of trunk, in cm per metre.

## Spruces of the 256-tree valley (130), one thing switched at a time

| Run | Turn, mean / worst | Trees over 12° | Largest lean, mean / worst | Trees over 8° | Worst sweep |
|---|---|---|---|---|---|
| As shipped | 16.4 / 57.3 | 87 | 10.0 / 31.9 | 81 | 7.0 |
| No neighbours | 16.4 / 33.9 | 86 | 10.0 / 22.6 | 80 | 7.6 |
| Leader ignores light | 16.0 / 33.8 | 84 | 9.9 / 22.1 | 81 | 5.7 |
| No crook where a bud hesitates | 15.6 / 33.7 | 82 | 9.5 / 22.0 | 75 | 7.3 |
| No sweep term | 16.7 / 58.3 | 85 | 9.9 / 32.3 | 79 | 7.4 |
| No wander | 11.9 / 56.4 | 61 | 6.9 / 31.0 | 58 | 7.4 |
| No light, crook, sweep or wander | 6.7 / 57.9 | 34 | 4.0 / 31.5 | 34 | 7.8 |
| Righting cannot pass the vertical | 5.7 / 13.8 | 2 | 5.5 / 13.6 | 33 | 3.2 |
| The same, and the crook rights itself too | 3.5 / 6.3 | 0 | 3.4 / 7.1 | 0 | 2.2 |

Worst trees as shipped: #188 (seed 10180, 66 years) 57°, #91 (10083, 59) 34°, #51 (10043, 36) 33°, #180 (10172, 52) 33°. In the 1,024-tree valley #438 and #841 reach 60° and 58°.

## The cause

`steered` in `propose.rs` turns a year's shoot in one step: turning rate times length. The rate that pulls a leader upright is 4.8 per metre for the spruce, and a vigorous leader grows 0.7 to 0.9 m a year. The product is over 2, so the shoot turns past the vertical by more than it leaned, and next year's shoot turns back further still. The leans settle near 30° to alternate sides. Tree #438 from year 21 on: 25° west, 28° east, 30° west, 28° east, and so on for 35 years. Wander, light and crooks only start it. A vigorous tree does it alone too.

The leader never dies in shade and no side branch takes over: the axis is the original one to its last shoot.

The other shipped species keep the product under about 1, so none overshoots this way. Their trunks bend through forks and wander.

## The owner's tree

Not singled out. Twelve corners read off the screenshot were fitted against every spruce at every year in the 64-, 256-, 512- and 1,024-tree valleys. The best fits miss by 3.5 px of an 18 px zigzag, and several trees tie. #188, the worst tree of the default valley, is the best fit there. It shows the same pattern: yearly pieces leaning about 30° to alternate sides.

## The bar's source

The German roundwood agreement's sheet for spruce and fir (RVR, 1 July 2023) allows a simple sweep of 1.0, 1.5, 2.0 and 3.0 cm/m in classes A, B, C and D at 35 cm mid-diameter or more: <https://rvr-deutschland.de/wp-content/uploads/2023/06/Merkblatt_Fichte_Tanne_Stand_2023.07.01.pdf>. One corner in the middle of a 4 m log reaches 3.0 cm/m at 6.9°. No published lean was readable; the paper that measured it (Jacobs and others, 2020, 868 spruces) is behind a paywall.
