# Result, 23 Dec 2026

The three new tools ran through a live Studio tab and the Worker, on the RTX 3080, against a stand-in for GitHub and one for the model (`workers/mcp/stand-ins.mjs`). No real issue was filed and no real judge was asked. `qa-live.mjs` is the run; it took 39 seconds.

| What was asked | What came back |
|---|---|
| Silver birch, 20 years: try `/canopy/upward` and `/canopy/cauline`, then report them as a gap | `defect`, not filed. `/canopy/upward` gives the same tree at -1, -0.5, 0.5 and 1 |
| Yoshino cherry, 12 years: seven flower rows at four values, then report "a flower stalk forks" | `not_known`: no row was drawn at its ends |
| The same after drawing `/bloom/rachis` at both ends | `ready` with the text (`issue.md`) and a code, nothing filed |
| `confirm` with a guess | the text again, nothing filed |
| `confirm` with the code | filed as issue 1 on the stand-in |
| The same again | `already_there`, nothing added |
| The cherry at 14 years, same gap | one comment on issue 1, no second issue |
| `check_tree`, real, with a published height | the stand-in judge's fault came back, answer `not_yet` |
| `check_tree`, imaginary, with a description | the judge was asked with the description; the answer came back |
| Studio afterwards | step, seed, view, camera, address and browser history as before the check |
| The Blend tab opened while a specimen is on the page | the check ends with `interrupted`, and the tree being fitted is back |

`whole.jpg` and `close.jpg` are the two pictures the judge received: specimen 1 from two sides with specimens 2 and 3, then crown, fork, leaf and trunk foot. I looked at both: every tree is whole in its frame and the four close views show what they are named after.

I also looked at the picture `try_parameters` gave: the tree as it is, then `/bloom/rachis` at 0 and at 1, from one camera.

The page logged 404s for `/api/trees/…`: the local Studio server has no library behind it.

## Not proven

- What a real model answers to these pictures. It needs `JUDGE_KEY`, which the owner has to make.
- Filing on GitHub itself. It needs `GITHUB_TOKEN`.
- Many-stemmed plants: trunk thickness is given as not proven, as in the repository's check.

## Browser

The MergeFoundry browser has no WebGPU adapter, so a headless script ran instead. On this desk, only Playwright's headless shell with `--no-sandbox --use-angle=vulkan` got the graphics card; the full Chromium and Chrome, with the same flags, got none.
