# The first species: teak, 24 December 2026

One new session (Opus 5.6) worked by `docs/tuning-search.md`, from the teak of `9299a70ab` at 60 years, seeds 2, 102, 202. Measured from its log.

| | This way | Today's way, one repair | Share |
|---|---|---|---|
| New tokens | 93,600 | 250,000 | 37 % |
| Re-read tokens | 0.67 M | 6.8 M | 10 % |
| Minutes | 3.8 | 17 | 22 % |
| Model calls | 12 | not recorded for one repair | |

**It misses the bar of a fifth (50,000).** Where the new tokens went:

| | Tokens |
|---|---|
| The session's start, before its first step: system text, tool list, `AGENTS.md` | 35,700 |
| The page and three photographs | 12,000 |
| Replies and pictures of ten steps | 33,000 |
| Written by the model | 12,900 |

Two steps were wasted. One search ran without its height target, because the page hid the error of `tune brief`. One was refused for a range beyond the row's bounds.

## What came out

| Fault | Result |
|---|---|
| Leaves stand | picked: `/element/curl` 0.3 to -0.77. The middle leaf went from 37 degrees above level to 3 below; the target of 15 to 65 below is not met |
| Bark too pale | picked by number, not from its sheet; the foot is darker |
| Too short and squat | no pick: the tree nearest the numbers looked worse than today's |
| Leaves pale and bluish | not tried |

So two of four faults moved. Whether the tree is closer is not judged here.

## Changed after it, not yet measured

Short replies (rows and targets named once), `init --short`, errors of `tune brief` no longer hidden, the tries of a gap only with `--gap`, picks only from a sheet.
