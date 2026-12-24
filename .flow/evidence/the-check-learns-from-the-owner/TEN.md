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
