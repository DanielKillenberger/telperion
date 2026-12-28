# Studio tree making

On 28 December 2026, a headless Chromium session with a hardware WebGPU
adapter opened Studio, selected AI Fit and started a session. A local socket
and recorded paper birch worker replies drove the real Studio canvas and
controls. This checks presentation and interaction. It does not test a
remote client or repeat the parameter search. For the library check,
the replay filled 19 fields missing from the older recording with the
current silver birch preset values. It kept all recorded values.

- At 1280 × 900, growing and thinking led with the current sentence. The
  activity mark had no animation under reduced motion.
- The second look averaged 14.6 m across seeds against a published range
  of 13–18 m. The displayed individual was 13.3 m. Leaf width had a
  published range and no result. The table showed a dash.
- The three looks met 17, 17 and 15 of 19 measures. The final panel marked
  the third as kept by eye. Its review opened the library form. No tree
  was submitted.
- Resizing the same session to 390 × 844 and 375 × 812 kept the action
  row and the scrollable body within the sheet. History showed the picture,
  explanation and Use button for each look. Starting a search on a phone
  remains unavailable.
- Session and timeline opened and returned. Take over showed the shape
  controls and Let the AI go on returned to the panel. Restoring look 1
  changed the canvas and left control with the person. Review current tree
  opened the form for that tree. A dropped socket offered Reconnect and
  returned to the session with the looks intact. Disconnect returned to
  Start live session.
- With no further AI call after reconnecting, the panel used to disappear.
  It now shows Waiting for AI and keeps the history in place. Selecting
  look 1 immediately when look 2 arrived used to leave a pending edit
  error. The same action now opens the restored tree in Sculpt. The
  handback button was disabled during restoration and worked afterward.
  After integration the first look restored the paper birch name too.
  Both the retained and restored looks drew their own library previews.
- During a separate live check with a local judge response, Use was
  disabled while `check_tree` drew the specimens, then enabled again.
- At all three sizes the Explore link opened About at the AI instructions
  without horizontal overflow. On desktop the Studio link opened Shape,
  where choosing AI Fit reached Start live session.
- A null lower bound previously turned into zero and an object in place
  of a source crashed the panel. Focused tests reproduced both failures
  before the changes and check the missing values stay unknown.
- All 26 focused tests and the TypeScript check passed.

```sh
node_modules/.bin/vitest run --maxWorkers=2 apps/studio/fit/{progress,maker-tools}.test.ts
node_modules/.bin/tsc --noEmit
```
