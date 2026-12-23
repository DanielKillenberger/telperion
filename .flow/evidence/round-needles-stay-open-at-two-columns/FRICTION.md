# Friction

- 23 Dec 2026, building base and fix side by side: the command guard refuses redirects and heredocs into the cache folder outside the repository. About 10 minutes. A documented scratch path would have removed it.
- 23 Dec 2026, every heavy run: the queue waited for free memory or for another session's Unreal run on the one graphics card, up to 10 minutes each. Nothing to fix here; the machine is shared.
- 23 Dec 2026, frame times: a chain of runs passed the 600 s foreground limit. 5 minutes. Run it in the background.
- 23 Dec 2026, drawing one needle: `foliage::build_element` is private to the core; `pipeline::executor::element` is the public way. 5 minutes.
- 23 Dec 2026, stills at stated distances: the triangle total `headless` prints counts every shoot at the finest level whatever level is drawn, so it cannot show a hand-over. 10 minutes. `level_counts` in the printed line would have removed it.
- 23 Dec 2026, Unreal: `--leaf-detail` has no camera that looks onto a needle's upper face; five were added by hand for this check. 15 minutes.
