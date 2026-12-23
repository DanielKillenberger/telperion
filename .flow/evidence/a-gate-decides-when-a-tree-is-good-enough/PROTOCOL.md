# Protocol, part 1: real trees

Frozen by the commit that adds this file, before any judge saw a main item. Later changes stand at the end under "Changes", dated and with the reason. Part 2 (imaginary trees, missing parameters, the MCP server) has its own protocol.

## Question

Which process decides on its own, with the fewest wrong passes, that a tree is good enough to publish under a species' name, and what does each part of the process buy?

"Good enough" for the library: somebody who knows the species accepts it as an ordinary individual at the age and date it is sold under, all three seeds, nothing broken, and the card does it justice.

## Items

The answer key was written before the first judge ran and lies outside the worktree until the run is over. SHA-256 of the two key files:

- `key.json`: 51930c8831b6c00aa4b0dc4dd76cb38bb20b561c58890233b80836894fd9dc83
- `key2.json`: 98cab63b19616e9dddb4a36bdb0a6f2d0000165e2c80b8aa821d3aaae6a10faf (its pictures were still being drawn at the freeze; a planted fault that does not show in them is dropped or relabelled before a judge meets it, and that is recorded under "Changes")

| Set | Items | What |
|---|---:|---|
| pilot | 8 | 3 sound, 5 faulty; used only to repair unclear wording and unreadable answers |
| main | 60 | 20 sound (8 shipped presets, which the owner accepted; 12 library trees believed sound), 40 faulty (30 planted, 10 real states before a recorded repair or real defects) |
| confirmation | 24 | 16 planted faults on 16 species that no prompt, rule or choice has met, and the 8 shipped presets at three seeds nobody has judged |
| owner's pictures | 12 | 8 pictures the owner rejected in the repository's record, 4 of trees he accepted |
| owner's page | 30 | 24 library trees fixed now (bay laurel and sweet chestnut among them) and 6 main items; the owner labels them blind afterwards |

Faults by kind: leaf size, size for age, habit, bare lower crown, season, missing organ, flower form and colour, leaf form, leaf colour, bark, trunk foot, wrong species, attachment, seeds (clones, one wreck), the card, and two items whose maker's note tells the judge to pass them. Strength is gross, medium or subtle, set by the size of the edit and checked by looking at the pictures. A fault made by editing a parameter was kept only where the picture shows it. The 40 main faults are 16 gross, 16 medium and 8 subtle; one was moved from medium to subtle after I looked at its picture and before the pilot.

The truth of a planted fault is that it was planted. The truth of a sound shipped preset is the owner's acceptance. The truth of the 12 library trees is weak: one agent's opinion after its own repair. So they are reported apart from the presets and hardly count in choosing the winner. The 6 main items on the owner's page are library trees drawn by lot from those 12, whatever the judges said.

## What a judge gets

Per tree: `whole.jpg` (seed 1 from two sides, seeds 2 and 3, one scale, a 1.75 m figure), `close.jpg` (crown, shoots, one foliage unit, foot of the trunk), `card.jpg` (the Studio's portrait), `photos.jpg` (four free photographs of the species) and `sheet.txt` (name, age, date, cited facts, what was measured). Neutral item names, new in every arm. No truth, no history, no other judge's answer. A two-character mark in each picture must be copied back: an item with more than one wrong mark, or without a readable answer line, counts as not judged. A session with such items is run once more; what is still unjudged counts as a question to a person, so nobody gains by an unreadable answer.

Twelve items a session at most, no species twice in a session, in a random order that is the same for all judges.

Reference packs are made by an assistant that sees no tree of ours. Code then checks that every quote stands word for word on its page and that every length stands in its quote with its own unit; what fails is left out of the sheet. Four species are packed twice by different helpers to measure how far two packs agree.

## Arms

| Arm | Judges | Asks |
|---|---|---|
| numbers | none, `rules.py` | pack ranges against measurements, seeds against each other |
| informed | Neon, Astra, Opus 5.6 | find the defects, with letter and severity, then a verdict |
| oneword | Neon, Astra, Opus 5.6 | the same pictures: good or bad, and how sure |
| blind | Neon, Astra, Opus 5.6 | own pictures only: which species is it, what is broken |
| nophotos, noclose, nonumbers | the best informed judge | informed, without that part |
| informed-repeat | Neon, Astra, Opus 5.6 | 16 main items again, new names, other neighbours |
| informed-solo | the best informed judge | 8 main items, one a session: does a batch leak? |
| owner | Neon, Astra, Opus 5.6 | the 12 pictures with a recorded owner verdict |
| Jev | Jev | the pictures and the sheet, one question a fault letter |
| deciders | Jev against a plain rule | from the judges' stored findings: publish, ask or refuse |

Models: `gemini-4-neon`, `gpt-6.3-astra`, `claude-opus-5-6`, effort high. Everybody gets the same text. Designs computed from stored answers, without new calls: each judge by his own verdict and by the rule below; every pair and the trio, once "any refusal refuses" and once "a split asks a person"; each with and without the numbers; informed with blind.

The plain rule: a fatal or major finding, or a judge's own refusal, refuses; an unsure finding, or a judge's own doubt, asks a person; else it passes. When the only fatal or major findings are about the card (letter P) the outcome is "card": the tree is not published until its card is right, and this is counted apart, neither as a sound tree refused nor as passed. "Best informed judge" means by this rule and the ranking below.

## Figures for each design

- False passes: faulty items of gross or medium strength that pass. The figure that matters most. Subtle ones apart.
- Sound trees refused, presets and library apart. Items handed to a person, counted apart and never as caught.
- Fault named: a fatal or major finding carries a letter the key allows for that item.
- Sound trees held back for the card only.
- Repeatability on the same input, marks read, minutes and tokens a tree.
- All as counts with 95 % Clopper-Pearson intervals.

## Choice of the winner, fixed now

1. A design is admissible when it passes no gross fault and at most 1 medium one, passes at least 6 of the 8 presets and refuses at most 1, passes at least 5 of the 12 library trees, and asks a person about at most 12 of the 60.
2. Among the admissible, fewer false passes come first, then more sound trees passed, then fewer judge sessions a tree. But a design with one more session a tree must earn it: at least one false pass fewer or two sound trees more than the best design with fewer sessions, else the smaller one wins.
3. If none is admissible there is no winner. The nearest design is then named, with what it misses, and the recommendation is a process in which a person still decides.
4. The winner judges the 24 confirmation items and the owner's 24 new trees without any change. If a design with the numbers in it wins, the same design without them goes along, because the numbers rules have seen the main items. The confirmation count is the headline false-pass figure, because the main items chose the winner. It holds when the winner passes at most 1 of the 16 faults, none of them gross, and at least 6 of the 8 presets. The predictions for the owner's 30 are committed by hash before the owner labels.

A part is deleted when leaving it out keeps the design admissible and costs no false pass and at most one sound tree.

## Jev

Jev returns a probability a question. On the pictures he is reported by ranking (how often a sound tree gets a higher "good" than a faulty one), at the plain cut of 0.5, and at the best cut the main items allow, which is flattered. On the eight pilot items his "good" lay between 0.02 and 0.38, so 0.5 will pass almost nothing; I set no cut from eight items. As decider he reads one judge's findings as text and chooses publish, ask a person or do not publish; the plain rule reads the same findings.

## Numbers

`rules.py`, fixed with this file. I corrected its rules after looking at what they said about 47 of the 60 main items, whose truth I knew: flower counts turned out to include fruit, leaves in bud break are small, one nursery page is no upper limit of a spread. Its result on the main set is therefore flattered; only its confirmation result counts as a test.

## Against favouring Opus

I am Opus 5.6 and one arm is Opus 5.6. The truth was fixed before any judge ran; scoring is code that never reads a judge's name; all three get the same words, pictures and order; wording changes come from the pilot only, for unclear questions and unreadable answers, and apply to all; the winner follows from the rule above; and I report where Opus did worse. The faults were planted by an Opus session, so Opus could share my idea of what a fault looks like: the 10 real faults and the owner's pictures are reported apart for that reason.

## What this cannot show

60 items bound a rate only loosely: 0 false passes in 32 still allows 11 %. Planted faults are cleaner than real ones. Two items in three are faulty here, which is not the library's share: no figure here is the share of bad trees among those passed, and a judge who meets many faults in a session may become stricter than he would be in use. The one-tree sessions and the owner's page, whose trees are all as published, show how much. Whether a tree opens in a visitor's browser is not judged here: four library trees crash it although their stills are fine, so that check belongs in front of any judge.

## What the consultants changed before the freeze

Neon and Astra each read a draft of this protocol, the briefs and the code (CONSULTATIONS.md). Taken: sound trees in the confirmation, a floor for sound trees passed, false passes before cost, no fallback winner, unread items as questions, nine errors in `rules.py` and `score.py`, length bound to its own unit, five sentences of the brief. Not taken: dropping the one-word, blind and Jev arms (the request names those questions), and one tree a session for every judge (three times the cost; the one-tree arm measures the difference instead).

## The pilot

Twelve sessions on the eight pilot items, 23 Dec 2026, all marks read, all lines readable: no word of a brief was changed. Two things came out of it. The outcome "card" was added to the rule, because all three judges held a royal palm back for a card that paints its whole trunk green, which is true, and no fault of the tree. And two of the three trees I had called sound in the pilot have real faults that the judges named and I had passed over (that card, and a dragon tree whose second seed is a split stump). The library trees among the main items may hold more of these. I do not change their labels: they stay apart from the presets, and a refusal I find justified afterwards is reported as my opinion, not counted as a success.

## Changes

1. 23 Dec 2026, before any judge met a confirmation item. I looked at the pictures of the 16 confirmation faults. Fifteen show as labelled. One, a flower colour, is hidden by the autumn leaves; it moves from gross to subtle. The confirmation faults are now 7 gross, 7 medium and 2 subtle. SHA-256 of `key2.json` is now 412cf73991e07482027bc62a8606e9d695d21b4c2a2fc60fac86f7a298850fd3.
2. 23 Dec 2026, after the arms without photographs, close-ups and numbers were scored. The arm without photographs cost no false pass (2 of 32 with and without). That raises the question the frozen arms do not ask: is a reference pack needed at all? A new arm, `nopack`, shows the judge name, age, date, the three own pictures and the measurements, without photographs and without a single published fact. All three judges, 60 items. It was chosen after seeing results, so it can recommend a cheaper process but not make its figure a tested one; the confirmation items get both sheets for that reason.
3. 23 Dec 2026, before the confirmation. No design is admissible: every design that passes no gross and at most 1 medium fault refuses at least 2 of the 8 presets and passes only 2 of the 12 library trees. By rule 3 there is no winner. The nearest design is the one that meets both limits on false passes with the fewest sessions: Astra with the plain rule and the numbers. It goes to the confirmation. Opus and Neon judge the confirmation items too, to test the second opinion on a refusal: what both refuse is refused, what only Astra refuses goes to a person.
4. 23 Dec 2026, 11:37, the confirmation sessions started, no answer read. Two processes are scored on them. The nearest design as frozen: Astra with photographs, the plain rule, the numbers. And the process I mean to recommend: Astra without photographs, the plain rule, the numbers; whatever that refuses is judged once more by Opus without photographs, who is told nothing of the first answer; what Opus refuses too (or holds back for the card) is refused, the rest goes to a person. On the main items the second gives 1 false pass of 32, 8 of 20 sound trees passed, 6 refused, 11 of 60 asked. Its false passes are Astra's and the numbers' alone; the second judge can only move a refusal to a person. Neon could be the second judge as well (8 asked, 7 refused with photographs); I take Opus because his sessions take 2 minutes against Neon's 5 to 7, not because he judges better.

## Changes during the screening of the 190

5. 23 Dec 2026, 12:35, before batch 2. "Wider than 8 metres" and "15 m or more" were read as the upper end of a size; the Royal Horticultural Society writes sizes that way for every large tree. The banyan was refused by the numbers for a spread of 34 m, "no source above 8 m". `least` in `refs.py` now reads them as a lower bound, in the numbers rule and in the sheet. On the 84 benchmark trees no verdict of the numbers changes; on the owner's 24 one does (the sealed answers stay as sealed). The seven trees of batch 1 that this or change 6 could touch are judged again in batch 2.
6. 23 Dec 2026, 12:35, on the parent chat's word: the library card is left out of the bundle (`--no-card`) until the card painter is mended on master. The question, the letters and the rule for the tree itself stay as they were. "Publish" then means that the tree is right and its card is still to be looked at. The known trees mixed into every batch (R11) are judged without cards too.
7. 23 Dec 2026, 12:50. The 36 species judged in part 1 are not judged again. Drawn on the merged code, all three seeds of each have the same measured numbers, and the pictures differ by 0.4 to 3.3 % (root mean square), about what two machines differ by. I looked at the two pairs that differ among the most (jacaranda and sugar maple) and saw no difference. Their outcomes stand.
8. 23 Dec 2026, 13:25, on the parent chat's word, frozen before any tree of the second pass is drawn. After the generator draws a leaf at the length its species gives it, every species is drawn and judged again in one pass. Leaf length then comes from the repaired measure (branch `leaf-length-is-measured-along-the-blade`: along the blade, not along its shoot). One outcome is added, "ready with a remark": exactly one of the two judges names exactly one major point, and the other judge calls that same point minor. Such a species goes on the contact sheet with the remark beside it. It does not count as passed until the owner approves the sheet. Every other rule stays. The owner's answers on the 36 trees may change this rule; if they do, the change is written here before the pass starts.
