# What the tree maker reaches, 27 Dec 2026

`docs/tree-maker.md` describes the tool, `JUDGE.md` holds every trial and judgement.

| Criterion | Result |
|---|---|
| R1 time | met: ten species of ten habits, median 136 s, longest 213 s, waits for the card not counted |
| R2 tokens | met: median 33,950 new tokens |
| R3 quality, moved to a spec of its own | **not met, either half.** Of three accepted species made from nothing the blind judge took the accepted tree each time, and two of the new ones had a fatal fault. Of the ten, one had no severe fault, two only such as no parameter mends, seven had others |
| R4 the computer counts | met: the solver fits every number, over two seeds side by side |
| R5 looks | met but for "a few seconds": six looks at most, one picture each. A call that solves takes 8 to 16 s, and up to three times that for a heavy tree |
| R6 real causes | met: rows by degree within bounds, wood untouched, gaps named |
| R7 newest engine | met for rows added or renamed; a whole group renamed needs a change |
| R9 sorting | met on the ten of the trial and on seven made since, below |
| R8 four at once | met: nobody waited for another agent; waits came from other programs on the card |

Instead of more mending the maker says at the end what it believes, so that a person looks first where it is needed (host, 27 Dec 2026).

## Does the belief sort as a person does?

The question was put to a session that knew neither the host's verdicts nor its purpose, on the ten trees of the third trial and the three of R3.

| Tree | The host | The belief |
|---|---|---|
| lombardy-poplar, european-rowan | good | ready |
| silk-floss-tree | good, but for the thorns | not reached: thorns |
| bigleaf-hydrangea | good | second look: whips at the edge |
| western-hemlock, london-plane, english-yew, california-fan-palm | not yet | second look |
| mediterranean-olive, joshua-tree | fail | second look; not reached |
| the three of R3 | taken for the worse by the blind judge | second look |

No tree the host turned down came out ready. Asked for faults in place of parts, the same kind of session faulted all thirteen.

Then the makers themselves were asked, six species made afresh at 97d76856b and the rowan at 9649cde3d, their own trees before them. All seven agree with the host:

| Species | Own time, s | New tokens | The maker's belief |
|---|---|---|---|
| lombardy-poplar | 98 | 37,587 | ready |
| european-rowan | 115, waits not taken off | 33,732 | ready |
| silk-floss-tree | 75 | 31,649 | not reached: thorns, swollen trunk |
| western-hemlock | 206 | 28,600 | second look: crown and bark off |
| london-plane | 155 | 42,511 | not reached: no sharp-edged flakes of bark |
| joshua-tree | 135 | 42,994 | second look: bark off, two crown widths far off |
| english-yew | 291 | 27,977 | second look: habit, crown and bark off, three numbers far off |

How often a maker is too kind to its own tree is not known: seven is few. The yew came from half a spruce and half a lime, both heavy: two looks filled its time.

## What stood in the way, counted

Of the 30 species made while the tool was built and tried, how many show it in their record or to a judge; and how many of the 191 target sheets speak of it. The sheets were counted by word, so take a figure as near, not exact. "Marks it" counts the sheets that name it among the few points a species is known by.

| What is missing or wrong | Of 30 made | Of 191 sheets | Marks it | Whose work |
|---|---|---|---|---|
| Crown too open or in tiers, trunk seen through it | 14 | not told by sheets | | parameters and solver first; not shown to be the engine |
| Fruit or cones not shown | 16 | 140 | 140 | mostly not tried by the maker; a palm bears none at all, and that is the engine |
| Bark in plates, ridges or scales: ours lie in level bands or a net, too short | 11, in 5 of them clear level bands | 109 | 50 | engine: `bark-breaks-into-plates-and-flakes-never-into-level-bands` |
| Bristling edge: lone thin shoots and bare twigs beyond the leaves | 12 | not told by sheets | | not known: a mix that brought whips is no longer kept, the rest remains |
| Needles all round and even, where the plant has tufts, two rows or two lengths | 6 | not counted | | engine |
| Trunk too slender for the height | 6 | not told by sheets | | the start's wood, which nobody moves without a source |
| Bark that flakes in patches or peels | 3 | 42 | 23 | engine: no hard-edged flakes |
| Skirt of dead leaves: ours is a short collar | 3 | 4 | 4 | engine |
| Swollen or bottle trunk | 3 | 8 | 5 to 8 | engine: no such part |
| Hollow, fluted or knotted bole | 3 | 12 | 12 | engine, fluting apart |
| Thorns or spines on the wood | 2 | 15 | 15 | engine: open spec `a-trunk-can-carry-spines` |
| Leaves in dense tufts at the ends of thick arms | 1 | 8 | 6 to 8 | a start of that build is missing; whether a parameter reaches it is not known |
| Scale leaves on cord-like shoots | 2 | 8 | 8 | a start is missing; stood in for by a compound leaf |
| Leaf divided twice | 1 | 8 | 8 | comes with the leaves of a start that has such |
| Aerial and prop roots | 0 | 4 | 4 | engine |

By species touched, the level bands of bark lead, then flaking bark, then thorns. The crown's openness and its bristling edge show in the most trees made and no sheet names them.

## An engine fault found: bright and black patches on palm boots

The retained leaf bases of a palm carry hard-edged patches lit unlike the face round them, on the sunny side black, so a trunk seems to have holes. The shipped date palm shows it:

```sh
target/ci/examples/headless --preset date-palm --seed 1 --no-figure --out boots.png \
  --camera '{"azimuth":205,"elevation":0,"targetHeight":0.15,"distance":4}'
```

The bases are laid in `crates/telperion-core/src/pipeline/branching/leaf_bases.rs`. The cause was not looked for: it is judged from pictures alone.

## Weaknesses that stay

- A species needs a start of its build: palms with fans, thick-armed rosette trees and scale-leaved ones have none, or one.
- The belief rests on the maker's own look at small pictures.
- When the three of R3 were judged, the acacia stood at 60 years and the windmill palm at 35, not the 115 and 17 they were accepted at. As starts they now have those ages.
- Thyme, sage and lavender come out too tall.
- A refit keeps the colours and reads the sheet no more, only its recorded aims.
- One making used up to 1,562 MiB of the card, 2.7 GB of memory with four at once.
