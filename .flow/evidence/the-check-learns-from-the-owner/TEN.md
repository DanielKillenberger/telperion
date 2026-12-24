# The merged check on ten trees the owner has judged

## Protocol, fixed before the first judgement

24 December 2026. The owner judged the newest versions of ten species at 13:11. The check as merged in #363 judges the same ten, unchanged, to answer two questions: how many of the good ones does it refuse, and does it still refuse the others?

| The owner says | Species |
|---|---|
| Good enough (6) | lime, acacia, rubber tree, crape myrtle, frangipani, windmill palm |
| Not yet (4) | ghost gum: leaves should stand in plumes at the limb ends; teak: no comment; witch hazel: too many branches; hawthorn: flowers scattered instead of lying along the branches |

- **Pictures.** Every photograph and every new drawing of the owner's page, with its caption, two to a picture. The older drawings ("Last time") and the page's notes are left out. Where the page set a new drawing beside an older one, the judges see the new one alone.
- **Questions.** The shared part of `scripts/tree-check/rubric.md`, word for word, in the wrapper of the earlier tests ([RESULT.md](RESULT.md)): no library card and no sheet of measurements, so no numbers speak.
- **Judges.** Astra 6.3 (A) and Opus 5.6 (B), one judgement each for every tree, in new sessions of five trees, in random order under random names. They are told nothing of the owner, of the purpose or of how many should pass. While they judge, this file is not in the folder they work in.
- **Counting.** `scripts/tree-check/verdict.py` reads the answers and joins them: refused only when both judges refuse; publish when A passes; otherwise the owner is asked. An answer that cannot be read, or lacks more than one mark, is sent back once for its form, never for its content.
- **Afterwards** neither the questions nor the bar nor the form changes on the strength of these ten.

## Result

**The check refuses five of the six good trees and asks the owner about the sixth. It still refuses the other four. As it stands it cannot tell a good drawn tree from one that is not.**

The protocol above was pushed as `b01981e11` before the first judgement. All 20 answers came on the first try with every mark copied (87 pictures each judge), none was sent back, and the session logs show that the judges opened only their prompt, the ten items and, Astra, the Flow skill file.

"Severe" is `fatal` or `major`; no finding was `fatal`. One severe finding is enough to refuse.

| Species | Owner | Astra (A) | Opus (B) | Joint | Severe findings, A / B |
|---|---|---|---|---|---|
| Lime | good | refuse | refuse | **refuse** | both: tiers of projecting limbs instead of a closed crown; bark in short level rows. B: trunk too thick for its age |
| Acacia | good | in doubt | in doubt | ask the owner | none. A cannot make out the leaflets; B has two minor faults |
| Rubber tree | good | refuse | refuse | **refuse** | both: deep netted bark, should be fairly smooth. A: repeated bright stripes on the leaves |
| Crape myrtle | good | refuse | refuse | **refuse** | both: flowers inside the crown, not at the shoot tips; smooth petals, should be crinkled. A: winter twigs repeat. B: stems fused at the foot |
| Frangipani | good | refuse | refuse | **refuse** | both: thin winding branches, should be thick and blunt; flowers on bare low shoots. A: leaves on the trunk; flat star flowers |
| Windmill palm | good | refuse | refuse | **refuse** | both: trunk of wood and pegs, should be shaggy fibre; fans in tiers with gaps. A: old leaf bases repeat; stiff fan tips |
| Ghost gum | not yet | refuse | refuse | refuse | both: one leader with thin side limbs; no separate rounded leaf clumps; seams across the trunk. A: leaves in repeated tassels |
| Teak | not yet | refuse | refuse | refuse | both: long bare lower limbs; bark in level folds on the root flutes. B: a dozen limbs from one point |
| Witch hazel | not yet | refuse | refuse | refuse | both: straight parallel rods; too few leaves; stems from one narrow foot. A: twigs repeat; leaves lie level. B: leaf shape |
| Hawthorn | not yet | refuse | refuse | refuse | both: bare parallel branches. A: large gaps; flowers evenly repeated. B: limbs that loop down |

### Does it refuse the four for the owner's reason?

- **Ghost gum:** yes, both, severe.
- **Hawthorn:** both name the evenly scattered flowers, A severe, B minor. B refuses it for its branches.
- **Witch hazel:** not in the owner's words. Both see straight parallel stems; both ask for more leaves, and nobody says "too many branches".
- **Teak:** the owner gave no reason.

### What refuses the good ones

The conducting session looked at the pictures of the five afterwards. The main findings are real: the palm has no fibre, the lime does stand in tiers, the crape myrtle does carry flowers low inside. They are not inventions and mostly not trifles. The owner sees a believable tree of its kind; the check measures the distance to one photograph. Its rule for `major` is "you notice it at once beside the photograph", and at today's quality that is true of nearly every drawn tree.

- **By kind:** severe in both judges on the five good ones: bark 3 times, crown or branching 3 times (the palm's gaps have two different letters), flowers in the wrong place twice, form of the flower once.
- **Neither one letter nor a count separates the two groups.** Severe findings of both judges together: good ones 0, 3, 5, 6, 6, 6; the others 5, 5, 7, 9. If bark and flower form could never be severe, at most the rubber tree would escape.
- **The real pairs hid this.** The earlier control had no severe false alarm on two photographs of real plants ([RESULT.md](RESULT.md)). It could not show how a good drawn tree is treated.

### Proposal, not carried out

1. **Until a new bar has passed a fresh test, the check refuses nothing by itself.** Its findings go to the owner as notes beside the pictures. The runbook already says to stop when both judges refuse a tree the owner calls good (`docs/screen-a-species.md`, "Before the first batch").
2. **Change what `major` means, not the questions.** From "you notice it at once beside the photograph" to "beside it, a person who knows the species would no longer accept this as a tree of its kind". Every other real difference stays on the list as a note, and three minor notes no longer refuse.
3. **Show the judges the level.** Two or three of these six, photograph beside drawing, marked "good enough", go into the prompt before the tree to be judged. They can then never be used as test trees.

Whether this works is unknown. These ten may shape the new wording; they cannot prove it.

### A fresh test

Ten species whose words and pictures shaped no question here, chosen to cover the same kinds of plant: common hazel (139), orchard apple (74), Persian silk tree (87), European ash (112), Lombardy poplar (137), olive (126), mango (187), Cuban royal palm (171), Italian stone pine (57), Coast Douglas-fir (143).

- The owner judges first, on new drawings, and the answers stay closed until both judges are done.
- It needs trees of both sorts, at least four good and four not yet; otherwise add species until it has them.
- The sealed page of the first round was not opened. Any of the ten that is on it should be swapped, because an older verdict exists.
- Not usable: these ten, sugar maple, breadfruit and Bismarck palm.
