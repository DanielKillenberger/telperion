# Friction

- 2026-12-23 to 24. **Waiting for the card.** Each picture or render test of under a minute waited 3 to 10 minutes behind other checkouts, about 25 times. What helped: measuring leaf shapes on the processor and using the card only for the last check.
- 2026-12-24. **A test held the queue for 10 minutes and did nothing.** My script had a stray `cat` waiting for input. What would remove it: `telperion-heavy` closing the standard input of what it runs.
- 2026-12-24. **Tests read a leaf's shape from the order of its corners.** Three tests (`morph`, `fascicle` and the leaf maps) found the stalk or the needle by corner position or count, so a wider row broke them though the leaf was right. About 40 minutes. They now read the leaf's own coordinates or the grower's element.
- 2026-12-24. **`check:pins` stops at the first build error.** A new field in the leaves broke `retire_bit_identity`, which no narrow test builds, so it showed only at the end. The rule to run `check:pins` for a new parameter row should cover a new output field too.
