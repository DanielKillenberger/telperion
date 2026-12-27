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
