---
id: telperion-1-0
title: Telperion 1.0
after: [a-three-js-forest-of-whole-trees-runs-at-game-speed, three-js-trees-look-as-good-as-the-studio-s, a-game-can-ask-how-much-of-a-target-a-tree-hides, every-library-tree-opens-and-turns-smoothly-in-the-browser, release-0-6-0-for-npm-and-a-linux-unreal-plugin-zip, the-film-s-unreal-forest-holds-30-pictures-a-second-at-1080p, unreal-keeps-the-twig-under-every-leaf-it-draws, the-library-opens-with-over-two-hundred-species, a-tree-opens-in-the-browser-as-fast-as-it-did-in-0-5-0, a-grown-tree-s-leaves-sit-the-way-its-species-says, qa-brings-a-species-as-close-as-its-parameters-reach]
---

# Telperion 1.0

## Goal

The next release is 1.0, for npm and the Linux Unreal plugin, and it is stunning: a developer who tries it in three.js or Unreal gets a beautiful tree within minutes and a fast forest after that, and finds 200 audited species in the library.

Owner, 23 Dec 2026: "let's just make that version 1.0 and make sure it's stunning 1.0 release", and "1.0 should ship with 200 species after being audited with the QA flow". It replaces 0.6.0, which is never published.

## Acceptance Criteria

- **R1 First ten minutes.** Somebody following only the README, in an empty three.js project and in an empty Unreal 5.9 Blueprint project, has a good-looking tree on screen and then a small forest. The host does both from the release candidates and writes down every stumble; each is fixed or named.
- **R2 Looks.** For every shipped preset one whole and one close picture from the Studio, three.js and Unreal. The host screens them all and shows the owner the set. The owner's word decides.
- **R3 Speed.** The bars of the three.js forest, the browser library and the Unreal film scene are met in one run on the release commit, on named machines.
- **R4 A promise worth 1.0.** The public surface is written down: entries, functions, options, output layouts and family format. Names a user would find odd are changed before the release, not after. What may still change, such as the exact shape a seed grows into, is said plainly. From 1.0 on, a breaking change means 2.0.
- **R5 Known faults.** Every known visible fault is fixed or listed in the notes in plain words. The open issues and the friction reports of the merged specs have been read for this.
- **R6 Files.** `package.json`, lockfile and plugin say 1.0.0. The changelog and one migration guide from 0.5.0 cover every user-facing change. The Unreal zip and its checksum come from the release commit through the checked-in script, and both packages are tried in empty projects again.
- **R7 Publishing.** Merging the version change publishes to npm by itself and cannot be cleanly undone. It happens only on the owner's word for that pull request. Afterwards npm shows 1.0.0 as latest, the tag names the merged commit, and the GitHub release carries the notes, the zip and its checksum, downloaded again and compared.
- **R8** Docs, README and the site describe 1.0 and claim nothing that was not measured.
- **R9 Two hundred audited species.** The live library shows at least 200 species, built-in ones included, and every one went through `qa-brings-a-species-as-close-as-its-parameters-reach` on the code that ships: it is "at reach", with no severe fault open, and what the engine cannot reach yet is filed as a gap. A gap does not hold a species back by itself. One that reads as another plant is shown to the owner, or replaced by another species. The owner sees the pictures before anything goes live; publishing needs the owner's word.

## Boundaries

- Windows and macOS builds of the plugin stay parked.
- No announcement or post without the owner's word for that text. The launch film is made beside this and is not part of it.
- Games do not bring their own leaves (owner, 24 Dec 2026); foliage is shaped with our own parameters.

## Children

Finished:

- `a-three-js-forest-of-whole-trees-runs-at-game-speed`
- `three-js-trees-look-as-good-as-the-studio-s`
- `every-library-tree-opens-and-turns-smoothly-in-the-browser`
- `a-tree-opens-in-the-browser-as-fast-as-it-did-in-0-5-0`
- `unreal-keeps-the-twig-under-every-leaf-it-draws`
- `release-0-6-0-for-npm-and-a-linux-unreal-plugin-zip` (tooling only, nothing published)
- `qa-brings-a-species-as-close-as-its-parameters-reach`

Open, in the order they land:

1. The leaf stack: `a-leaf-is-drawn-at-the-length-its-species-gives-it` (#350), the needle light (#376), the forest's fade (#352), `small-leaves-are-not-darkened-by-their-own-depth-steps` (#377), `a-grown-tree-s-leaves-sit-the-way-its-species-says` (#356). Built, reviewed and green; waits for the owner's look at the distant spruces, then for master to be merged in.
2. Unreal's conifer steps (#372), then `the-film-s-unreal-forest-holds-30-pictures-a-second-at-1080p`.
3. `the-library-opens-with-over-two-hundred-species`. After 1, because the species are judged on the code that ships.
4. `a-game-can-ask-how-much-of-a-target-a-tree-hides`. Built, on hold by the owner's word. Independent of 1 to 3.
5. The release itself: R1, R2, R4, R5, R6 and R8 on one release candidate, with the texts of #365, then R7. It gets its own spec when 1 to 4 have landed.

Not decided whether 1.0 waits for it: `a-three-js-forest-is-fast-from-the-ground-and-as-bright-as`.

## Decision Context

- The release tooling, plugin packaging fixes and docs prepared for 0.6.0 land first through `release-0-6-0-for-npm-and-a-linux-unreal-plugin-zip`, without a version change.
- The specs in `after` are the host's reading of what 1.0 needs. The owner can take any of them out.
- 23 Dec 2026: the host had proposed to ship with every species that passes instead of waiting for 200; the owner chose 200. In the first 36 judged, 11 would be published, 15 repaired, 9 shown to the owner and 1 has a bad card. R9 supersedes the boundary "no new species" in `the-library-opens-with-over-two-hundred-species` where a replacement is needed.
- 23 Dec 2026, merging: the owner lets the host merge each pull request once the gates, checks and review pass ("you can merge as things pass our gates and quality checks"). R7 and the publishing in R9 stay separate questions.
- 24 Dec 2026, R9: the owner set what QA is for: "makes sure that within the tree space that we currently expose with our parameters we're as close as we can get. And then it lists the gaps that the generator cannot bridge." This replaces the pass or refuse bar, and in `the-library-opens-with-over-two-hundred-species` the sentence of R3 that leaves out whatever cannot be made good.

## Open Questions

For the owner, asked on 25 Dec 2026:

- Are the distant spruces good enough to merge the leaf stack? Pictures are being drawn.
- May the QA check run on the other 190 or so species now, without repairs? Repairs are decided from what it finds and what they cost.
- Is line of sight taken up again, or left out of 1.0?
- Does 1.0 wait for a three.js forest that is fast from the ground? The host recommends no, as a named limit.

## Goal log

- 25 Dec 2026: the ten pilot species are all accepted by the owner, the Norway spruce and the teak last.
- 25 Dec 2026: the QA process (#373, #378), the parameter search (#374) and the gate's fixes (#375) are merged.
- 25 Dec 2026: children listed in landing order and this log started; criteria and boundaries unchanged.
