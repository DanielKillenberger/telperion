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
into reach, it checked its centre and clipping, plus edges on targets at least
30 px square. It also checked links, disclosure controls and the captions
under Similar thumbnails.

- Rest, Grow, Light, Wind, View and Tree actions.
- Each Shape group at entry and with sections expanded, including AI Fit.
- Pruning, the year before and after the cut, a wall, comparison and cut placement.
- Browse Library, Add to library and a paired AI panel.
- Mix chooser, two and three trees, detail comparison and Similar.

No blocked or clipped buttons remained in those states. The sweep opened
the submission form without publishing a tree and used a simulated pairing.

Before the title changes, on the local Studio with NVIDIA Ampere WebGPU,
all nine Done taps reached the button (69×44 CSS pixels) and closed the bar.
At each size I checked Topped Trunk at year 25 with Shape open before the cut
and closed after it, the return to 45 years and Side Wall in open sky.
Wind and Light passed the edge check. No page, console or request errors.

The after-cut pictures show the controls while the tree is still preparing.
The live check showed “European beech” breaking mid-word on both phones.

## Title and drawer follow-up

With the mock stage I reproduced Done behind the side drawer at 844×390
and below an 80-character library name at 375×812. The expanded case now
passes both. In landscape the year or comparison replaces the name until
Done. On narrow phones the count sits under Mix and Similar.

I measured the header with each of the 12 built-in names in the Side Wall
view at 320, 375, 390 and 768. No word split and no title was clipped,
including Oregon white oak and Japanese maple. Longer library names have
two lines. Done also took taps at 667×375 and 480×320. The follow-up used
headless Chromium with GPU access disabled.

At 375×812 a mix of Oregon white oak, Japanese maple and European beech
with its sources expanded put the bottom of Done at 333 px and the Shape
drawer at 332 px in open sky. The regression failed with “mix pushes Done
into Shape”. The bar now clears Shape and Done restores the open details.
