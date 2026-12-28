# Site browser checks

Based on master through #471. The graphics checks used headless Chromium,
one at a time, with a hardware adapter and the existing pass limits.
Timing results on this shared machine are checks of those limits only.

## What broke

- The Studio showed an eight-year-old tree but the growth check timed
  out at the old foliage note. The render check waited for that note too.
  Read the existing completed specimen revision and submitted foliage
  count from the canvas. Frame diagnostics still supply the drawn counts.
- Landscape reached maturity and then waited for Creekside in the closed
  More panel. Closing the panel and clearing focus lets Space stop the tour.
- The separate timeline check from #17 timed out looking for “age (years)”.
  Its frontier, rebuild and speed controls were removed with that growth
  path in #139. The current playback check remains.
- On a 375 × 667 phone a long gift certificate covered its loading message.
  The spinning ring also had no painted edge. Checked the corrected message
  and ring at that size and on a 1280 × 900 desktop. Returned to the
  phone size before refusing the graphics adapter.
- At 320 × 480 with the keyboard up, the Grow sheet began at y=66 while the
  title ended at y=148. The same width left 43 px buttons at rest and an
  unused column in Blend. Two Trees had two Show controls buttons after
  hiding its tools. Its own button now stays in place.
- Aligned portraits could extend outside a button (183 px inside 168 px)
  while its caption still fit. A square picture clips the transformed
  image independently. The overflow check still measures the whole button.
- Umbrellas waited over a minute on a phone with only two qualifying
  photographs. Four already met both the row and the grown shape tests.
  Check all 48 prepared photographs before growing more. The narrow
  steps test failed with two results and passed with four (17 tests).
- A random walk reached a tree that stood at 61 years and had no tree
  at 12. Check that exact refusal if present, then open a live 12-year
  tree from a known beech in that case. Still require 12 labels on each
  sheet and browser Back to Side by side. Replayed the refusal with
  the same shared address. Before leaving it for the beech, opened an
  available age of the walked tree and checked Back to its exact sheet.
  The trail also said “Growing…” past a fixed delay at the end of one
  direction. Wait for its measured height before checking it on reload.
- Both library visits got a generic warning for an entry with a negative
  age. The binding refuses it with `invalid input: age = -1`. The alert
  now names the invalid saved age without quoting arbitrary server text.
  Checked that it also identifies the default tree on display.
- The gift walk could not reach Low sun on desktop. Both layouts use Light.
  After leaving the carving a fixed delay could still show the previous
  trunk. Replayed the Studio part with the saved gift and verified the
  whole silver birch after waiting for the first presented frame.
- A direct find on the launcher's Vite server got a 404 looking up the
  claim. That one local read gets an empty list in the first-visit server.
  An externally supplied site handles its own requests.
- The Landscape tour and close view still looked for an old error class.
  The tour also waited 30 seconds for an absent error on every success.
- The desktop Blend percentages sat over the tools. The new Studio address
  case reported overlapping button rectangles before the change and passed
  after removing floating placement. Inspected 50/50 and 33.4/33.3/33.3
  at 1280 × 900 and 390 × 664. At 480 × 320, measuring the individual
  shares caught a clipped first percentage and a third over Light. Both
  mixes now pass at all three sizes by wrapping the shares as a group.
  At 480 × 320 the fixed Light sheet then covered the new row. The
  regression check failed before the sheet was anchored above the bar
  and passed for both mixes with Light, Wind and View open. Inspected
  each scrolled sheet and verified all nine tool buttons can be brought
  fully into view. With the bar centered at 844 × 390, the right sheet
  originally reported x=304 for a measured x=386. Only the bar is centered
  now. The sheet is back at the right edge, and the frame calculation
  matches its measured x=459. Checked each tool in both mixes at four
  viewport sizes. Both empty margins initially intercepted touches at
  844 × 390. Verified hits on the canvas on both sides of the bar and
  clicks on the tools and their Close buttons. Only the visible bar and
  sheet receive input in this footer. The controls and inputs stay as
  they were.
- Six labels were present but clipped under refusals on a 390 px sheet.
  The added clipping check caught the missing ages and sibling labels.
  Leave room below each refusal as for a picture. Verified the same
  tree at 375 and 1280 px with all three young ages visible.

## Runs

| Browser entry | Live result |
| --- | --- |
| studio-growth | Playback, stepping, pause, seed, edits, view, repeated selection and pruning passed with every orbit write observed. |
| render via test-render | 11 distinct pictures, age, whole, bare, leaf, two timing and two orbit sessions and no-GPU message passed. Optional five-minute soak omitted under the graphics time limit. |
| landscape via test-landscape | 256 mature trees, 10,120 growth steps, 30 new motion uploads and zero errors. Stop and settling checks passed. |
| studio-address, without-webgpu | All 30 address cases and the no-adapter visits passed, including both phone sizes without an adapter. |
| test-studio-export | Development and production workers, colliders and export passed with the test stage. |
| studio-report | Both desktop and phone passed with and without drawing. |
| landscape-bench, landscape-near | A full 26-second tour and high, ground and planting views passed at 64 trees. Ran the first two views together and planting separately to keep each browser short. |
| first-visit via test-first-visit | Home, shared tree, known tree and both Landscape modes passed. The shared tree passed with the isolated launcher and with local Pages and D1. Both two-second limits unchanged. |
| explore, public-library | Desktop and phone visits with an isolated local store passed. Checked the invalid-age warning on both. |
| explore-further | Desktop, 390 and 375 px passed. Exercised a viable 12-year tree and an explicit refusal followed by the beech. |
| landscape-memory | The 64-tree visit finished with no errors. |
| gift | Two local designs, carvings, Studio links, Low sun, a species change, certificates and both finders passed with two model starts and no errors. |
| studio-phone | Six layouts at rest, in sheets, with notches and keyboards. Live 390 px pass including two trees, restoring controls, light, rotation and return to one tree. |
| gift-ui | Readiness, failure, reduced motion and certificate placement passed. |

## Inventory boundary

The local walks used disposable stores. The optional agent relay and the
1,024-tree measurements were outside these site checks. No package or
Rust drawing input changed.

The browser directory also contains the stage fixture, shader and binding
checks, a field probe, portrait conversion, game and Three.js harnesses.
Those exercise isolated modules or their own canvases. The other test
launchers cover packages, Wasm, bindings, the printable card and the Three.js
harnesses. None drives the changed site controls.
