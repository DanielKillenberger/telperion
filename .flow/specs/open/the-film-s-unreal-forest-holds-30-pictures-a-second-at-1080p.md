---
id: the-film-s-unreal-forest-holds-30-pictures-a-second-at-1080p
title: "The film's Unreal forest holds 30 pictures a second at 1080p"
---

## Goal

The launch film's 33-second Unreal take runs in true real time at 1080p on the owner's RTX 3080, so its title "Real time." is true, and it looks better than today, not worse.

Measured on 23 Dec 2026 on the trial merge e5a324a1 (same code as master 77d366704), 990 frames, no pictures written: median 39.2 and 40.5 ms at 1080p in two runs, slowest 1 % 99 and 105 ms, longest frame 155 and 190 ms. The film runs at 30 pictures a second, 33.3 ms. Card memory peaks at 9.7 to 9.8 of 10 GB, all programs counted.

## Acceptance Criteria

- **R1:** Before a fix is built, the cost of the slowest shot (f291 to f391, about 71 ms) and of the last bloom (f946 to f989, about 67 ms) is split by pass and by what is drawn, from profiles, and goes to the host with the proposed order of work. It names why tree geometry is drawn three times a picture (54 of 79 ms) and which of the three is needed.
- **R2:** The take at native 1080p, no pictures written, card otherwise idle, two runs: at least 99 % of frames at or under 33.3 ms, and no frame over 50 ms. A miss is reported with its numbers; the bar is not moved to meet the result.
- **R3:** A new year's tree is swapped in without a wait (today f222 is the longest frame in every run).
- **R4:** Same camera, before and after, stills at f0, f120, f300, f340, f400, f575, f680 and f989 at native pixels, and the moving take watched: no fewer leaves or flowers, no new popping. An independent look by gpt-6.3-astra passes them.
- **R5:** The spruces behind the path no longer read as thick combs and straight sticks. The cause is named first: the detail step chosen, the needles' width at that step, or the species' own parameters.
- **R6:** The gain is in the plugin or the core, for every user's forest, not in settings of the film's scene only.

## Boundaries

- No stand-ins, impostors or baked crowns (owner, 22 Dec 2026). No offline render passed off as real time.
- Floating leaves belong to `unreal-keeps-the-twig-under-every-leaf-it-draws`; the two share a frame budget and are built by the same worker, in separate pull requests.
- The missing middle detail steps of shoots and flowers are built in `every-library-tree-opens-and-turns-smoothly-in-the-browser`, in the core. This spec uses them and does not build them again.
- The film's staging (lens, dates, path) belongs to the film.

## Decision Context

- Set by the host, 23 Dec 2026. The owner's rule is that "Real time." stands in the film only if it is measured at 1080p, and that showcase demos run in true real time.
- Hiding the cherry's 68,780 flowers took the slow shot from 70 to 40 ms, so cheaper flowers alone do not reach 33 ms. Indirect light costs about 9 ms, the sun with shadows about 7 ms.
- The 0.6.0 release does not wait for this.
- 99 % and 50 ms are the host's choice; the owner may move them.
- Flowers (host, 23 Dec 2026; replaces the host's first wording, that one tiny bud must not change any flower's bound): the bound may reach the farthest stalk; what must not happen is that a small bud changes another flower's detail step.
- Two pull requests (host, 23 Dec 2026). The first brings the flowers' bounds and detail, the years built ahead, and the recook of the foliage materials that #332 made necessary, with a check that finds a missing recook. The second brings the needles, the remaining slow frames and the stills.

## Open Questions

- Whether the core's new middle steps alone bring the flowers and the spruces into budget. Measure as soon as that branch stands.
