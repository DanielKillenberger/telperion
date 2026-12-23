# Friction

- **23 Dec 2026, browser walk.** One GPU lock serves every session on the desk. A walk of 90 seconds waited more than 10 minutes once and about 7 minutes twice behind UE5 captures and other sessions' tests. A second lock for headless pages, which use little of the card, would remove it.
- **23 Dec 2026, gate.** Five `telperion-render` GPU tests fail on the desk on code identical to master, and are skipped in CI, which has no adapter. Telling them from one's own failure took about 5 minutes, as it has in at least four earlier specs. A list of the tests known to fail on this card, or a fix, would remove it.
- **23 Dec 2026, review.** The full gate was started four times and stopped three times, because a finding or an instruction changed the commit under it: about 15 minutes. Starting it only after the reviewer's SHIP would have cost none.
- **23 Dec 2026, `studio-phone.mjs`.** All phone sizes with a drawn tree take about 20 minutes. The layout part alone is much shorter and found the only defect.
