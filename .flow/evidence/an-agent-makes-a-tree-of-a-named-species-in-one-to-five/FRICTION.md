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
