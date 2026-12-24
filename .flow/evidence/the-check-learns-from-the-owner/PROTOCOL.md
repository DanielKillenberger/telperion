# How the new questions are tested, fixed before the first run

24 December 2026. The rubric on `master` ("before") and the one on this branch ("after") judge the same pictures. Two judges, Astra 6.3 and Opus 5.6, new sessions for each arm. Item names are random, and drawn trees and controls are mixed. No judge is told that there are controls, what the owner said, or how many are expected to pass.

## The 14 items

| Items | What | Counts for |
|---|---|---|
| 3 | Bismarck palm, sugar maple, breadfruit, the pictures of the owner's page of 23 December. No question was made from their words | hit rate, unused |
| 3 | frangipani, crape myrtle, rubber tree, the NEW stills of `cc0e4f039` | hit rate, apart; nothing is claimed from them on stems at the ground, misplaced leaves or how leaves lie together, since those questions come from their words |
| 7 | a second real plant in the place of ours: teak, ghost gum, rubber tree, lime, acacia, frangipani, hawthorn | false alarms |
| 1 | ghost gum, 60 years, seeds 1 to 3 (`f7bd38c4f`) | nothing; recorded |

The nine species of [COMPARISON.md](COMPARISON.md) are judged again with the new questions. That shows only whether the questions reach the faults they were made from.

## The owner's points

| Tree | Points | Named when a finding has |
|---|---|---|
| Bismarck palm | leaves; colour; too regular and clean | L, Z or D; C; R |
| Sugar maple | shape of the crown; bark, trunk, roots | H, N or K; B or T |
| Breadfruit | flowers or fruit; bark, trunk, roots | F, or W on flowers or fruit; B or T |
| Frangipani | leaves still hang too little; leaves coming out at the stem | D, or words that say so; W on leaves, or words that say so |
| Crape myrtle | too dense outside; too many separate stems | N, or words that say so; K on the count |
| Rubber tree | the real one has more hanging layers of leaves | D, or words that say so |

Twelve points. A finding in the opposite direction is a miss. Minor findings count as named and are shown apart.

## False alarms

Every fatal or major finding on a control is a false alarm and is listed with the question it came from. A question that mostly gives false alarms is reworded or dropped. The bar, "one fatal or major, or three of the six questions", does not move.
