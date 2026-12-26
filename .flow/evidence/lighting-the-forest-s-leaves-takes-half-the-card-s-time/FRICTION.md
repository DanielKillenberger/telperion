# Friction

## 2026-12-26: timed runs wait far longer than they run

Measuring the split needed a dozen runs with the card alone. A run takes 2 to 6 minutes; from about 14:15 each waited 10 to 40 minutes, because an exclusive job starts only when every shared one has ended, and new shared ones kept starting. What would have removed it: putting all variants into one long run before the first queue place, or an exclusive job that holds back shared jobs which arrive after it.

## 2026-12-26: the kept measuring patch had two hunks that were already merged

`native-timing-and-memory.patch` from the forest spec was refused in `standing.rs`, since those lines had landed on master. Cost: about 10 minutes. What would have removed it: making the kept patch against the merged head when a spec closes.
