# Can the judges tell which drawing is closer? (R4)

## Protocol, fixed before the first judgement

24 December 2026. Two judges see a photograph and two drawings, A and B, and say which is closer to the photograph, or `equal`. The prompt is `scripts/tree-check/closer.md`, the one R3 will use. The pictures come from the owner's page of 24 December and are laid out by `lay_pairs.py`. `pairs.json` holds which drawing is which.

**Pairs of two versions.** The older drawing ("Last time") against the first new one, at every view that has a photograph. A species counts when the owner had turned the older version down and has said which way it moved:

| Species | What the owner said | Preferred |
|---|---|---|
| Rubber tree, crape myrtle, frangipani | on the older drawing itself: "real one has more droopy carpets still"; "Not yet"; "leaves still hang too little, but pretty good". "Good enough" now | newer |
| Lime, acacia | turned down in the first round. The older drawing here is the repair made after that, shown without a new word from the owner. "Good enough" now | newer |

**Left out.** Ghost gum: the owner calls the new branching "pretty close", but the earlier words were about a version before the older one on this page. The pair is shown to the judges and written down, and does not count. Windmill palm: the older version was shown, but the owner wrote nothing about it, so it was not turned down. Teak: "Not yet" and no more. Witch hazel: "too many twigs" before, "too many branches" now, which gives no direction. Hawthorn: the words describe the new flowers and do not say whether the older tree was closer.

**Pairs of two seeds.** For all ten species the first new drawing against the second. Both are the same version, so neither should be clearly closer.

**Judges.** Astra 6.3 and Opus 5.6, two new sessions each, eight items a session. The pair of versions and the pair of seeds of one species are in different sessions. Names, order and sides are random, and what one judge sees as A the other sees as B, so a liking for one side cannot make them agree. They are told nothing of versions, seeds, the owner or this test. This file is not in the folder they work in.

**Counting.** The line for the whole tree decides. Both judges together pick a drawing when both name the same one. Anything else is no pick, and the older version would stay. An answer that cannot be read, or lacks more than one mark, goes back once for its form, never for its content.

**It holds when both are true:**

1. both judges together pick the newer version in at least 4 of the 5 counted pairs, the same share as 8 of 10;
2. both judges together pick one of two seeds in at most 1 of the 10 pairs of seeds.

Each judge alone and the lines for the single points are written down and do not count. If it misses, the work stops and the host is told. The prompt is not reworded.

**What it cannot show.** In every counted pair the newer drawing is the right answer, and there are only five. A judge who always liked, say, the fuller crown could pass.

## Result: it misses, on both conditions

Run once on 24 December 2026, after the protocol was pushed (`1d292db73`). Four sessions, 16 items for each judge, all marks right, nothing sent back. The session logs show each judge opening only its own prompt and pictures.

1. Both judges together pick the newer version in **2 of 5** counted pairs. Needed: 4.
2. Both judges together pick one of two seeds in **2 of 10** pairs. Allowed: 1.

| Two versions | Astra | Opus | Together |
|---|---|---|---|
| Rubber tree | newer | newer | newer |
| Acacia | newer | newer | newer |
| Lime | newer | equal | no pick |
| Crape myrtle | equal | newer | no pick |
| Frangipani | newer | older | no pick |
| Ghost gum (not counted) | newer | newer | newer |

| Two seeds, one version | Astra | Opus | Together |
|---|---|---|---|
| Ghost gum | second | second | **second** |
| Lime | first | first | **first** |
| Teak | second | first | no pick |
| Acacia | first | equal | no pick |
| Hawthorn | first | equal | no pick |
| Windmill palm | second | equal | no pick |
| Rubber tree, crape myrtle, frangipani, witch hazel | equal | equal | no pick |

Alone, Astra names the newer version in 4 of 5 pairs, but also prefers one of two seeds in 6 of 10. Opus names the newer in 3 of 5 and prefers a seed in 3 of 10.

**What the answers show.** These are observations after the fact and prove nothing for a next try.

- The two judges never agreed on an older version. The misses are disagreements and `equal`, which would send a real improvement back.
- In the two pairs of seeds they agreed on, both gave the same visible reason: one ghost gum keeps a single leader and the other divides low; one lime is squat and the other tall. So one drawing of each version compares two individuals as well as two versions. The owner's page does not say whether the older and the newer drawing share a seed.

The comparison is not relied on. The prompt was not reworded and nothing of R1 to R3 was built on it.
