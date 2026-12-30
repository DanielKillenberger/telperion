# Friction

## 2026-12-27, 14:19: the server ate 11 GB in 90 seconds
Growing hundreds of candidate trees with full meshes on a shared computer. The host ended it, and another worker's Unreal had already died. Cost about 25 minutes. Removed since: trees are measured without meshes, a shared allowance bounds nodes growing at once, and `scripts/tree-maker.sh` puts the server under a memory limit. What would have prevented it: a memory limit as the habit for any new long-lived process here.

## 2026-12-27, 14:40: a session cannot use an agent type written during it
`.claude/agents/tree-maker.md` is read when a session begins, so each trial of the agent needs a child session around it. About one minute and some thousand tokens a trial.

## 2026-12-27, 14:43: a warm server holds the graphics card of everybody
Two of my servers held 2.1 GB of the card and spoiled another worker's measurement. Removed since: the card goes back after 20 idle seconds and one lock admits one server.

## 2026-12-27, 14:50: accepted trees are kept as rows over an older engine
The ten pilots' changes had to be laid over presets by hand and carry a retired row (`/canopy/divergence`), which `tune init` refuses while the saved-document reader accepts it. About 15 minutes. One saved document per accepted tree, written at the moment of acceptance, would remove it.

## 2026-12-27, 14:53: reading every start anew takes minutes
A change of the scale the parameters are moved on makes every start's reading old: 19 starts, about half an hour beside other builders, the lime alone several minutes. Older readings serve meanwhile.

## 2026-12-27, 15:50: some tries of the solver took 12 seconds each
On the thorn acacia a round tried trees whose size in nodes was the same and whose leaves were a thousand times more, so a fit held one round. Found after about an hour with a debugger's samples: the solver opened a rosette (`rosetteLeafCap` from 0) to reach a height, and every leaflet was then placed singly. Removed since: rows at the zero that means "none" are left to the agent. What would have shortened it: the time a try took and the rows it moved, printed for the slowest try.

## 2026-12-27, 15:50: measured trees built copies of leaves nobody saw
A measured crown built every leaf's simplified copies and the flowers, up to three quarters of its time. Removed since with `leaves_drawn`.

## 2026-12-27, all afternoon: a busy computer
Load stood at 25 to 75 on 32 cores, so the same fit took 13 or 31 s. The solver is bound by time and grows fewer trees then; its first three rounds may now take twice the time.

## 2026-12-27, 18:41: one tree of 181 took more than 6 GB and ended the run
A rerun of the solver over all species stopped at the pink trumpet tree, and the count of results was the only sign. A blade had been made 16 cm long and 0.3 mm wide to reach a leaf length. About 25 minutes with the rerun. Removed since: a measure moves no leaf shape, bark or root, and a blade's width goes with its length. What would have shortened it: the tries that had begun and not ended, printed when a run dies.

## 2026-12-27, 18:50: 38 misses that were the measure's
Top limbs were compared as they stand in space with angles read off pictures. Hours of solver work went against numbers that no tree could meet. Removed since: the measure reads limbs as a picture shows them. What would have prevented it: reading each new measure once off a picture of an accepted tree before anything is fitted to it.

## 2026-12-27, 20:05: the numbers preferred the wrong oak
An oak in flat cedar shelves met more of its numbers than a round one, so the solver held to it and four looks could not leave it. Seen only once the crowns were drawn without the card, as plain dots, beside their scores. About 40 minutes. Removed since: `layers` tells shelves from masses. What would have shortened it: a picture that needs no graphics card, from the first day of the solver.

## 2026-12-27, 20:15 and 20:34: every start is read again for each new measure
About ten minutes, twice, since a measure added or an engine merged makes every reading old. The lime alone took five and eight of them.

## 2026-12-27, 20:48: the wait for the card dwarfs the drawing
Of the spruce's 6.4 minutes 2.6 were spent waiting for the card and 13 seconds drawing. Several programs queue on one lock and none is first in line.

**27 Dec 2026, 21:39. A landing's hold of the card spoiled three makings.** The gate kept the card lock for about four and a half minutes while four agents waited behind it. The wait of the agents behind the first was booked as drawing, so the new limit on a tree's own time ended them after one look. Cost: four makings, 6 minutes. Removed by counting every wait for another program (`make/card.rs`). What would remove the wait itself: the gate giving the lock back between its test binaries.

## 2026-12-27, 23:05: the tools of this session dropped out, and twice the wait at `begin` was ours
For some minutes no tool call answered; work committed after each step was not lost. Later a making waited about five minutes at `begin` while my own drawing and another program held the card, and its time limit ended it after one look. Removed since: `begin` books its wait for the card, and drawing by hand is kept under a minute.

## 2026-12-27, 23:30: heavy trees get two looks
The yew, half a spruce and half a lime, took 291 s of its own for two looks: 112 s went into building the full trees for the pictures and 44 s into the check. Trees of a look built without their finest twigs, as the solver's are, would give it more.

## 2026-12-29, 17:30 to 19:10: the starts were read again on an engine still under review
Every start's reading belongs to one engine. I began the reading of all twenty starts twice before the review of the forked shoots was over; each time a review fix changed the engine and the reading was thrown away. Cost: about 40 minutes of 4 threads. Read the starts only once the engine's review says SHIP. What would remove it: a reading that is kept where the changed code cannot reach the start (no pressed scales, say), instead of one mark for the whole engine.

## 2026-12-29, 19:06: the gate went red on its time budget while every drawing test passed
At load 55 on 32 threads the parts took 1,452 processor seconds against 1,020, though every part passed; on an earlier head and a calmer machine they took 917. Processor seconds do not leave out a busy machine. Cost: 26 minutes, and a second whole run to come. What would remove it: a small fixed piece of work timed beside the parts, so the report can tell a busy machine from slower code. The budget itself stays.

## 29 Dec 2026, 20:05: two stopped readings of the starts kept running

I stopped the unit of `scripts/tree-maker.sh --learn` twice to start it again on a newer engine. The script puts the server in a systemd scope of its own, which outlives the unit, so two old readings ran on for 1 h 43 min and 2 h 16 min beside the new one: 12 threads where 4 are allowed, and three queues at one card. Nothing wrong was kept, because each reading is named after its engine. It cost the new reading most of an hour and slowed everybody else on the machine, the time budget of my gate run at #549 perhaps included. What would have removed it: the script starts no scope when it already runs in a unit, or one named scope that a new `--learn` replaces. Until then: after stopping, look for `tune serve` with `ps`.

## 29 Dec 2026, 21:05 to 21:33: a making of 5 minutes waited 24 for the card
The fourth making of the coast redwood took 1,700 s, of which 1,420 s were a wait for the shared card at `begin`; the wait cost no clock, but the 28 minutes were real. The next two, with the card free, took 302 s and about 400 s from start to end. What would remove it: the pictures of a look drawn on the processor when the card is held, as my throwaway renderer does for a shoot in 20 s.

## 29 Dec 2026, 21:35: the colour step made two redwoods pink
See PR #561. Making 2 had the same fault hours earlier and I read it as the agent's choice of colours. Cost: one making and 28 minutes. What would have removed it: comparing the colour rows of a bad making with its start's at once.

## 29 Dec 2026, 22:30: a test that compared every triangle with every other

Writing the level test for the side buds I first compared all triangles of all levels at 400 steps. It ran past the shell's two minutes and had to be stopped. Cost: about 5 minutes. Comparing only the middle level takes a second. Also: `every_canopy_row_changes_a_grown_tree_or_says_why_not` builds every tree once per row, so one more tree of ten years took it to 152 s on the busy machine, over the two-minute limit; the new trees are five years old instead (38 s for the group).

## 29 Dec 2026, 21:44: coast redwood 6 took 6 min 45 s, 3 min 2 s of it waiting for the card

From its own record: waiting for the card 182 s, solving and growing 136 s, drawing 40 s (its "draw" of 222 s holds the wait), checking 10 s, the rest, mostly the agent reading and choosing, 37 s. Without the wait 3 min 43 s, inside the aim of 1 to 5. The card was shared with several other sessions. What would remove it: a slot on the card, or stills drawn by the processor for the looks between.

## 29 Dec 2026, 23:10 to 23:46: a start's reading of 35 minutes, thrown away the same night

The four conifers' new starts were read first, 35 minutes on 4 threads, 18 of them the sequoia of 150 years. The first tree made from them showed that the starts themselves were wrong. What would have removed it: draw every new start whole at its own age before reading it, a minute each on the processor.

## 30 Dec 2026, 00:15: hinoki 5 was drawn once in 21 minutes, 17 of them waiting for the card

1,260 s in all, 1,030 s waiting for the card, 108 s solving. Its first `start` failed because the card, shared with other sessions, had no memory left, and the failed try counted against the tree's own time. One look was drawn, and it was a skeleton: my hand fit had been judged on a tree of 10 years at 1 to 5 m, with its limbs set almost level, and those rows make bare flat limbs at 70 years. What would remove it: a look the card refuses for want of memory is tried again without costing clock; a fit made close up changes only the foliage rows.

## 30 Dec 2026, hinoki 6 and the tools

- **Hinoki 6** took 865 s, of which 653 s waited for the card; about 3.5 minutes were its own work. The wait is other sessions drawing. A maker that draws its small pictures on the processor would not wait.
- **All tools dropped out twice** ("Stream closed") until the next message from the host arrived. Cost: idle time I cannot measure from here.
