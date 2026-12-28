# Phone Studio controls

On cd3bf95b8, the focused case in `tests/browser/studio-address.mjs`
failed with `375: Done is covered`. With Shape closed on the cut year,
Done hit the cut count on both phones and the canvas on the tablet.
The open sky comparison had the same obstruction. Three pixels inside
the top edge of Wind (375, 390) or Light (768), the cut marker took the tap.

At 375×812, 390×844 and 768×1024 the case now taps Done before and after
the cut and during comparison. It checks the top edge of the affected tool.
`PHONE_ONLY=375,390,768 node tests/browser/studio-phone.mjs` passed
against the local dev server in layout mode.

A separate headless Chromium sweep with the test stage, library and AI relay
checked 37 states at each size. After scrolling each visible, enabled button
into reach, it checked its centre and clipping, plus edges on targets at least 30 px square. It also checked
links, disclosure controls and the captions under Similar thumbnails.

- Rest, Grow, Light, Wind, View and Tree actions.
- Each Shape group at entry and with sections expanded, including AI Fit.
- Pruning, the year before and after the cut, a wall, comparison and cut placement.
- Browse Library, Add to library and a paired AI panel.
- Mix chooser, two and three trees, detail comparison and Similar.

No blocked or clipped buttons remained in those states. The sweep opened
the submission form without publishing a tree and used a simulated pairing.

On the local Studio in headless Chromium with NVIDIA Ampere WebGPU,
all nine Done taps reached the button (69×44 CSS pixels) and closed the bar.
At each size I checked Topped Trunk at year 25 with Shape open before the cut
and closed after it, the return to 45 years and Side Wall in open sky.
Wind and Light passed the edge check. No page, console or request errors.

The title “European beech” breaks mid-word beside “1 obstacle” on both
phones. It remains readable and the buttons fit. This check leaves the
title design alone. The after-cut pictures show the controls while the
tree is still preparing.
