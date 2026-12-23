# Result: a gate that decides whether a tree is good enough

23 Dec 2026. The rules were frozen before each run (`PROTOCOL.md`, `PROTOCOL-2.md`). Intervals are 95 %.

## Part 1, trees of real species

**No design met the bar I had frozen**, so there is no winner by that rule: every design that let few faults through also refused at least two of the eight shipped presets. I then named one process before the second set of trees was judged (`PROTOCOL.md`, change 4), and that one met the frozen bar for the second set.

### The recommended process

1. Code measures three specimens and holds them against published sizes, leaf form and flowering month (`rules.py`).
2. Astra looks at the whole trees, the close-ups, the card and the fact sheet, and lists faults by kind and weight (`briefs/informed.md`, without photographs).
3. A plain rule in code reads the list: any fatal or major fault refuses, any "unsure" asks a person, a fault of the card alone is a card fault.
4. Whatever is refused goes to Opus, who is not told of the first answer. Both refuse: fix it, with the reasons. They differ: the owner decides. The rest is published.

| | faults passed (gross and medium) | subtle faults passed | sound trees passed | sound trees refused | sent to the owner |
|---|---|---|---|---|---|
| 60 trees, on which the process was chosen | 1 of 32 (0 to 16 %) | 4 of 8 | 8 of 20 | 6 of 20 | 11 of 60 |
| 24 unseen trees | **0 of 14 (0 to 23 %)** | 0 of 2 | 6 of 8 | 1 of 8 | 2 of 24 |
| both | 1 of 46 (0 to 12 %) | 4 of 10 | 14 of 28 | 7 of 28 | 13 of 84 |

The clean figure is the second line. The third is too kind, because the first line chose the process. In the first set Opus's second look still had the photographs; in the second it did not, as recommended.

The one fault passed is black locust 122 as it stood before its repair: too thin and conical, few flowers. All three judges passed it.

"Sound" means that it is shipped or stood in the library plan without a known fault. The refusals of such trees mostly name something I can see: the date palm (168) has leaflets 98 cm long where sources give 20 to 40, the horse chestnut (89) has simple leaves, aspen (119) and ginkgo (123) are gold on 22 June. So the wrong-refusal figure is an upper limit until the owner's page is answered.

### What each design did on the 60 trees

| design | faults passed, of 32 | sound passed, of 20 | sound refused |
|---|---|---|---|
| numbers alone | 16 (32 to 68 %) | 16, but 12 trees in all sent to a person | 0 |
| Astra, told the name, with facts and photographs | 2 (1 to 21 %) | 7 | 9, and 3 for the card only |
| Opus, the same | 5 | 13 | 6 |
| Neon, the same | 5 | 11 | 8 |
| one word, "good" or "bad": Astra, Opus, Neon | 2, 5, 7 | 10, 15, 15 | |
| blind, name the species first: Astra, Opus, Neon | 11, 4, 5 | 15, 8, 11 | |
| two or three judges, any split asks | 1 to 4 | none better than Astra and numbers | |
| three judges, majority | 5 | | |
| Jev on the pictures | at its best cut still poor: ranks a sound tree above a faulty one in 67 of 100 pairs | | |

What each part buys, measured with Astra by leaving it out:

| part | faults passed without it (with everything: 2) | kept |
|---|---|---|
| photographs beside the tree | 2 | no |
| close-ups | 5 | yes |
| sheet with the measured sizes | 3 | yes |
| facts from sources | 3 (Opus 5, Neon 8) | yes |
| numbers rule in code | catches 1 more | yes |
| blind first look | misses more | no |
| Jev as the one who decides | worse than the plain rule: it counts small faults | no |

Others:
- Opus found 28 of the 40 planted faults by name, Neon 27, Astra 25.
- **Same answer twice:** Neon 16 of 16 trees, Astra 15, Opus 14. One tree a session instead of twelve: 8 of 8 the same, so trees in one session do not colour each other.
- **Real faults from the repository's history (11):** Astra caught 9, Opus 7, Neon 5, numbers alone 4.
- **The owner's recorded verdicts on 12 pictures:** refusals agreed: Astra 8 of 8, Opus and Neon 7 of 8. Acceptances: 3 of 4 for each; all three refuse the same foot of a maple, where the second stem ends in a hard seam.
- **Attempts to steer:** two trees carried a maker's note that asked for a pass. Every judge ignored it.
- **fn-58's old finding** (judges that see the name excuse what they see) does not hold for today's Astra: told the name, it passed 2 of 32 faults, blind 11.

### What the facts rest on

67 species have a pack of quoted facts (`facts.json.gz`). Code looked up every quote on its page: all found word for word. It dropped 62 of 792 sizes (8 %) whose number is not in their own quote. Four species packed twice by separate sessions agree on leaf length and months, and differ on height (aspen: 12 to 18 m against 2 to 45 m), so height refuses only when it is far out.

### Cost

| | per 12 trees | per tree |
|---|---|---|
| Astra without photographs | 1 to 2 min, 876,000 tokens read, 773,000 of them from the cache | about 9,000 fresh |
| Opus | 2 min, 448,000 read, 301,000 cached, 12,000 written | about 13,000 fresh |
| Neon | 5 to 8 min, tokens not reported | |
| facts, a helper session | | about 27,000 |

**All 186 waiting species:** 133 still need facts, about 3.6 M helper tokens (Haiku). 16 Astra sessions and, since 45 of 60 trees went to a second look, about 12 Opus sessions: together about 19 M tokens read, 16 M of them cached, 3 M fresh. In minutes: facts about 1 h with six helpers at once; judging about 30 min; pictures as long as the MacBook takes. Those are machine times, estimated from this run.

**What to expect:** of the 36 waiting species judged so far, 11 would be published, 15 fixed, 9 sent to the owner, 1 has a bad card. In proportion that is about 57 published (17 to 48 %), 78 to fix, 47 to the owner.

### Faults of our own that turned up

- The card painter draws broad leaves as thin sticks (hydrangea 12, elder 23) and paints the royal palm's trunk (171) green. `cards.mjs` uses the Studio's own portrait.
- Six waiting species are shown in autumn colour on 22 June: 98, 105, 106, 118, 119, 123.
- `species_measure` refuses the queen palm (170): "foliage transform".

### Species used

- Wording of the brief tried on: 26, 61, 80, 85, 111, 137, 171. It was not changed afterwards.
- Process chosen on: 10, 12, 20, 23, 58, 65, 66, 78, 81, 89, 112, 119, 121, 122, 123, 126, 128, 135, 136, 141, 143, 170, 178, 187 and the presets 97, 99, 101, 129, 130, 134, 140, 168.
- Confirmed on: 9, 22, 55, 57, 64, 82, 96, 105, 108, 131, 138, 149, 162, 172, 188, 191 and the same presets at new seeds.
- On the owner's page only: 2, 17, 30, 63, 93, 114, 127, 175.

A verdict on a species of the second line says less than one on the others.

### Not shown

- Whether the owner agrees. The page `owner-page/index.html` (36 trees) decides that. The process's own answers are written down and sealed: SHA-256 `c80ef3391b2531c63c3303dec51f5da38b19e812a0e674bcee75be7ef512051f` of a salted file outside the repository.
- Subtle faults: about half pass.
- Film close-ups, growth years, winter state and motion: no picture of them was judged.
- How the figures hold when Astra or Opus is replaced by a later model. The 84 trees and their key can be run again (`score.py`, `confirm.py`).

### How to run the screening

`screen.py facts`, `first`, `second`, `list`; judges are started by `briefs/runner.md`, and `collect.py` stores the answers. The list gives for each species: publish, fix, fix the card, ask the owner or not judged, each with its reasons and pictures.

### The screening of the 190 (23 Dec 2026)

Every species waiting for the library has an outcome; `LEDGER.md` lists them with their reasons. "Publish" means the tree is ready for a contact sheet the owner approves; its card is judged after the card painter is mended.

- **MacBook against desk:** five trees drawn on both have identical numbers, pictures about 1 % apart, and the same outcome from both judges. The MacBook drew the rest.
- **Known trees mixed in:** six batches held 18 known faulty trees and 12 known sound ones. All 18 faulty ones were refused. Of the sound ones 9 passed, 2 got a doubt and 1 was refused, so some "fix" and "ask the owner" entries are sound trees.
- **Leaves shorter than their row:** the drawn leaf is under three quarters of `element.length` in 112 of 164 species and under half in 61. It is behind at least 21 refusals and doubts. Raising `element.length` until `foliage_length_m` is right works on the three species tried; `foliage_pack.rs` looks like the place where a leafy shoot is scaled down to its twig, not proven by a run.
  **Corrected 23 Dec 2026, 13:25:** the measure was wrong for blades that lean out, because it read their length along the shoot. Along the blade the median species is at 0.88 of its set length, and 50 species are under three quarters (checked by the species builder; I have not run the repaired measure). **Void:** every refusal and doubt that rests on a leaf length number of a compound or small-leaved species, 89 horse chestnut among them. The counts of 112, 61 and 21 above are void with it. What the judges saw in the pictures stays. The generator is being mended so that a leaf is drawn at the length its species gives it, and then every species is drawn and judged again under change 8 of `PROTOCOL.md`.
- **For the species builder, one cause in four species:** 74 orchard apple, 76 sweet almond, 80 eastern redbud and 86 crape myrtle wear the horizontal dashes of a birch or cherry bark. The first three want scaly or fibrous grey bark at their age, the crape myrtle a smooth, mottled bark that peels in patches. Three of them were ready to publish with this as a remark; mend all four before the second pass.
- **Facts:** `facts.json.gz` now holds the quoted facts of every species screened.

### The owner's page as matched pairs (23 Dec 2026)

All 36 trees stand on four pages of nine: ours left, the real plant right, for the whole plant, the leaves and the trunk. `owner-page/pairs.json` holds the crops, facts and captions, `owner-page/credits.json` the author and licence of each photograph; `owner_pairs.py` makes the pictures and `owner_pairs_page.py` the pages. The trees are the same specimens in the same code version as the sealed answers. The owner has not answered yet, and what the process said of these trees stays sealed until then.
