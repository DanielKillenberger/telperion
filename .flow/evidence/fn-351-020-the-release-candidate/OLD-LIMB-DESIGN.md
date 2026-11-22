# The old limb stops and the crown renews from its dormant buds: design for a throwaway build, 22 Nov 2026

Host's design (Fable), 22 Nov 2026 15:30. Owner, 19 Nov 2026, on the old oak: "no limb grows like that"; on the host's three steps, after they were explained: "ok go". Throwaway branch only; nothing enters the candidate before the owner has seen the sheets.

**Tags.** [measured] with its record. [source] with its record in `RENEWAL-SOURCES.md` or `LIMB-SOURCES.md`. [code] read by the host in `.worktrees/cand` at `3f06c3be6` (`dormant.rs` head and `carried`, `grow/wake.rs` to line 80), or by a worker where its record is named. [arithmetic]. [estimate] the host's. [unknown].

## 1. What is known

- An old limb of the candidate's oak is a chain of one-year relays: a bough past its `lifespan` of 60 is relayed every year by a shoot born already past it [measured, code: `LIMB-PATHS.md`, `RELAY-CHAIN.md`].
- With no relay after an ended age (`relayEnded` 0 on PAs 6, 7, 9) the yearly kink is gone, big limbs' slenderness falls from 142 to 178 to 58 to 80, and the crown starves: the year's leaf falls to 200, 651 and 1,289 m² from 690, 1,530 and 2,126 [measured: `RELAY-CHAIN.md`, V1].
- A sleeping bud wakes on a clock drawn when its node grew, a delay and then an exponential wait at its zone's rate, and "only while the axis that bears it lives, through that axis's continuations and relays" (`dormant.rs`, `carried`: an axis with no successor bears a waking bud only while `apex_end` is none) [code]. The oak states sleeping buds on the limb (PA 6) alone: 0.1 a bud place, of the branch kind (PA 9), delay 6 years, rate 0.04 a year [code: `oregon-white-oak.values`].
- Real oaks [source]: dormant buds stand at the base of every year's shoot and at branch bases, 50 to 70 a metre on young trunks, live 40 years and more and keep pace with thickening (Meier et al. 2012 on Fontaine 2001 and Colin 2010). Oregon white oaks carried 4.3 epicormic branches a tree with no major limb dead and 38.6 with all dead, and 92% of new ones came within two years of release (Devine and Harrington 2006). On old long branches they arise towards the base (Meier et al. 2012). An open-grown oak's crown is full at 80 to 120 years and its outer twigs then extend "often very slight"ly (White 1998; Lonsdale 2013).

## 2. The rule, in three parts

### A. A limb's leader stops when its age ends

The oak's `relayEnded` is 0 on PAs 6, 7 and 9. Rows only, as `RELAY-CHAIN.md`'s V1. A relay after a failed or aborted apex stays as it is: that is a living shoot replaced, not an aged one.

### B. A sleeping bud wakes while the wood it stands on stands

A bud's bearer no longer has to have a living leader. The bud wakes if its node's wood is still held by the tree: the axis and the growth unit that bore it are there and not shed. Its presence is what carried the wood to its node (its unit's persistence and the units' before it), no longer what carried the apex on beyond it. An ended axis that holds a bud that can still wake stays open, as the working set already keeps an axis open on the way to a sleeping bud.

### C. A bud is released when the leader beyond it ends

Today's clock is kept and its hazard is no longer constant:

```text
hazard = rate                      while the leader of the axis it stands on lives or is carried on
hazard = rate × release            from the cycle that leader ended with nothing carrying it on
a bud wakes when its summed hazard since its delay reaches its keyed threshold
```

- One keyed draw a bud, as today: its exponential threshold. With no leader ending, the waking time is today's to the bit.
- `release` is one constant of the rule, 9: the ratio of epicormic branches on Oregon white oaks whose major limbs had all died to those with none dead, 38.6 to 4.3 [source: Devine and Harrington 2006, full text]. [listed estimate: a ratio of counts standing in for a ratio of hazards.]
- A bud's release moves its waking by degree with the cycle its leader ended; a pause and any cores give one tree, since the ending is itself keyed.

### What wakes, and where buds are

The sources put dormant buds on all wood and give no count by branch order. The preset puts them on the limb alone. Which is right for the bough is not settled by a source, so the build grows three variants:

- **W1:** A, B and C with the oak's rows as they are (buds on the limb only, waking as branches).
- **W2:** W1, and the bough's (PA 7) zones given the limb's own sleeping-bud rows (0.1 a place, kind 9, delay 6, rate 0.04). [listed estimate: the limb's row carried to the bough.]
- **W3:** W2 with the bough's buds waking as boughs (PA 7), a limb's own form begun again, which the literature calls reiteration [source: Hallé and Oldeman, as `RENEWAL-SOURCES.md` records it].

## 3. Not in this build

- The load wood rule (`LOAD-WOOD-DESIGN.md`); it is added once a limb's course is right.
- Any die-back of a stopped limb's end beyond what shedding already does. Oak's dead branches "persist for many years" [source: Lonsdale 2013], and no number was found.
- Light as a trigger. The sources disagree on whether light wakes a bud or keeps its sprout alive; the grower's light already decides whether a woken shoot lives.

## 4. Expected, said before the build

- The yearly kink stays gone: turning on the ten longest limbs at 300 near V1's 30 to 41 degrees a metre [measured for V1], against 65 to 132 today.
- Leaf at 300 above V1's and at or under today's, most under W2 and W3 [estimate, no number: how many buds stand on wood that outlives its leader is unknown].
- **Unknown, and the reason for the build:** whether the renewed crown reads as an old oak's; whether W3 runs away into ever more boughs.

## 5. The build

Branch `fn-351-old-limb` from `fn-351-relay-probe` (the readers, the still scripts and the row override are there), worktree `.worktrees/oldlimb`, local only. B and C behind one probe switch, off by default; with it off and the rows as shipped the oak at 40, seed 1001 keeps `8411091564324910132`.

**Bars:**

- **Dormant:** switch off, digests unchanged on every preset.
- **One seed one tree** with the switch on: the same request twice; a pause begun at 60 and extended to 120 against 120 grown at once; one core against a checked four.
- **No bud wakes on shed wood:** counted, zero.
- **Reported, the owner's eye being the bar:** for V0, V1, W1, W2, W3 on seeds 1001 and 1007 at 120 and 300 (and seed 1007 at 200): height, spread, trunk, leaf, living tips, wood volume; `OLD-OAK-LIMBS.md`'s slenderness; `LIMB-PATHS.md`'s turning and relays on the ten longest limbs; buds woken by decade and how many were released ones; the yearly length growth of woken shoots in their second to fourth years beside the sources' 20, 28 and 36 cm; the woken branches a tree holds at 300 beside the sources' 4.3 and 38.6.
- **Sheets:** seeds 1007 and 1001 at 300, the five variants side by side, bare above and in leaf below, on the camera of the sheet the owner judged; seed 1007 at 120 and 200 likewise, bare.

## 6. What the builder may not decide

The rule's three parts, the constant, the rows of each variant, what "stands" means beyond section 2B's words. A question on any of these goes into the report and that part stops.
