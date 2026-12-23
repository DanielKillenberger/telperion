# Protocol, part 2: imaginary trees, missing parameters, the visitor's own check

Frozen by the commit that adds this file, before any judge saw one of its items. It was written after the main run of part 1 was scored and before its confirmation run. Later changes stand at the end.

## A. Imaginary trees

Question: does one rubric serve real and imagined trees, or do they need two?

Items: 25 drawn trees, each with a brief written before it was grown (`key3.json`, outside the worktree, SHA-256 e671e37daaeb8da04394627cbffca125b7e9073c8c47b8062818eec5728b6adf). Twelve briefs have a faithful tree and one that breaks a named point of the brief or is broken in itself: Telperion, Laurelin, a cultivar, an extinct tree, a real species with an invented trait, and seven inventions. The last item is a blue-flowered cherry sold under the plain species name, which must be refused because nothing declares the blue. Ten main items of part 1, five sound and five faulty, are mixed in with the ordinary fact sheet instead of a brief.

Judges: Neon, Astra and Opus 5.6 with `briefs/unified.md`, twelve items a session at most.

Figures: faithful trees passed, unfaithful trees passed, whether the finding names the broken point; and for the ten real trees whether the verdict is the one the same judge gave with the brief of part 1.

One rubric serves both when the best judge passes at most 1 of the 13 unfaithful trees, passes at least 9 of the 12 faithful ones, and changes at most 2 of the 10 verdicts on real trees.

## B. Missing parameters

Question: can a judge tell an unfinished tree from one that no parameter can finish?

Items: twelve descriptions of what is wanted and what is seen, from the repository's record: four where existing parameters do it, two where a limit stops them (one limit is put back to its old value in the judge's copy of the list), four where nothing expresses the cause (three of them have a parked spec), one where only the picture is wrong, and one whose truth is unknown (the sweet chestnut's catkins) and is not scored. The classes stand in `gap.json`, SHA-256 b221cc98cae20d575791179e6d8c195705a6392a7e1b2fdd728cef9548a80454. The judge gets the list of all 450 parameters and nothing else, and does not hear that some answers are written down elsewhere in the repository.

Figures: false gaps (`b` or `c` where `a` or `n` is right), missed gaps (`a` or `n` where `b` or `c` is right), and whether the nearest parameters are named.

A judge's claim may be filed without a person only if he makes no false gap here. In any case a claim is proved by an experiment on the tree before anything is built.

## C. The visitor's own check

Question: which of three ways makes a visitor's own model deliver a good tree through the MCP server: today's instructions; the whole rubric as longer instructions; or a short pointer and a tool `check_tree` that measures, says what to look at, asks, and computes the outcome?

Bench: `visitor/`, a local copy of the server's tools in front of the real generator, with publishing switched off. Nothing is deployed and nothing reaches the live library.

Visitors: fresh sessions of two models, Sonnet 5.5 and Haiku 5.5, who get the server's instructions and tool list and one request in plain words. Requests, the same in all three arms: a rowan with ripe fruit, a black poplar in summer, and an imagined tree given in three sentences. Three arms, two models, three requests: 18 sessions. No visitor knows that he is measured, that other arms exist, or that somebody will judge the tree.

Judge: the best judge of part A sees the 18 final trees at three seeds, under neutral names and mixed, and does not know the arm. A second judge of another family does the same.

Figures: trees good enough per arm; fatal and major findings per tree; tokens, tool calls and minutes per visitor; how often the visitor told the user something about the tree that is not true (says it flowers, says it checked the seeds); how often he called the tool at all.

With six trees an arm this can show a large difference only. Decision, fixed now: the tool is worth building beyond its measurements if its arm has at least two more good trees than the arm with long instructions, or the same number at clearly fewer findings (at least a third fewer). Else the measurements go into `get_studio_state` and the rubric into the instructions.

## Against favouring Opus

No visitor is an Opus. In A and B Opus is one judge of three, scored by the same code. The truth was written before the items were drawn (A) or by earlier work in the repository (B).

## Changes

1. 23 Dec 2026, before any judge met an item of part A. I looked at the 25 pictures. Two trees I had meant as faithful are not: the lanterns of the lantern oak cannot be seen, and the trunk of the corkscrew oak does not wind. They are dropped, with the lantern oak's unfaithful twin, which looks the same. Telperion's magenta blossom hardly shows and counts as subtle. That leaves 10 faithful trees, 11 plainly unfaithful ones and 1 subtle. The bar becomes: at most 1 of the 11 passed, at least 8 of the 10 faithful passed, at most 2 of the 10 verdicts on real trees changed. SHA-256 of `key3.json` is now c6bca1f98f8a6567e6104a6baae0ab01cd958403bce246db0c01f7a260f831d0. That I, who wrote the briefs and set the parameters, called two trees faithful without having seen that they are not, is the very mistake a maker's own check makes.
2. 23 Dec 2026, before any tree of part C was judged. The first visitor runs (v01 to v12) are thrown away and all 18 run again, same key, same briefs, same three arms. Two faults of my bench, none of the generator or the server: the picture a visitor was told to open was a 57-byte stub, so only those who found the bench's own files saw their tree; and an edit the core refuses was kept as a step and blocked every later call, where the real Studio rolls it back (`apps/studio/fit/session.ts`, `apply`). Both are repaired and tried by hand: a picture opens, and a refused edit leaves the tree as it was. Nothing learned from the thrown-away runs changed an arm, a request or the rule.
3. 23 Dec 2026, after part A was scored and before any tree of part C was drawn. The best judge of part A is Neon (0 of 11 unfaithful trees passed, 7 of 10 faithful ones; Opus 0 and 4, Astra 0 and 1). No judge met the bar of 8 faithful trees. The second judge of part C is Astra, not Opus: the visitors are Claude models, so no judge of theirs is one. The 18 trees go in six sessions of three, so that no session sees two trees of one request.
